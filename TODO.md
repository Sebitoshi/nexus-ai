# TODO — Tareas del proyecto

Lista general de tareas. Las tareas de una carpeta específica van en el `AGENTS.md` de esa carpeta.

Estados: `[ ]` pendiente · `[x]` hecha · `[~]` en curso

## Definición del proyecto
- [x] 2026-12-27 — Definir nombre y descripción del proyecto (NEXUS AI)
- [x] 2026-12-27 — Confirmar tecnologías: Rust, Slint, Windows
- [x] 2026-12-27 — Escribir los requisitos en `README.md`
- [x] 2026-12-27 — Definir tecnologías: Rust stable, Slint, Tokio, rust-libp2p, Quinn, Rayon, SQLite, llama.cpp, Protocol Buffers, Cargo Workspaces, MSVC
- [x] 2026-12-27 — Definir la regla Windows primero y el diseño preparado para Linux y Android

## Entorno de Windows
- [ ] Instalar Rust stable con toolchain MSVC en el equipo (no está instalado)
- [ ] Verificar los targets de Rust instalados (`rustup target list --installed`)
- [ ] Verificar Visual Studio Build Tools (C++ MSVC)
- [ ] Fijar versiones de Rust, Slint y las demás dependencias después de la primera compilación

## Base del repositorio
- [x] Crear `AGENTS.md` en la raíz con reglas y orden
- [x] Crear `README.md`
- [x] Crear `TODO.md`
- [x] Crear `.gitignore`
- [x] Iniciar el repositorio con Git (rama `main`)
- [x] Conectar el remoto `Sebitoshi/nexus-ai` y subir la rama `main`
- [ ] Crear `.env.example` (solo si se necesitan variables de entorno)
- [ ] Reorganizar el proyecto en Cargo Workspaces

## Compatibilidad (verificar en Windows)
- [ ] Compilación de Slint con MSVC
- [ ] Compilación de llama.cpp con MSVC
- [ ] Dependencias nativas de rust-libp2p y Quinn
- [ ] Uso de APIs de Windows solo a través de abstracciones
- [ ] Documentar que solo se verificó Windows; Linux y Android quedan pendientes

## Diseño de la arquitectura
- [ ] Definir el módulo de plataforma con abstracciones para Windows, Linux y Android
- [ ] Definir el nodo P2P: descubrimiento de equipos en la LAN con rust-libp2p y conexión con Quinn
- [x] 2026-12-27 — Definir el modelo de autorización explícita del propietario (`src/resources/`)
- [ ] Definir qué recursos se comparten (CPU, GPU, memoria, disco, modelos)
- [ ] Definir cómo se reparten las tareas de IA entre nodos (Rayon para cómputo local)
- [ ] Definir el formato de mensajes con Protocol Buffers
- [ ] Definir los datos que se guardan en SQLite

## Desarrollo
- [x] 2026-12-27 — Crear la estructura de carpetas (interfaz, nodo P2P, motor de IA, integración VS Code)
- [x] 2026-12-27 — Crear la aplicación base en Rust con Slint
- [x] 2026-12-27 — Crear un `AGENTS.md` por cada carpeta nueva
- [ ] Compilar y ejecutar la aplicación por primera vez (`cargo run`) en Windows
- [ ] Agregar el runtime de Tokio a la aplicación

## Pruebas y entrega
- [ ] Agregar la primera prueba de `resources::puede_compartir`
- [ ] Pasar `cargo check`, `cargo test`, `cargo fmt --check` y `cargo clippy` en Windows
- [ ] Preparar instalador de Windows
- [ ] Probar la instalación y el uso sin Internet
- [ ] (Se agregarán más tareas cuando avance el diseño.)

## Hechas recientemente
- [x] 2026-12-27 — Estructura inicial de documentación (`AGENTS.md`, `README.md`, `TODO.md`)
- [x] 2026-12-27 — Especificación v1.0 registrada
- [x] 2026-12-27 — Base del proyecto en Rust con Slint y guías por carpeta
- [x] 2026-12-27 — Decisiones de arquitectura Windows primero actualizadas
