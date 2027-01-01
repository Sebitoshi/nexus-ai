package ai.nexus;

import android.app.Activity;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.security.cert.X509Certificate;
import java.util.*;
import java.util.concurrent.Semaphore;
import java.util.concurrent.TimeUnit;
import javax.net.ssl.*;
import org.json.*;

/** Motor llama-server local y servidor HTTPS del celular como anfitrión. */
final class Host {
    interface Listener {
        void onProgress(String message);
        void onStarted(String info);
        void onError(String message);
    }

    // Los permisos de una clave existente no cambian al actualizar la app.
    private static final String ALIAS = "nexus-host-tls-v2";
    volatile String estadoTls = "Sin iniciar";
    private final Activity activity;
    private volatile Process process;
    private volatile SSLServerSocket server;
    private volatile Thread acceptThread;
    private volatile boolean active;
    private volatile boolean busy;
    private volatile boolean cancelled;
    private int port;
    private String apiKey = "";
    private String hostKey = "";
    private String fingerprint = "";
    private String url = "";
    private String modelName = "";

    Host(Activity activity) {
        this.activity = activity;
    }

    boolean isActive() {
        return active && process != null && process.isAlive();
    }

    String getUrl() {
        return url;
    }

    String getHostKey() {
        return hostKey;
    }

    String getFingerprint() {
        return fingerprint;
    }

    String getModelName() {
        return modelName;
    }

    void start(File model, int threads, Listener listener) {
        try {
            stop();
            cancelled = false;
            if (model == null || !model.isFile()) throw new IOException("Elige o descarga un modelo GGUF.");
            File libDir = new File(activity.getApplicationInfo().nativeLibraryDir);
            File exe = new File(libDir, "libllama-server-exec.so");
            if (!exe.isFile()) throw new IOException("Falta el motor llama-server en este APK.");
            if (!exe.canExecute()) exe.setExecutable(true, false);
            apiKey = Main.secret(24);
            hostKey = Main.secret(24);
            modelName = model.getName();
            port = freePort();
            File files = activity.getFilesDir();
            File log = new File(files, "host-llama.log");
            String libPath = libDir.getAbsolutePath();
            ProcessBuilder pb = new ProcessBuilder(
                exe.getAbsolutePath(),
                "--host", "127.0.0.1",
                "--port", String.valueOf(port),
                "-m", model.getAbsolutePath(),
                "-t", String.valueOf(threads),
                "-tb", String.valueOf(threads),
                "-c", "4096",
                "-np", "1",
                "--no-webui",
                "--api-key", apiKey);
            pb.redirectErrorStream(true);
            pb.redirectOutput(ProcessBuilder.Redirect.to(log));
            Map<String, String> env = pb.environment();
            String oldLib = env.get("LD_LIBRARY_PATH");
            env.put("LD_LIBRARY_PATH", oldLib == null || oldLib.isEmpty() ? libPath : libPath + ":" + oldLib);
            env.put("GGML_BACKEND_PATH", libPath);
            env.put("HOME", files.getAbsolutePath());
            env.put("TMPDIR", files.getAbsolutePath());
            pb.directory(files);
            listener.onProgress("Cargando el modelo en el teléfono…");
            Process proc = pb.start();
            process = proc;
            boolean ready = false;
            for (int i = 0; i < 900; i++) {
                if (cancelled) throw new IOException("Inicio cancelado.");
                if (!proc.isAlive()) throw new IOException("El motor se cerró. " + logTail(log));
                if (probeHealth()) {
                    ready = true;
                    break;
                }
                if (i % 25 == 0) listener.onProgress("Cargando el modelo… " + (i / 5) + " s");
                try {
                    Thread.sleep(200);
                } catch (InterruptedException e) {
                    throw new IOException("Inicio cancelado.");
                }
            }
            if (cancelled) throw new IOException("Inicio cancelado.");
            if (!ready) throw new IOException("El modelo no respondió a tiempo. " + logTail(log));

            SSLContext tls = tlsContext();
            InetAddress bind = Main.localWifiAddress();
            boolean lan = bind != null;
            if (!lan) bind = InetAddress.getByName("127.0.0.1");
            SSLServerSocket ss;
            try {
                ss = (SSLServerSocket) tls.getServerSocketFactory().createServerSocket(47802, 8, bind);
            } catch (IOException first) {
                ss = (SSLServerSocket) tls.getServerSocketFactory().createServerSocket(0, 8, bind);
            }
            server = ss;
            int bound = ss.getLocalPort();
            url = "https://" + bind.getHostAddress() + ":" + bound;
            fingerprint = Main.fingerprint((X509Certificate) keyStore().getCertificate(ALIAS));
            active = true;
            acceptThread = new Thread(this::acceptLoop, "nexus-host");
            acceptThread.setDaemon(true);
            acceptThread.start();
            estadoTls = "Comprobando conexión segura";
            listener.onProgress(estadoTls);
            try (SSLSocket prueba = (SSLSocket) Main.contextoPc(fingerprint).getSocketFactory().createSocket()) {
                prueba.connect(new InetSocketAddress(bind, bound), 4000);
                prueba.setSoTimeout(5000);
                prueba.startHandshake();
                estadoTls = !lan ? "Solo en este celular. Conecta el Wi-Fi y reinicia la IA."
                    : bound != 47802 ? "Puerto 47802 ocupado. Reinicia el alojamiento para recibir solicitudes."
                    : "TLS verificado en el celular · esperando solicitudes";
            } catch (Exception fallo) {
                estadoTls = "Falló la prueba TLS local: " + fallo.getClass().getSimpleName();
                throw new IOException(estadoTls, fallo);
            }
            if (cancelled) throw new IOException("Inicio cancelado.");
            String info = "IA local activa · " + model.getName() + "\n"
                + "En otros equipos: " + url + "\n"
                + "Clave de la sesión: " + hostKey + "\n"
                + "SHA256: " + fingerprint + "\n"
                + (lan ? "Misma Wi-Fi privada. Detén el servidor para invalidar la clave."
                       : "Sin Wi-Fi: el chat local funciona; conéctate a Wi-Fi para compartirla.");
            listener.onStarted(info);
        } catch (Exception e) {
            boolean cancelado = cancelled;
            stop();
            if (!cancelado) listener.onError("No se pudo alojar la IA: " + message(e));
        }
    }

