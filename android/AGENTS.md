# AGENTS.md — carpeta android
## Propósito
Cliente Android y colaborador ARM64 de NEXUS bajo consentimiento.
## Archivos y avances
| Archivo | Estado | Qué hace | Última actualización |
|---|---|---|---|
| lib.rs | En curso | Control de recursos y servidor RPC GGML | 2026-12-27 |
| Main.java | En curso | Chat tipo ChatGPT en pestaña propia, pestaña Dispositivo para alojar IA o conectar al PC, autorización explícita de CPU/RAM y anuncio UDP de presencia con respaldo de difusión limitada y envío directo a la IP del PC | 2026-12-27 |
| Host.java | Hecho | Anfitrión local: inicia `llama-server` ARM64 en 127.0.0.1, sirve HTTPS en 47802 con certificado de AndroidKeyStore, atiende `/`, `/modelos` y `/chat` con clave efímera y comparte el mismo motor con el chat nativo | 2026-12-27 |
| Worker.java | En curso | Proceso de cálculo y túnel TLS | 2026-12-27 |
| AndroidManifest.xml | En curso | Permisos y procesos; `usesCleartextTraffic` para el llama-server local en 127.0.0.1; versión 0.2.0-beta.1 (código 3) | 2026-12-27 |
| build.ps1 | En curso | Empaquetado y firma de prueba; incluye `llama-server` y bibliotecas ARM64 de llama.cpp b13735, `movil.html` como asset y genera `target/Nexus-Android-LAN.apk` | 2026-12-27 |
## Decisiones
- 2026-12-27 — Android solicitado explícitamente. Cálculo limitado al primer plano, sin transferencia del GGUF completo.
- 2026-12-27 — El anuncio de presencia se envía a la dirección de difusión de cada interfaz; si no existe, usa `255.255.255.255`, y si el campo de IP del PC tiene una IPv4 privada, envía directamente a esa IP. El APK se recompiló y se verificó que incluye la casilla «Mostrar mi celular en la red privada».
- 2026-12-27 — El celular puede alojar un GGUF local (elegido del teléfono o descargado de Qwen 2.5 0.5B con SHA-256) solo tras marcar la autorización explícita de CPU y RAM. `Host.java` lanza `llama-server` ARM64 como `libllama-server-exec.so` desde `nativeLibraryDir`, lo expone en `127.0.0.1` y publica HTTPS en 47802 con clave efímera y huella; el chat nativo usa el motor directamente. Se detiene al salir de la app. La UI nativa tiene pestañas Chat y Dispositivo, con chat tipo ChatGPT.
- 2026-12-27 — Verificado en Windows: `build.ps1` genera y firma `target/Nexus-Android-LAN.apk` (12.3 MB) con `movil.html`, `classes.dex` (incluye `Host`) y 10 librerías ARM64; `Host.java` compila con ECJ. No se probó en teléfono físico el arranque de `llama-server`, la descarga del GGUF ni la UI.
## Pendientes
- [ ] Validar con dispositivo físico y anfitrión Windows.
- [ ] Probar en un teléfono físico el alojamiento local (`Host.java`), la descarga y verificación SHA-256 del GGUF, el chat nativo y la página móvil servida por el teléfono.
