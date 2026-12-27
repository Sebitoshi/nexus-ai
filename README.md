# NEXUS AI

Red P2P descentralizada en una red local (LAN) sin Internet. Comparte recursos entre equipos y ejecuta IA distribuida con modelos locales. Se integra con VS Code.

**Principio fundamental:** ningún dispositivo aporta recursos sin autorización explícita de su propietario.

## Especificación (v1.0)
| Campo | Valor |
|---|---|
| Lenguaje principal | Rust stable |
| Interfaz | Slint (aplicación nativa de Windows) |
| Plataforma inicial | Windows 10/11 de 64 bits |
| Arquitectura | P2P descentralizada, Cargo Workspaces |
| Inteligencia | Modelos locales con llama.cpp |
| Red | LAN sin Internet |
| Objetivo | Compartir recursos y ejecutar IA distribuida |
| Integración | VS Code |

## Tecnologías
| Área | Tecnología |
|---|---|
| Lenguaje | Rust stable |
| Toolchain | MSVC (`stable-x86_64-pc-windows-msvc`) |
| Interfaz | Slint |
| Red y tiempo asíncrono | Tokio |
| Red P2P | rust-libp2p |
| Transporte | Quinn (QUIC) |
| Cómputo paralelo local | Rayon |
| Persistencia | SQLite |
| Inferencia | llama.cpp |
| Mensajes | Protocol Buffers |
| Organización del código | Cargo Workspaces |

## Windows primero
- La primera versión se compila, ejecuta y prueba solo en Windows 10/11 de 64 bits.
- No se usan herramientas ni APIs exclusivas de Linux.
- El diseño se prepara para Windows, Linux y Android, con las diferencias de sistema operativo detrás de abstracciones. Linux y Android no se desarrollan todavía.
- No se afirma que algo es multiplataforma sin verificarlo.

## Estado
Inicio — base mínima en Rust/Slint. Ver `TODO.md` para las tareas y `AGENTS.md` para las reglas.

## Requisitos (Windows)
- Windows 10/11 de 64 bits
- Rust 1.101.0 stable con toolchain MSVC (`stable-x86_64-pc-windows-msvc`), instalado con `winget install Rustlang.Rustup` o desde https://rustup.rs
- Visual Studio Community 2026 con MSVC 14.52 (componentes de C++)
- VS Code (para la integración)

Slint 1.19.1 queda fijado en `Cargo.lock`. Primera compilación verificada en Windows el 2026-12-27: pasan `cargo check`, `cargo build`, `cargo test` (2 pruebas), `cargo fmt --check` y `cargo clippy`. Solo se verificó Windows. La ventana se ejecutó y se revisó de forma manual: la casilla de autorización activa "Iniciar nodo", el estado cambia al iniciar y al detener, y al quitar la autorización el nodo se detiene.

## Compilar y probar
```bash
cargo check --workspace
cargo test --workspace
cargo fmt --check
cargo clippy --workspace
```

## Uso
```bash
cargo run -p nexus-app
```

La versión final debe poder instalarse y ejecutarse sin Internet después de preparar instaladores, dependencias y modelos.

## Estructura del proyecto
| Carpeta / archivo | Para qué es |
|---|---|
| `AGENTS.md` | Reglas generales, arquitectura y guía de orden |
| `README.md` | Este archivo |
| `TODO.md` | Lista de tareas pendientes |
| `Cargo.toml` | Manifiesto del workspace (Cargo Workspaces) |
| `Cargo.lock` | Versiones exactas de las dependencias |
| `crates/nexus-app/` | Binario `nexus-ai`: punto de entrada y capa de aplicación |
| `crates/nexus-ui/` | Librería `nexus_ui`: interfaz Slint (`ui/main.slint`) |
| `crates/nexus-resources/` | Librería `nexus_resources`: recursos compartidos y autorización |
| `crates/nexus-platform/` | Librería `nexus_platform`: abstracciones por sistema operativo (implementación de Windows) |
| `crates/nexus-p2p/` | Librería `nexus_p2p`: nodo P2P por TCP con Protocol Buffers (`proto/nexus.proto`) |
| `crates/nexus-ai/` | Librería `nexus_ai_engine`: motor de IA con modelos locales |
| `crates/nexus-vscode/` | Librería `nexus_vscode`: integración con VS Code |

Cada carpeta del proyecto tiene su propio `AGENTS.md` con el detalle de sus avances.

## Contribuir
Lee `AGENTS.md` antes de cambiar algo. Respeta el principio fundamental de autorización explícita. Después de cada cambio, actualiza el `AGENTS.md` de la carpeta donde trabajaste y sube el commit.