    void stop() {
        synchronized(this) { active = false; revoke(); }
        cancelled = true;
        if (server != null) {
            try {
                server.close();
            } catch (IOException ignored) {
            }
            server = null;
        }
        if (acceptThread != null) {
            acceptThread.interrupt();
            acceptThread = null;
        }
        Process p = process;
        process = null;
        if (p != null) {
            p.destroy();
            try {
                if (!p.waitFor(2, TimeUnit.SECONDS)) p.destroyForcibly();
            } catch (Exception ignored) {
                try {
                    p.destroyForcibly();
                } catch (Exception ignored2) {
                }
            }
        }
        busy = false;
    }

    JSONObject ask(String question, JSONArray history, boolean web) throws Exception {
        if (!isActive()) throw new IOException("La IA local no está activa.");
        if (!begin()) throw new IOException("Modelo ocupado. Reintenta en unos segundos.");
        try {
            JSONObject data = complete(buildMessages(question, history));
            data.put("distributed", false);
            data.put("offline", web);
            data.put("sources", new JSONArray());
            return data;
        } finally {
            end();
        }
    }

    private synchronized boolean begin() {
        if (busy) return false;
        busy = true;
        return true;
    }

    private synchronized void end() {
        busy = false;
    }

    private final Set<String> permisos = Collections.synchronizedSet(new HashSet<>());
    private String pending, denied;
    private long expires, retryAfter;
    private String lastId = "", lastCode = "", lastAddress = "";
    private android.app.AlertDialog dialogo;

