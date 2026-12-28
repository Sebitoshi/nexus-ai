# AGENTS.md — carpeta android
## Propósito
Cliente Android y colaborador ARM64 de NEXUS bajo consentimiento.
## Archivos y avances
| Archivo | Estado | Qué hace | Última actualización |
|---|---|---|---|
| lib.rs | En curso | Control de recursos y servidor RPC GGML | 2026-12-27 |
| Main.java | En curso | Chat local, autorización y anuncio UDP de presencia con respaldo de difusión limitada y envío directo a la IP del PC | 2026-12-27 |
| Worker.java | En curso | Proceso de cálculo y túnel TLS | 2026-12-27 |
| AndroidManifest.xml | En curso | Permisos y procesos | 2026-12-27 |
| build.ps1 | En curso | Empaquetado y firma de prueba; genera `target/Nexus-Android-LAN.apk` | 2026-12-27 |
## Decisiones
- 2026-12-27 — Android solicitado explícitamente. Cálculo limitado al primer plano, sin transferencia del GGUF completo.
- 2026-12-27 — El anuncio de presencia se envía a la dirección de difusión de cada interfaz; si no existe, usa `255.255.255.255`, y si el campo de IP del PC tiene una IPv4 privada, envía directamente a esa IP. El APK se recompiló y se verificó que incluye la casilla «Mostrar mi celular en la red privada».
## Pendientes
- [ ] Validar con dispositivo físico y anfitrión Windows.
