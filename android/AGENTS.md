# AGENTS.md — carpeta android
## Propósito
Cliente Android y colaborador ARM64 de NEXUS bajo consentimiento.
## Archivos y avances
| Archivo | Estado | Qué hace | Última actualización |
|---|---|---|---|
| lib.rs | En curso | Control de recursos y servidor RPC GGML | 2026-12-27 |
| Main.java | En curso | Chat local y autorización | 2026-12-27 |
| Worker.java | En curso | Proceso de cálculo y túnel TLS | 2026-12-27 |
| AndroidManifest.xml | En curso | Permisos y procesos | 2026-12-27 |
| build.ps1 | En curso | Empaquetado y firma de prueba | 2026-12-27 |
## Decisiones
- 2026-12-27 — Android solicitado explícitamente. Cálculo limitado al primer plano, sin transferencia del GGUF completo.
## Pendientes
- [ ] Validar con dispositivo físico y anfitrión Windows.