    /** Aviso del sistema para que la solicitud se vea aunque NEXUS esté en segundo plano. */
    private void notificarSolicitud(String id, String code, String address) {
        try {
            android.app.NotificationManager nm = (android.app.NotificationManager)
                activity.getSystemService(Activity.NOTIFICATION_SERVICE);
            if (nm == null) return;
            String canal = "nexus-solicitudes";
            if (android.os.Build.VERSION.SDK_INT >= 26) {
                android.app.NotificationChannel ch = new android.app.NotificationChannel(
                    canal, "Solicitudes de conexión", android.app.NotificationManager.IMPORTANCE_HIGH);
                ch.setDescription("Avisos cuando un equipo quiere usar tu modelo");
                nm.createNotificationChannel(ch);
            }
            android.content.Intent abrir = new android.content.Intent(activity, Main.class);
            abrir.setFlags(android.content.Intent.FLAG_ACTIVITY_SINGLE_TOP | android.content.Intent.FLAG_ACTIVITY_CLEAR_TOP);
            int flags = android.app.PendingIntent.FLAG_UPDATE_CURRENT;
            if (android.os.Build.VERSION.SDK_INT >= 23) flags |= android.app.PendingIntent.FLAG_IMMUTABLE;
            android.app.PendingIntent pi = android.app.PendingIntent.getActivity(activity, 77, abrir, flags);
            android.app.Notification.Builder b = android.os.Build.VERSION.SDK_INT >= 26
                ? new android.app.Notification.Builder(activity, canal)
                : new android.app.Notification.Builder(activity);
            b.setSmallIcon(android.R.drawable.stat_notify_chat)
                .setContentTitle("Solicitud de conexión · " + code)
                .setContentText(address + " quiere usar tu modelo. Abre NEXUS para aceptar o rechazar.")
                .setTimeoutAfter(60000)
                .setAutoCancel(true)
                .setContentIntent(pi);
            nm.notify(77, b.build());
        } catch (Exception ignored) {
        }
    }

    private void quitarAviso() {
        try {
            android.app.NotificationManager nm = (android.app.NotificationManager)
                activity.getSystemService(Activity.NOTIFICATION_SERVICE);
            if (nm != null) nm.cancel(77);
        } catch (Exception ignored) {
        }
    }

    private synchronized void mostrarDialogo(final String id, final String code, final String address) {
        if (!active || !id.equals(pending) || android.os.SystemClock.elapsedRealtime() >= expires || activity.isFinishing() || activity.isDestroyed()) return;
        if (dialogo != null && dialogo.isShowing()) {
            if (id.equals(dialogo.getWindow().getDecorView().getTag())) return;
            dialogo.dismiss();
        }
        final android.app.AlertDialog prompt = new android.app.AlertDialog.Builder(activity)
            .setTitle("Solicitud de conexión · " + code)
            .setMessage(address + " quiere usar tu IA. Compara el código en ambos equipos. Aceptar permite procesar consultas con CPU y RAM mientras alojas el modelo, hasta que revoques el acceso. No habilita otras tareas.")
            .setPositiveButton("Aceptar", (dialog, which) -> decide(id, true))
            .setNegativeButton("Rechazar", (dialog, which) -> decide(id, false))
            .setOnCancelListener(dialog -> decide(id, false)).create();
        prompt.setOnDismissListener(dialog -> { if (dialogo == prompt) dialogo = null; });
        dialogo = prompt;
        prompt.getWindow().getDecorView().setTag(id);
        prompt.show();
        prompt.getWindow().getDecorView().postDelayed(() -> {
            if (prompt.isShowing() && !activity.isDestroyed()) prompt.dismiss();
        }, Math.max(1, expires - android.os.SystemClock.elapsedRealtime()));
    }

    /** Vuelve a mostrar el aviso si el celular estaba en segundo plano cuando llegó la solicitud. */
    synchronized void mostrarSolicitudPendiente() {
        if (!active || pending == null || android.os.SystemClock.elapsedRealtime() >= expires) return;
        final String id = lastId, code = lastCode, address = lastAddress;
        activity.runOnUiThread(() -> mostrarDialogo(id, code, address));
    }

    synchronized void revoke() {
        pending = null;
        permisos.clear();
        quitarAviso();
        activity.runOnUiThread(() -> {
            if (dialogo != null && pending == null) dialogo.dismiss();
        });
    }

