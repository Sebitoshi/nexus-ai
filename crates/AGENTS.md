# AGENTS.md — carpeta crates/

## Propósito
Paquetes del workspace de Cargo. El manifiesto raíz define los miembros, la versión y las dependencias compartidas (`slint`, `slint-build` y las rutas entre paquetes que ya se usan). Las rutas de los paquetes sin conectar se agregan cuando se usen.

## Paquetes
| Paquete | Tipo | Estado | Qué hace | Su guía |
|---|---|---|---|---|
| `nexus-app` | Binario `nexus-ai` | Hecho (v1) | Punto de entrada y capa de aplicación; nodo P2P real, consentimiento en SQLite, límites y supervisión | `nexus-app/AGENTS.md` |
| `nexus-ui` | Librería `nexus_ui` | Hecho | Ventana Slint con pantallas principal, equipos y recursos (`ui/main.slint`) | `nexus-ui/AGENTS.md` |
| `nexus-resources` | Librería `nexus_resources` | Hecho (v1) | Autorización en SQLite (fecha, alcance, retirada), límites configurables y administrador de recursos | `nexus-resources/AGENTS.md` |
| `nexus-platform` | Librería `nexus_platform` | Hecho (solo Windows) | Abstracciones del sistema y detección real de hardware (CPU, RAM, disco, GPU, modelos) | `nexus-platform/AGENTS.md` |
| `nexus-p2p` | Librería `nexus_p2p` | Hecho (v1) | Nodo P2P por TCP con Protocol Buffers (recursos y capacidades resumidas) y descubrimiento UDP | `nexus-p2p/AGENTS.md` |
| `nexus-ai` | Librería `nexus_ai_engine` | Hecho | Motor de IA con modelos locales (`llama.cpp`) | `nexus-ai/AGENTS.md` |
| `nexus-vscode` | Librería `nexus_vscode` | Hecho | Extensión e integración con VS Code | `nexus-vscode/AGENTS.md` |
| `nexus-editor` | Binario `nexus-editor` | Hecho (v1) | Editor de código con Slint y panel de IA local conectado por `nexus-ai --consulta` | `nexus-editor/AGENTS.md` |

## Decisiones
- 2026-12-30 — Nuevo paquete `nexus-editor` (binario `nexus-editor`) para el editor de código con IA local. Se conecta al motor con el subproceso `nexus-ai --consulta`; no modifica `nexus-ai` ni la aplicación.
- 2026-12-27 — Reorganización en Cargo Workspaces con `resolver = "3"`, versión y edición compartidas (`0.1.0`, 2021).
- 2026-12-27 — El binario se llama `nexus-ai` y lo genera el paquete `nexus-app`. El motor se llama `nexus-ai` como paquete y `nexus_ai_engine` como librería para no confundirlos.
- 2026-12-27 — Los módulos centrales (`nexus-p2p`, `nexus-ai`, `nexus-resources`) no dependen de Windows ni de Slint.
- 2026-12-27 — `nexus-app` solo declara las dependencias que usa (`slint`, `nexus-ui`, `nexus-resources`, `nexus-p2p`, `nexus-platform`). `nexus-ai` y `nexus-vscode` se agregan cuando se conecten.
- 2026-12-27 — Integración con `nexus-platform`: `nexus-app` usa `nombre_equipo()` al crear el nodo y `nexus-resources` usa `directorio_datos()` para la ruta de la base de datos (`nexus.db`). Ningún paquete central tiene código de Windows.
- 2026-12-27 — `nexus-app` depende de `tokio` y abre el servidor real de `nexus-p2p` en `0.0.0.0:47800` al pulsar "Iniciar nodo"; lo cierra al pulsar "Detener nodo" o retirar la autorización.
- 2026-12-27 — Dependencia compartida nueva: `rusqlite` 0.44 con SQLite incluido (`bundled`) para `nexus-resources`. Se compila con MSVC sin instalar SQLite.
- 2026-12-27 — Dependencia compartida nueva: `sysinfo` 0.40 (features `system` y `disk`) para detectar CPU, RAM física y almacenamiento real en `nexus-platform`. La GPU se detecta en Windows con `Win32_VideoController` vía PowerShell (sin dependencia nativa extra).
- 2026-12-27 — `nexus-resources` es dueño de los límites (`LimitesRecursos`), la política conservadora y el administrador (`AdministradorRecursos`); `nexus-app` orquesta consentimiento, supervisión y publicación en el nodo P2P.
- 2026-12-27 — Comandos del workspace: `cargo check --workspace`, `cargo test --workspace`, `cargo fmt --check`, `cargo clippy --workspace`.
- 2026-12-27 — Dependencias compartidas nuevas: `tokio` 1.55, `prost` 0.14.6, `prost-build` 0.14.6 y `protoc-bin-vendored` 3.3.0 (incluye `protoc`, no hace falta instalarlo).
- 2026-12-27 — `nexus-platform` concentra el código específico de cada sistema operativo. Los módulos centrales no usan `cfg(windows)` ni dependencias de Windows.
- 2026-12-27 — Pruebas de interfaz en `nexus-app` con `i-slint-backend-testing = "=1.19.1"` (solo `dev-dependency`) y `with_debug_info(true)` en `nexus-ui/build.rs`. Si se actualiza Slint, actualizar también la versión exacta de esa dependencia.

## Pendientes
- [ ] Conectar `nexus-p2p`, `nexus-ai` y `nexus-vscode` a `nexus-app`.
- [ ] Implementar y verificar `Linux` y `Android` en `nexus-platform`.
- [ ] Verificar rust-libp2p y Quinn en Windows cuando se agreguen.
