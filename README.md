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
La aplicación de escritorio ya detecta el hardware real del equipo, administra los recursos con límites conservadores, guarda el consentimiento en SQLite y comparte un resumen de capacidades con otros nodos de la LAN. Añade modos de participación (Consumidor, Colaborador, Híbrido) persistidos en SQLite y un flujo básico de tareas distribuidas (PROMPT 4) por TCP. Todavía no ejecuta modelos reales; el transporte es TCP y UDP (sin rust-libp2p ni Quinn). Ver `TODO.md` para las tareas y `AGENTS.md` para las reglas.

## Recursos del equipo y detección de hardware
En la ventana principal, el botón **Recursos del equipo** abre una pantalla con:
- **CPU**: nombre, núcleos lógicos y físicos. Fuente: `sysinfo` (Windows).
- **RAM**: memoria física total, disponible y en uso (no incluye memoria virtual). Fuente: `sysinfo`.
- **GPU**: fabricante, modelo y memoria. Fuente: `Win32_VideoController` de Windows. Limitación: `AdapterRAM` es de 32 bits (puede faltar o toparse en 4 GiB) y si PowerShell falla se muestra `No disponible`.
- **Almacenamiento**: unidades, espacio total y libre. Fuente: `sysinfo`.
- **Modelos locales**: archivos `.gguf`, `.ggml` o `.safetensors` en carpetas configurables. Se leen de `<directorio_datos>/modelos` (en Windows `%APPDATA%\nexus-ai\modelos`) o de la variable de entorno `NEXUS_RUTAS_MODELOS` (rutas separadas por `;`). Nunca se envían rutas a otros nodos, solo el nombre del archivo, el formato y el tamaño.
- **Supervisión**: un hilo detecta el hardware cada 5 s sin bloquear la interfaz; el estado es `Activa`, `Detenida` o `Con errores`. Si un dato no se puede detectar se muestra `No disponible`, `No soportado` o `Desconocido`; no se inventan valores.
- **Recursos**: se distinguen los disponibles para compartir, los autorizados (vacío sin consentimiento) y los comprometidos (vacío: todavía no se ejecutan tareas).

## Configurar los límites de recursos
En la pantalla **Recursos del equipo**, la sección **Límites de uso** tiene un control por recurso:

| Control | Campo en SQLite | Por defecto |
|---|---|---|
| CPU (%) | `cpu_porcentaje` | 25 |
| GPU (%) | `gpu_porcentaje` | 0 |
| RAM (MiB) | `memoria_mb` | 1024 |
| Almacenamiento (MiB) | `almacenamiento_mb` | 0 |
| Modelos máximos | `max_modelos` | 0 |

Pulsa **Guardar límites** para validarlos, guardarlos en SQLite y aplicarlos al alcance de la autorización activa y al nodo en marcha. La autorización general no da permiso ilimitado: siempre se aplica una política conservadora:
- CPU: nunca más del 50 % de los núcleos lógicos.
- GPU: nunca más del 50 %.
- RAM: se reserva al menos 1 GiB o el 25 % del total (lo mayor) y se ofrece como máximo la mitad de la disponible.
- Almacenamiento: por unidad se reserva al menos 1 GiB o el 10 % (lo mayor) y se ofrece como máximo la mitad de lo libre.
- Modelos: solo se ofrecen los primeros `max_modelos` detectados.

La casilla **Autorizo compartir los recursos de este equipo** guarda el consentimiento en `%APPDATA%\nexus-ai\nexus.db`; al abrir la aplicación se recupera, al quitarla se revoca de inmediato (se detiene el nodo y se borran los recursos autorizados) y se conserva el historial de autorizaciones. Si la base de datos no se puede abrir, la aplicación avisa y usa una base en memoria.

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
| `crates/nexus-resources/` | Librería `nexus_resources`: autorización en SQLite, límites configurables y administrador de recursos |
| `crates/nexus-platform/` | Librería `nexus_platform`: abstracciones por sistema operativo y detección real de hardware (Windows) |
| `crates/nexus-p2p/` | Librería `nexus_p2p`: nodo P2P por TCP con Protocol Buffers (`proto/nexus.proto`) y descubrimiento UDP |
| `crates/nexus-ai/` | Librería `nexus_ai_engine`: motor de IA con modelos locales |
| `crates/nexus-vscode/` | Librería `nexus_vscode`: integración con VS Code |

Cada carpeta del proyecto tiene su propio `AGENTS.md` con el detalle de sus avances.

## Contribuir
Lee `AGENTS.md` antes de cambiar algo. Respeta el principio fundamental de autorización explícita. Después de cada cambio, actualiza el `AGENTS.md` de la carpeta donde trabajaste y sube el commit.