    private synchronized void decide(String id, boolean accept) {
        if (!active || !id.equals(pending) || android.os.SystemClock.elapsedRealtime() >= expires) return;
        pending = null;
        quitarAviso();
        if (accept) permisos.add(id);
        else {
            denied = id;
            retryAfter = android.os.SystemClock.elapsedRealtime() + 60000;
        }
    }

    private synchronized int pair(String id, String address, String previous, boolean auto) {
        if (!active || id == null || !id.matches("[A-F0-9]{64}")) return 400;
        if (permisos.contains(id)) return 200;
        if (auto) return 403;
        if (previous != null && previous.matches("[a-zA-Z0-9_-]{24}"))
            permisos.remove(Lan.digest(previous));
        long now = android.os.SystemClock.elapsedRealtime();
        if (id.equals(denied) && now < retryAfter) return 403;
        if (pending != null && now < expires) return id.equals(pending) ? 202 : 429;
        pending = id;
        expires = now + 60000;
        lastId = id;
        lastAddress = address;
        lastCode = Lan.code(fingerprint, id);
        estadoTls = "Solicitud recibida desde " + address;
        notificarSolicitud(id, lastCode, address);
        final String code = lastCode;
        activity.runOnUiThread(() -> mostrarDialogo(id, code, address));
        return 202;
    }

    private void acceptLoop() {
        Semaphore slots = new Semaphore(12);
        while (active) {
            try {
                final SSLSocket client = (SSLSocket) server.accept();
                if (!slots.tryAcquire()) {
                    try {
                        client.close();
                    } catch (IOException ignored) {
                    }
                    continue;
                }
                new Thread(() -> {
                    try {
                        handle(client);
                    } catch (Exception ignored) {
                    } finally {
                        try {
                            client.close();
                        } catch (IOException ignored) {
                        }
                        slots.release();
                    }
                }).start();
            } catch (IOException e) {
                if (!active) break;
            }
        }
    }

