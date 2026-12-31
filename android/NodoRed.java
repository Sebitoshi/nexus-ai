package ai.nexus;

import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.ByteArrayOutputStream;
import java.io.DataInputStream;
import java.io.DataOutputStream;
import java.io.EOFException;
import java.io.IOException;
import java.net.InetSocketAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;

/**
 * Nodo P2P de la LAN compatible con proto/nexus.proto (v1).
 * Solo comparte CPU y RAM si el propietario lo autoriza y ejecuta tareas de texto
 * sin contraseñas ni códigos de emparejamiento.
 */
final class NodoRed {
    static final int PUERTO = 47803;
    private static final int MAX_MENSAJE = 1024 * 1024;
    private static final int VERSION_PROTOCOLO = 1;

    interface Aviso {
        void onError(String mensaje);
    }

    private final String id;
    private final String nombre;
    private final int cpu;
    private final int ramMiB;
    private final Aviso aviso;
    private volatile boolean activo = true;
    private ServerSocket servidor;

    NodoRed(String id, String nombre, int cpu, int ramMiB, Aviso aviso) {
        this.id = id;
        this.nombre = nombre;
        this.cpu = Math.max(1, cpu);
        this.ramMiB = Math.max(1, ramMiB);
        this.aviso = aviso;
    }

    void iniciar() throws IOException {
        servidor = new ServerSocket();
        servidor.setReuseAddress(true);
        servidor.bind(new InetSocketAddress(PUERTO));
        Thread hilo = new Thread(this::aceptar, "nexus-p2p");
        hilo.setDaemon(true);
        hilo.start();
    }

    void detener() {
        activo = false;
        ServerSocket s = servidor;
        servidor = null;
        if (s != null) {
            try {
                s.close();
            } catch (IOException ignored) {
            }
        }
    }

    private void aceptar() {
        ServerSocket s = servidor;
        while (activo && s != null) {
            try {
                final Socket cliente = s.accept();
                Thread t = new Thread(() -> atender(cliente), "nexus-p2p-cliente");
                t.setDaemon(true);
                t.start();
            } catch (IOException e) {
                if (!activo) return;
                if (aviso != null) aviso.onError("No se pudo aceptar una conexión en la red.");
            }
        }
    }

    private void atender(Socket cliente) {
        try (Socket s = cliente) {
            s.setSoTimeout(15000);
            DataInputStream in = new DataInputStream(new BufferedInputStream(s.getInputStream()));
            DataOutputStream out = new DataOutputStream(new BufferedOutputStream(s.getOutputStream()));
            Mensaje m = leer(in);
            if (m == null || m.campo != 1) return;
            escribir(out, campoBytes(1, saludo()));
            m = leer(in);
            if (m == null) return;
            if (m.campo == 3) {
                escribir(out, campoBytes(4, respuestaRecursos()));
            } else if (m.campo == 5) {
                escribir(out, campoBytes(6, respuestaTarea(m.datos)));
            }
        } catch (Exception ignored) {
        }
    }

    private byte[] saludo() throws IOException {
        ByteArrayOutputStream b = new ByteArrayOutputStream();
        agregar(b, campoEntero(1, VERSION_PROTOCOLO));
        agregar(b, campoTexto(2, id));
        agregar(b, campoTexto(3, nombre));
        return b.toByteArray();
    }

    private byte[] respuestaRecursos() throws IOException {
        ByteArrayOutputStream b = new ByteArrayOutputStream();
        agregar(b, campoTexto(1, id));
        agregar(b, campoEntero(2, 1));
        byte[] recursosCpu = recurso(1, "CPU", cpu, "nucleos");
        byte[] recursosRam = recurso(3, "RAM", ramMiB, "MiB");
        agregar(b, campoBytes(3, recursosCpu));
        agregar(b, campoBytes(3, recursosRam));
        agregar(b, campoBytes(4, recursosCpu));
        agregar(b, campoBytes(4, recursosRam));
        return b.toByteArray();
    }

    private static byte[] recurso(int tipo, String nombre, double cantidad, String unidad)
            throws IOException {
        ByteArrayOutputStream b = new ByteArrayOutputStream();
        agregar(b, campoEntero(1, tipo));
        agregar(b, campoTexto(2, nombre));
        agregar(b, campoDouble(3, cantidad));
        agregar(b, campoTexto(4, unidad));
        return b.toByteArray();
    }

