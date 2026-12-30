package ai.nexus;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

/** Anuncio UDP de presencia compatible con nexus.proto (Protocol Buffers). */
final class Lan {
    static String digest(String value) {
        try {
            byte[] bytes = java.security.MessageDigest.getInstance("SHA-256")
                .digest(value.getBytes(StandardCharsets.US_ASCII));
            StringBuilder result = new StringBuilder();
            for (byte b : bytes) result.append(String.format(java.util.Locale.US, "%02X", b & 255));
            return result.toString();
        } catch (java.security.NoSuchAlgorithmException impossible) {
            throw new AssertionError(impossible);
        }
    }

    static String code(String fingerprint, String id) {
        return digest(fingerprint + id).substring(0, 10);
    }

    static final int PUERTO = 47801;

    static final class Anuncio {
        final String id, nombre;
        final int puerto;

        Anuncio(String id, String nombre, int puerto) {
            this.id = id;
            this.nombre = nombre;
            this.puerto = puerto;
        }
    }

    private Lan() {
    }

    // Anuncio v1 de nexus.proto. Solo ASCII corto y puerto UDP de presencia.
    static byte[] presence(String id, String label) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        out.write(8);
        out.write(1);
        out.write(18);
        out.write(id.length());
        out.write(id.getBytes("US-ASCII"));
        out.write(26);
        out.write(label.length());
        out.write(label.getBytes("US-ASCII"));
        out.write(32);
        out.write(0xbb);
        out.write(0xf5);
        out.write(2);
        return out.toByteArray();
    }

    static Anuncio parse(byte[] data, int len) {
        int version = 0, puerto = 0, i = 0;
        String id = "", nombre = "";
        while (i < len) {
            long clave = 0;
            int shift = 0;
            while (true) {
                if (i >= len || shift > 63) return null;
                int b = data[i++] & 255;
                clave |= (long) (b & 127) << shift;
                if ((b & 128) == 0) break;
                shift += 7;
            }
            int campo = (int) (clave >>> 3), tipo = (int) (clave & 7);
            if (campo == 0) return null;
            if (tipo == 0) {
                long valor = 0;
                shift = 0;
                while (true) {
                    if (i >= len || shift > 63) return null;
                    int b = data[i++] & 255;
                    valor |= (long) (b & 127) << shift;
                    if ((b & 128) == 0) break;
                    shift += 7;
                }
                if (campo == 1) version = (int) valor;
                else if (campo == 4) puerto = (int) valor;
            } else if (tipo == 2) {
                long largo = 0;
                shift = 0;
                while (true) {
                    if (i >= len || shift > 63) return null;
                    int b = data[i++] & 255;
                    largo |= (long) (b & 127) << shift;
                    if ((b & 128) == 0) break;
                    shift += 7;
                }
                if (largo < 0 || largo > len - i || largo > 512) return null;
                int n = (int) largo;
                if (campo == 2) id = new String(data, i, n, StandardCharsets.UTF_8);
                else if (campo == 3) nombre = new String(data, i, n, StandardCharsets.UTF_8);
                i += n;
            } else if (tipo == 5) {
                if (len - i < 4) return null;
                i += 4;
            } else if (tipo == 1) {
                if (len - i < 8) return null;
                i += 8;
            } else {
                return null;
            }
        }
        if (version != 1 || id.isEmpty() || nombre.isEmpty() || id.length() > 128 || nombre.length() > 128 || puerto < 0 || puerto > 65535) return null;
        return new Anuncio(id, nombre, puerto);
    }
}