    private void handle(SSLSocket socket) throws Exception {
        socket.setSoTimeout(15000);
        try {
            socket.startHandshake();
        } catch (IOException fallo) {
            estadoTls = "Falló la conexión TLS antes de recibir la solicitud: " + fallo.getClass().getSimpleName();
            throw fallo;
        }
        InputStream in = socket.getInputStream();
        OutputStream out = socket.getOutputStream();
        byte[] raw = new byte[16384];
        int total = 0;
        int headerEnd = -1;
        while (total < raw.length) {
            int n = in.read(raw, total, raw.length - total);
            if (n < 0) return;
            total += n;
            String partial = new String(raw, 0, total, StandardCharsets.ISO_8859_1);
            int idx = partial.indexOf("\r\n\r\n");
            if (idx >= 0) {
                headerEnd = idx + 4;
                break;
            }
        }
        if (headerEnd < 0) {
            write(out, 400, "text/plain; charset=utf-8", "Solicitud inválida".getBytes(StandardCharsets.UTF_8));
            return;
        }
        String head = new String(raw, 0, headerEnd - 4, StandardCharsets.ISO_8859_1);
        String[] lines = head.split("\r\n");
        if (lines.length == 0) return;
        String[] first = lines[0].split(" ");
        if (first.length < 2) {
            write(out, 400, "text/plain; charset=utf-8", "Solicitud inválida".getBytes(StandardCharsets.UTF_8));
            return;
        }
        String method = first[0];
        String path = first[1];
        int qpos = path.indexOf('?');
        if (qpos >= 0) path = path.substring(0, qpos);
        Map<String, String> headers = new HashMap<>();
        for (int i = 1; i < lines.length; i++) {
            int colon = lines[i].indexOf(':');
            if (colon > 0) {
                headers.put(lines[i].substring(0, colon).trim().toLowerCase(Locale.US),
                    lines[i].substring(colon + 1).trim());
            }
        }
        int length = 0;
        String cl = headers.get("content-length");
        if (cl != null) {
            try {
                length = Integer.parseInt(cl);
            } catch (NumberFormatException e) {
                write(out, 400, "application/json", jsonError("Solicitud inválida"));
                return;
            }
        }
        if (length < 0 || length > 32768) {
            write(out, 400, "application/json", jsonError("Solicitud demasiado grande"));
            return;
        }
        byte[] body = new byte[length];
        int already = Math.min(Math.max(0, total - headerEnd), length);
        if (already > 0) System.arraycopy(raw, headerEnd, body, 0, already);
        int got = already;
        while (got < length) {
            int n = in.read(body, got, length - got);
            if (n < 0) break;
            got += n;
        }
        if (method.equals("GET") && path.equals("/")) {
            byte[] html;
            try (InputStream page = activity.getAssets().open("movil.html")) {
                ByteArrayOutputStream buf = new ByteArrayOutputStream();
                byte[] chunk = new byte[8192];
                int n;
                while ((n = page.read(chunk)) != -1) buf.write(chunk, 0, n);
                html = buf.toByteArray();
            }
            String page = new String(html, StandardCharsets.UTF_8).replace(
                "<label id=\"web-row\" class=\"check\">",
                "<label id=\"web-row\" class=\"check\" hidden style=\"display:none\">");
            write(out, 200, "text/html; charset=utf-8", page.getBytes(StandardCharsets.UTF_8));
            return;
        }
        if (method.equals("POST") && path.equals("/pair")) {
            int status = pair(headers.get("x-nexus-id"), socket.getInetAddress().getHostAddress(),
                headers.get("x-nexus-previous"), "1".equals(headers.get("x-nexus-auto")));
            JSONObject result = new JSONObject();
            if (status == 200) result.put("activo", modelName);
            write(out, status, "application/json", result.toString().getBytes(StandardCharsets.UTF_8));
            return;
        }
        String auth = headers.get("authorization");
        boolean linked = auth != null && auth.matches("Bearer [a-zA-Z0-9_-]{24}")
            && permisos.contains(Lan.digest(auth.substring(7)));
        if (auth == null || !linked && !MessageDigest.isEqual(auth.getBytes(StandardCharsets.UTF_8),
                ("Bearer " + hostKey).getBytes(StandardCharsets.UTF_8))) {
            write(out, 403, "application/json", jsonError("Clave incorrecta o caducada"));
            return;
        }
        if (method.equals("POST") && path.equals("/stop")) {
            write(out, 200, "application/json", new JSONObject().put("ok", true).toString().getBytes(StandardCharsets.UTF_8));
            new Thread(() -> {
                try {
                    Thread.sleep(150);
                } catch (InterruptedException ignored) {
                }
                if (activity instanceof Main) activity.runOnUiThread(((Main) activity)::detenerHost);
            }, "nexus-stop").start();
            return;
        }
        if (method.equals("GET") && path.equals("/modelos")) {
            JSONObject data = new JSONObject();
            data.put("activo", modelName);
            data.put("disponibles", new JSONArray().put(modelName));
            write(out, 200, "application/json; charset=utf-8", data.toString().getBytes(StandardCharsets.UTF_8));
            return;
        }
        if (!method.equals("POST") || !path.equals("/chat")) {
            write(out, 404, "application/json", jsonError("No encontrado"));
            return;
        }
        JSONObject req;
        try {
            req = new JSONObject(new String(body, StandardCharsets.UTF_8));
        } catch (Exception e) {
            write(out, 400, "application/json", jsonError("Mensaje no válido"));
            return;
        }
        String question = req.optString("q", "").trim();
        JSONArray history = req.optJSONArray("history");
        if (history == null) history = new JSONArray();
        if (question.isEmpty() || question.length() > 2000) {
            write(out, 400, "application/json", jsonError("Mensaje no válido"));
            return;
        }
        if (!begin()) {
            write(out, 429, "application/json", jsonError("Modelo ocupado. Reintenta en unos segundos."));
            return;
        }
        try {
            JSONObject data = complete(buildMessages(question, history));
            data.put("distributed", false);
            data.put("offline", req.optBoolean("web", false));
            data.put("sources", new JSONArray());
            write(out, 200, "application/json; charset=utf-8", data.toString().getBytes(StandardCharsets.UTF_8));
        } catch (Exception e) {
            write(out, 503, "application/json", jsonError("No se pudo generar. Comprueba el modelo y la memoria del anfitrión."));
        } finally {
            end();
        }
    }