    private byte[] respuestaTarea(byte[] solicitud) throws IOException {
        List<Campo> campos = parseCampos(solicitud);
        String idTarea = texto(campos, 1);
        String idOrigen = texto(campos, 2);
        String tipo = texto(campos, 3);
        byte[] carga = bytes(campos, 4);
        if (idTarea.isEmpty() || idTarea.length() > 128) {
            return respuestaTarea("", false, false, new byte[0], "solicitud de tarea sin id");
        }
        if (idOrigen.isEmpty() || idOrigen.length() > 128) {
            return respuestaTarea(idTarea, false, false, new byte[0],
                    "solicitud de tarea sin nodo de origen");
        }
        if (tipo.isEmpty() || tipo.length() > 64) {
            return respuestaTarea(idTarea, false, false, new byte[0],
                    "solicitud de tarea sin tipo");
        }
        if (carga.length > MAX_MENSAJE) {
            return respuestaTarea(idTarea, false, false, new byte[0],
                    "carga de tarea demasiado grande");
        }
        try {
            byte[] resultado = ejecutarTarea(tipo, carga);
            if (resultado.length > MAX_MENSAJE) {
                throw new IOException("resultado de tarea demasiado grande");
            }
            return respuestaTarea(idTarea, true, true, resultado, "");
        } catch (Exception e) {
            String error = e.getMessage() == null ? "tarea inválida" : e.getMessage();
            if (error.length() > 256) error = error.substring(0, 256);
            return respuestaTarea(idTarea, true, false, new byte[0], error);
        }
    }

    private byte[] respuestaTarea(
            String idTarea, boolean aceptada, boolean completada, byte[] resultado, String error)
            throws IOException {
        ByteArrayOutputStream b = new ByteArrayOutputStream();
        agregar(b, campoTexto(1, idTarea));
        agregar(b, campoTexto(2, id));
        agregar(b, campoEntero(3, aceptada ? 1 : 0));
        agregar(b, campoEntero(4, completada ? 1 : 0));
        if (resultado.length > 0) agregar(b, campoBytes(5, resultado));
        if (!error.isEmpty()) agregar(b, campoTexto(6, error));
        return b.toByteArray();
    }

    private static byte[] ejecutarTarea(String tipo, byte[] carga) throws IOException {
        String text = new String(carga, StandardCharsets.UTF_8);
        switch (tipo) {
            case "echo":
                return carga;
            case "contar":
                return String.valueOf(text.codePointCount(0, text.length()))
                        .getBytes(StandardCharsets.UTF_8);
            case "mayusculas":
                return text.toUpperCase(Locale.ROOT).getBytes(StandardCharsets.UTF_8);
            case "minusculas":
                return text.toLowerCase(Locale.ROOT).getBytes(StandardCharsets.UTF_8);
            case "invertir": {
                int[] puntos = text.codePoints().toArray();
                StringBuilder s = new StringBuilder(text.length());
                for (int i = puntos.length - 1; i >= 0; i--) s.appendCodePoint(puntos[i]);
                return s.toString().getBytes(StandardCharsets.UTF_8);
            }
            case "palabras": {
                String limpio = text.trim();
                int n = limpio.isEmpty() ? 0 : limpio.split("\\s+").length;
                return String.valueOf(n).getBytes(StandardCharsets.UTF_8);
            }
            case "resumir": {
                String limpio = text.trim();
                if (limpio.isEmpty()) throw new IOException("carga inválida: texto vacío");
                String[] partes = limpio.split("\\s+");
                StringBuilder s = new StringBuilder();
                for (int i = 0; i < Math.min(8, partes.length); i++) {
                    if (i > 0) s.append(' ');
                    s.append(partes[i]);
                }
                if (partes.length > 8) s.append('…');
                return s.toString().getBytes(StandardCharsets.UTF_8);
            }
            default:
                throw new IOException("tipo de tarea no soportado: " + tipo);
        }
    }

    private static final class Mensaje {
        int campo;
        byte[] datos;
    }

    private static final class Campo {
        int numero;
        int tipo;
        long entero;
        byte[] datos;
    }

