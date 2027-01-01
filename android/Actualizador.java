package ai.nexus;

import android.app.*;
import android.content.*;
import android.content.pm.*;
import android.net.*;
import android.os.Build;
import android.provider.Settings;
import android.widget.*;
import java.io.*;
import java.net.URL;
import java.util.Arrays;
import javax.net.ssl.HttpsURLConnection;
import org.json.*;

public final class Actualizador {
    static final String REPO = "Sebitoshi/nexus-ai";
    static final String AUTO = "actualizarAutomaticamente";
    static final long MAX = 100L * 1024 * 1024;
    final Main app;
    final TextView estado, boton;
    final PackageInfo actual;
    boolean ocupado, visible, permiso;
    File listo;

    Actualizador(Main a, LinearLayout panel) {
        app = a;
        try {
            actual = a.getPackageManager().getPackageInfo(a.getPackageName(), PackageManager.GET_SIGNING_CERTIFICATES);
        } catch (PackageManager.NameNotFoundException e) { throw new IllegalStateException(e); }
        a.seccion(panel, "Actualizaciones · " + actual.versionName);
        CheckBox automatico = a.check("Buscar y descargar al abrir en redes sin límite de datos");
        automatico.setChecked(a.prefs().getBoolean(AUTO, false));
        a.addFull(panel, automatico);
        estado = a.textoBase("GitHub · Incluye betas. Android pedirá confirmar la instalación.", 13, Main.TENUE, false);
        a.addFull(panel, estado);
        boton = a.boton("Buscar actualización", false, v -> {
            if (listo != null) instalar(); else buscar(true);
        });
        a.addFull(panel, boton);
        automatico.setOnCheckedChangeListener((v, on) -> {
            a.prefs().edit().putBoolean(AUTO, on).apply();
            if (on) buscar(false);
        });
    }

    void inicio() {
        visible = true;
        if (permiso) {
            permiso = false;
            if (app.getPackageManager().canRequestPackageInstalls()) instalar();
            else estado.setText("Permiso pendiente. Pulsa Instalar para volver a intentarlo.");
        } else if (listo == null && app.prefs().getBoolean(AUTO, false)) buscar(false);
    }

    boolean permitido() {
        ConnectivityManager cm = app.getSystemService(ConnectivityManager.class);
        return app.prefs().getBoolean(AUTO, false) && cm.getActiveNetwork() != null && !cm.isActiveNetworkMetered();
    }

    void buscar(boolean manual) {
        if (ocupado || listo != null) return;
        long ahora = System.currentTimeMillis();
        if (!manual) {
            if (!permitido()) { estado.setText("Esperando una red sin límite de datos."); return; }
            long delta = ahora - app.prefs().getLong("ultimaBusqueda", 0);
            if (delta >= 0 && delta < 6 * 3600000L) return;
        }
        ocupado = true;
        boton.setEnabled(false);
        estado.setText("Consultando versiones en GitHub…");
        new Thread(() -> {
            try {
                File apk = descargar(manual);
                if (apk == null) app.prefs().edit().putLong("ultimaBusqueda", ahora).apply();
                app.runOnUiThread(() -> {
                    fin(apk == null ? "No hay una versión más reciente." : "Actualización verificada y lista.");
                    listo = apk;
                    if (apk == null) return;
                    boton.setText("Instalar actualización");
                    if (visible && !app.isFinishing() && !app.isDestroyed())
                        new AlertDialog.Builder(app).setTitle("Nueva versión de NEXUS")
                            .setMessage("La actualización está lista. Instalar reiniciará la app.")
                            .setPositiveButton("Instalar", (d, i) -> instalar())
                            .setNegativeButton("Más tarde", null).show();
                });
            } catch (Exception e) {
                app.runOnUiThread(() -> fin("No se pudo actualizar. " + Main.mensaje(e)));
            }
        }, "nexus-actualizacion").start();
    }

    void fin(String texto) {
        ocupado = false;
        boton.setEnabled(true);
        estado.setText(texto);
    }

    void leer(String url, OutputStream out, long limite, boolean manual) throws Exception {
        HttpsURLConnection c = (HttpsURLConnection)new URL(url).openConnection();
        c.setRequestProperty("User-Agent", "Nexus-Mobile/" + actual.versionName);
        c.setConnectTimeout(10000);
        c.setReadTimeout(20000);
        try {
            if (c.getResponseCode() != 200) throw new IOException("GitHub HTTP " + c.getResponseCode());
            try (InputStream in = c.getInputStream()) {
                byte[] b = new byte[65536];
                long total = 0, revisar = 0;
                for (int n; (n = in.read(b)) != -1;) {
                    if (!manual && total >= revisar) {
                        if (!permitido()) throw new IOException("Descarga automática suspendida.");
                        revisar = total + 524288;
                    }
                    total += n;
                    if (total > limite) throw new IOException("Tamaño no válido.");
                    out.write(b, 0, n);
                }
            }
        } finally { c.disconnect(); }
    }