    private JSONArray buildMessages(String question, JSONArray history) throws Exception {
        JSONArray messages = new JSONArray();
        messages.put(new JSONObject().put("role", "system").put("content",
            "Responde en español de forma precisa, sin repetir."));
        int start = Math.max(0, history.length() - 6);
        for (int i = start; i < history.length(); i++) {
            JSONArray pair = history.optJSONArray(i);
            if (pair == null || pair.length() != 2) continue;
            String user = pair.optString(0, "");
            String assistant = pair.optString(1, "");
            if (user.isEmpty() && assistant.isEmpty()) continue;
            messages.put(new JSONObject().put("role", "user").put("content", slice(user, 400)));
            messages.put(new JSONObject().put("role", "assistant").put("content", slice(assistant, 500)));
        }
        messages.put(new JSONObject().put("role", "user").put("content", slice(question, 2000)));
        return messages;
    }

    private JSONObject complete(JSONArray messages) throws Exception {
        JSONObject req = new JSONObject();
        req.put("messages", messages);
        req.put("max_tokens", 300);
        req.put("temperature", 0.35);
        req.put("repeat_penalty", 1.15);
        req.put("cache_prompt", false);
        byte[] payload = req.toString().getBytes(StandardCharsets.UTF_8);
        HttpURLConnection conn = (HttpURLConnection) new URL("http://127.0.0.1:" + port + "/v1/chat/completions").openConnection();
        try {
            conn.setRequestMethod("POST");
            conn.setConnectTimeout(5000);
            conn.setReadTimeout(120000);
            conn.setDoOutput(true);
            conn.setRequestProperty("Authorization", "Bearer " + apiKey);
            conn.setRequestProperty("Content-Type", "application/json");
            try (OutputStream os = conn.getOutputStream()) {
                os.write(payload);
            }
            int code = conn.getResponseCode();
            InputStream stream = code >= 400 ? conn.getErrorStream() : conn.getInputStream();
            StringBuilder text = new StringBuilder();
            if (stream != null) {
                try (BufferedReader br = new BufferedReader(new InputStreamReader(stream, StandardCharsets.UTF_8))) {
                    String line;
                    while ((line = br.readLine()) != null) {
                        text.append(line);
                        if (text.length() > 131072) break;
                    }
                }
            }
            if (code != 200) throw new IOException("HTTP " + code);
            JSONObject data = new JSONObject(text.toString());
            String answer = data.getJSONArray("choices").getJSONObject(0).getJSONObject("message").getString("content").trim();
            if (answer.isEmpty()) throw new IOException("Respuesta vacía");
            JSONObject out = new JSONObject();
            out.put("text", answer);
            JSONObject usage = data.optJSONObject("usage");
            if (usage != null && usage.has("completion_tokens")) out.put("tokens", usage.optInt("completion_tokens"));
            return out;
        } finally {
            conn.disconnect();
        }
    }

