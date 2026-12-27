# AGENTS.md — carpeta src/

## Propósito
Código fuente en Rust de NEXUS AI. Cada subcarpeta es un módulo con una responsabilidad.
La interfaz Slint vive en `src/ui/`. El punto de entrada es `src/main.rs`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `main.rs` | Hecho | Punto de entrada. Crea la ventana Slint, conecta los eventos `iniciar` y `detener` con la capa de aplicación y ejecuta la ventana. Compila y pasa las pruebas en Windows. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Un módulo por responsabilidad: `app`, `ui`, `p2p`, `ai`, `resources`, `vscode`.
- 2026-12-27 — El módulo `resources` contiene la regla de autorización explícita; `app` la usa antes de iniciar el nodo.
- 2026-12-27 — Windows primero. El diseño se prepara para Linux y Android, pero no se desarrollan todavía.
- 2026-12-27 — Los módulos centrales (`app`, `p2p`, `ai`, `resources`) no llevan dependencias de Windows. Lo específico del sistema va detrás de abstracciones.
- 2026-12-27 — Pendiente reorganizar en Cargo Workspaces.
- 2026-12-27 — Toolchain verificada: Rust 1.101.0 `stable-x86_64-pc-windows-msvc` con MSVC 14.52. Slint 1.19.1 fijado en `Cargo.lock`. `cargo check`, `build`, `test`, `fmt --check` y `clippy` pasan.

## Pendientes
- [ ] Definir el formato de mensajes entre nodos e implementarlo en `p2p/`.
- [ ] Conectar el nodo real y el motor de IA en `app/`.
- [ ] Crear el módulo de plataforma con abstracciones por sistema operativo.
- [ ] Reorganizar en Cargo Workspaces.