    private static void escribir(DataOutputStream out, byte[] payload) throws IOException {
        if (payload.length == 0 || payload.length > MAX_MENSAJE) {
            throw new IOException("tamaño de mensaje inválido");
        }
        out.writeInt(payload.length);
        out.write(payload);
        out.flush();
    }

    private static Mensaje leer(DataInputStream in) throws IOException {
        int n;
        try {
            n = in.readInt();
        } catch (EOFException e) {
            return null;
        }
        if (n <= 0 || n > MAX_MENSAJE) throw new IOException("tamaño de mensaje inválido");
        byte[] data = new byte[n];
        in.readFully(data);
        for (Campo c : parseCampos(data)) {
            if (c.numero >= 1 && c.numero <= 6 && c.tipo == 2) {
                Mensaje m = new Mensaje();
                m.campo = c.numero;
                m.datos = c.datos == null ? new byte[0] : c.datos;
                return m;
            }
        }
        return null;
    }

    private static List<Campo> parseCampos(byte[] data) throws IOException {
        List<Campo> lista = new ArrayList<>();
        int[] p = {0};
        while (p[0] < data.length) {
            long clave = leerVarint(data, p);
            int numero = (int) (clave >>> 3);
            int tipo = (int) (clave & 7);
            if (numero <= 0) throw new IOException("campo inválido");
            Campo c = new Campo();
            c.numero = numero;
            c.tipo = tipo;
            if (tipo == 0) {
                c.entero = leerVarint(data, p);
            } else if (tipo == 1) {
                if (p[0] + 8 > data.length) throw new IOException("campo fijo incompleto");
                p[0] += 8;
            } else if (tipo == 2) {
                long largo = leerVarint(data, p);
                if (largo < 0 || largo > data.length - p[0]) {
                    throw new IOException("campo largo inválido");
                }
                c.datos = Arrays.copyOfRange(data, p[0], p[0] + (int) largo);
                p[0] += (int) largo;
            } else if (tipo == 5) {
                if (p[0] + 4 > data.length) throw new IOException("campo fijo incompleto");
                p[0] += 4;
            } else {
                throw new IOException("tipo de campo inválido");
            }
            lista.add(c);
        }
        return lista;
    }

    private static long leerVarint(byte[] data, int[] p) throws IOException {
        long valor = 0;
        int shift = 0;
        while (true) {
            if (p[0] >= data.length || shift > 63) throw new IOException("varint inválido");
            int b = data[p[0]++] & 255;
            valor |= (long) (b & 127) << shift;
            if ((b & 128) == 0) return valor;
            shift += 7;
        }
    }

    private static byte[] bytes(List<Campo> campos, int numero) {
        for (Campo c : campos) {
            if (c.numero == numero && c.tipo == 2 && c.datos != null) return c.datos;
        }
        return new byte[0];
    }

    private static String texto(List<Campo> campos, int numero) {
        return new String(bytes(campos, numero), StandardCharsets.UTF_8);
    }

    private static void agregar(ByteArrayOutputStream out, byte[] campo) {
        out.write(campo, 0, campo.length);
    }

    private static void escribirVarint(ByteArrayOutputStream out, long valor) {
        while ((valor & ~0x7FL) != 0) {
            out.write((int) ((valor & 0x7F) | 0x80));
            valor >>>= 7;
        }
        out.write((int) valor);
    }

    private static byte[] campoBytes(int numero, byte[] datos) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        escribirVarint(out, ((long) numero << 3) | 2);
        escribirVarint(out, datos.length);
        out.write(datos, 0, datos.length);
        return out.toByteArray();
    }

    private static byte[] campoEntero(int numero, long valor) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        escribirVarint(out, ((long) numero << 3));
        escribirVarint(out, valor);
        return out.toByteArray();
    }

    private static byte[] campoTexto(int numero, String valor) {
        return campoBytes(numero, valor.getBytes(StandardCharsets.UTF_8));
    }

    private static byte[] campoDouble(int numero, double valor) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        escribirVarint(out, ((long) numero << 3) | 1);
        long bits = Double.doubleToRawLongBits(valor);
        for (int i = 0; i < 8; i++) out.write((int) ((bits >>> (8 * i)) & 0xFF));
        return out.toByteArray();
    }
}