    private boolean probeHealth() {
        HttpURLConnection conn = null;
        try {
            conn = (HttpURLConnection) new URL("http://127.0.0.1:" + port + "/health").openConnection();
            conn.setConnectTimeout(500);
            conn.setReadTimeout(500);
            conn.setRequestProperty("Authorization", "Bearer " + apiKey);
            int code = conn.getResponseCode();
            InputStream in = code >= 400 ? conn.getErrorStream() : conn.getInputStream();
            if (in != null) {
                try {
                    while (in.read() != -1) {
                    }
                } finally {
                    in.close();
                }
            }
            return code == 200;
        } catch (Exception e) {
            return false;
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    private KeyStore keyStore() throws Exception {
        KeyStore store = KeyStore.getInstance("AndroidKeyStore");
        store.load(null);
        if (!store.containsAlias(ALIAS)) {
            KeyPairGenerator generator = KeyPairGenerator.getInstance("EC", "AndroidKeyStore");
            generator.initialize(new KeyGenParameterSpec.Builder(ALIAS,
                KeyProperties.PURPOSE_SIGN | KeyProperties.PURPOSE_VERIFY)
                // TLS firma el resumen ya calculado por el proveedor.
                .setDigests(KeyProperties.DIGEST_NONE, KeyProperties.DIGEST_SHA256, KeyProperties.DIGEST_SHA384, KeyProperties.DIGEST_SHA512)
                .build());
            generator.generateKeyPair();
        }
        return store;
    }

    private SSLContext tlsContext() throws Exception {
        return tlsServidor(keyStore(), ALIAS);
    }

    // El certificado presentado debe coincidir con la huella del servicio elegido.
    static SSLContext tlsServidor(KeyStore store, String alias) throws Exception {
        PrivateKey key = (PrivateKey) store.getKey(alias, null);
        X509Certificate cert = (X509Certificate) store.getCertificate(alias);
        X509ExtendedKeyManager identidad = new X509ExtendedKeyManager() {
            public String[] getClientAliases(String t, Principal[] p) { return null; }
            public String chooseClientAlias(String[] t, Principal[] p, java.net.Socket s) { return null; }
            public String[] getServerAliases(String t, Principal[] p) {
                return "EC".equals(t) ? new String[]{alias} : null;
            }
            public String chooseServerAlias(String t, Principal[] p, java.net.Socket s) {
                return "EC".equals(t) ? alias : null;
            }
            public String chooseEngineServerAlias(String t, Principal[] p, SSLEngine e) {
                return chooseServerAlias(t, p, null);
            }
            public X509Certificate[] getCertificateChain(String a) {
                return alias.equals(a) ? new X509Certificate[]{cert} : null;
            }
            public PrivateKey getPrivateKey(String a) { return alias.equals(a) ? key : null; }
        };
        SSLContext tls = SSLContext.getInstance("TLS");
        tls.init(new KeyManager[]{identidad}, null, null);
        return tls;
    }

    private static int freePort() throws IOException {
        try (ServerSocket socket = new ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))) {
            return socket.getLocalPort();
        }
    }

    private static String slice(String text, int max) {
        if (text == null) return "";
        return text.length() > max ? text.substring(0, max) : text;
    }

    private static byte[] jsonError(String message) {
        try {
            return new JSONObject().put("error", message).toString().getBytes(StandardCharsets.UTF_8);
        } catch (Exception e) {
            return "{\"error\":\"Error\"}".getBytes(StandardCharsets.UTF_8);
        }
    }

    private static String message(Exception e) {
        String msg = e.getMessage();
        return msg == null || msg.trim().isEmpty() ? e.getClass().getSimpleName() : msg;
    }

    private static String logTail(File file) {
        try (FileInputStream in = new FileInputStream(file)) {
            long length = file.length();
            if (length > 900) in.skip(length - 900);
            ByteArrayOutputStream buf = new ByteArrayOutputStream();
            byte[] chunk = new byte[256];
            int n;
            while ((n = in.read(chunk)) != -1) buf.write(chunk, 0, n);
            String text = new String(buf.toByteArray(), StandardCharsets.UTF_8).trim();
            int idx = text.lastIndexOf('\n');
            String line = idx >= 0 ? text.substring(idx + 1) : text;
            return line.length() > 220 ? line.substring(line.length() - 220) : line;
        } catch (Exception e) {
            return "";
        }
    }

    private static void write(OutputStream out, int status, String type, byte[] body) throws IOException {
        String reason = status == 200 ? "OK" : status == 202 ? "Accepted" : status == 400 ? "Bad Request"
            : status == 403 ? "Forbidden" : status == 404 ? "Not Found"
            : status == 429 ? "Too Many Requests" : "Service Unavailable";
        String head = "HTTP/1.1 " + status + " " + reason + "\r\n"
            + "Content-Type: " + type + "\r\n"
            + "Content-Length: " + body.length + "\r\n"
            + "Cache-Control: no-store\r\n"
            + "Connection: close\r\n"
            + "Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'\r\n\r\n";
        out.write(head.getBytes(StandardCharsets.ISO_8859_1));
        out.write(body);
        out.flush();
    }
}