    File descargar(boolean manual) throws Exception {
        ByteArrayOutputStream datos = new ByteArrayOutputStream();
        leer("https://api.github.com/repos/" + REPO + "/releases?per_page=30", datos, 4194304, manual);
        JSONArray versiones = new JSONArray(datos.toString("UTF-8"));
        long codigo = actual.getLongVersionCode();
        JSONObject mejor = null;
        for (int i = 0; i < versiones.length(); i++) {
            JSONObject release = versiones.getJSONObject(i);
            if (release.optBoolean("draft")) continue;
            JSONArray assets = release.getJSONArray("assets");
            for (int j = 0; j < assets.length(); j++) {
                JSONObject asset = assets.getJSONObject(j);
                String nombre = asset.optString("name");
                if (!nombre.matches("Nexus-Mobile-[0-9]{1,10}[.]apk")) continue;
                long v = Long.parseLong(nombre.substring(13, nombre.length() - 4));
                if (v > codigo && "uploaded".equals(asset.optString("state"))) {
                    codigo = v;
                    mejor = asset;
                }
            }
        }
        if (mejor == null) return null;
        String url = mejor.getString("browser_download_url");
        long size = mejor.getLong("size");
        if (!url.startsWith("https://github.com/" + REPO + "/releases/download/") || size <= 0 || size > MAX)
            throw new IOException("Origen o tamaño no válido.");
        File apk = new File(app.getCacheDir(), "Nexus-Mobile-" + codigo + ".apk");
        if (apk.isFile() && apk.length() == size && valido(apk, codigo)) return apk;
        app.runOnUiThread(() -> estado.setText("Descargando actualización…"));
        File tmp = File.createTempFile("nexus-", ".apk", app.getCacheDir());
        try {
            try (OutputStream out = new FileOutputStream(tmp)) { leer(url, out, size, manual); }
            String hash = mejor.optString("digest", "");
            if (tmp.length() != size || (hash.startsWith("sha256:") && !hash.equalsIgnoreCase("sha256:" + Main.sha256(tmp)))
                    || !valido(tmp, codigo)) throw new IOException("El APK no pasó la verificación.");
            if (!tmp.renameTo(apk)) throw new IOException("No se pudo guardar el APK.");
            return apk;
        } finally { tmp.delete(); }
    }

    boolean valido(File apk, long codigo) {
        PackageInfo p = app.getPackageManager().getPackageArchiveInfo(apk.getPath(), PackageManager.GET_SIGNING_CERTIFICATES);
        return p != null && actual.packageName.equals(p.packageName) && p.getLongVersionCode() == codigo
            && codigo > actual.getLongVersionCode() && actual.signingInfo != null && p.signingInfo != null
            && Arrays.equals(actual.signingInfo.getApkContentsSigners(), p.signingInfo.getApkContentsSigners());
    }

    void instalar() {
        if (ocupado || listo == null) return;
        if (!app.getPackageManager().canRequestPackageInstalls()) {
            try {
                permiso = true;
                app.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:" + actual.packageName)));
            } catch (Exception e) { permiso = false; fin("Autoriza instalar apps desde NEXUS en Ajustes."); }
            return;
        }
        ocupado = true;
        boton.setEnabled(false);
        new Thread(() -> {
            PackageInstaller pi = app.getPackageManager().getPackageInstaller();
            int id = -1;
            try {
                PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
                params.setAppPackageName(actual.packageName);
                id = pi.createSession(params);
                try (PackageInstaller.Session s = pi.openSession(id)) {
                    try (InputStream in = new FileInputStream(listo); OutputStream out = s.openWrite("base.apk", 0, listo.length())) {
                        byte[] b = new byte[65536];
                        for (int n; (n = in.read(b)) != -1;) out.write(b, 0, n);
                        s.fsync(out);
                    }
                    int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
                    PendingIntent resultado = PendingIntent.getBroadcast(app, id, new Intent(app, Resultado.class), flags);
                    s.commit(resultado.getIntentSender());
                }
                app.runOnUiThread(() -> fin("Confirma la instalación en Android."));
            } catch (Exception e) {
                if (id >= 0) try { pi.abandonSession(id); } catch (Exception ignored) {}
                app.runOnUiThread(() -> fin("Error de instalación. " + Main.mensaje(e)));
            }
        }, "nexus-instalar").start();
    }

    public static class Resultado extends BroadcastReceiver {
        @Override public void onReceive(Context c, Intent i) {
            int estado = i.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (estado == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                @SuppressWarnings("deprecation")
                Intent confirmar = Build.VERSION.SDK_INT >= 33
                    ? i.getParcelableExtra(Intent.EXTRA_INTENT, Intent.class)
                    : i.getParcelableExtra(Intent.EXTRA_INTENT);
                if (confirmar != null) {
                    c.startActivity(confirmar.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
                    return;
                }
            }
            if (estado != PackageInstaller.STATUS_SUCCESS)
                Toast.makeText(c, "No se instaló. Reintenta desde Dispositivo.", Toast.LENGTH_LONG).show();
        }
    }
}
