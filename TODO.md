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
- [x] 2026-12-27 — Instalar Rust stable con toolchain MSVC (`rustc 1.101.0`, `stable-x86_64-pc-windows-msvc`)
- [x] 2026-12-27 — Verificar los targets de Rust instalados: `x86_64-pc-windows-msvc`
- [x] 2026-12-27 — Verificar Visual Studio Community 2026 y MSVC 14.52
- [x] 2026-12-27 — Slint 1.19.1 fijado en `Cargo.lock`; las demás dependencias se fijarán al añadirlas

## Base del repositorio
- [x] Crear `AGENTS.md` en la raíz con reglas y orden
- [x] Crear `README.md`
- [x] Crear `TODO.md`
- [x] Crear `.gitignore`
- [x] Iniciar el repositorio con Git (rama `main`)
- [x] Conectar el remoto `Sebitoshi/nexus-ai` y subir la rama `main`
- [ ] Crear `.env.example` (solo si se necesitan variables de entorno)
- [x] 2026-12-27 — Reorganizar el proyecto en Cargo Workspaces (6 paquetes en `crates/`, cada uno con su `AGENTS.md`)

## Compatibilidad (verificar en Windows)
- [x] 2026-12-27 — Compilación de Slint 1.19.1 con MSVC
- [ ] Compilación de llama.cpp con MSVC
- [ ] Dependencias nativas de rust-libp2p y Quinn
- [ ] Uso de APIs de Windows solo a través de abstracciones
- [ ] Documentar que solo se verificó Windows; Linux y Android quedan pendientes

## Diseño de la arquitectura
- [~] 2026-12-27 — Módulo de plataforma en `crates/nexus-platform` con el trait `Plataforma` y la implementación de Windows; faltan `linux.rs` y `android.rs` y verificarlos
- [~] 2026-12-27 — Nodo P2P por TCP con saludo y consulta de recursos, y descubrimiento por difusión UDP en `crates/nexus-p2p/`; faltan rust-libp2p y Quinn
- [x] 2026-12-27 — Definir el modelo de autorización explícita del propietario (`crates/nexus-resources/`)
- [x] 2026-12-27 — Definir los tipos de recurso que se pueden autorizar: CPU, GPU, memoria, disco y modelo (`TipoRecurso`)
- [x] 2026-12-27 — Detección real en Windows de CPU (nombre y núcleos), RAM física (total, disponible, usada), almacenamiento (unidades) y GPU (fabricante, modelo, memoria) con estados `No soportado`, `No disponible` o `Desconocido`
- [x] 2026-12-27 — Detectar modelos locales por carpetas y formatos configurables (`NEXUS_RUTAS_MODELOS`, `gguf`/`ggml`/`safetensors`)
- [x] 2026-12-27 — Administrador de recursos con límites configurables, política conservadora y detección de cambios importantes
- [x] 2026-12-27 — Conectar el consentimiento de SQLite con la interfaz: recuperar al iniciar, modificar límites, revocar al momento e historial
- [x] 2026-12-27 — Ampliar Protobuf con capacidades resumidas (`CapacidadesNodo`), recursos disponibles y autorizados; validar y limitar mensajes recibidos
- [x] 2026-12-27 — Pantalla "Recursos del equipo" en Slint con CPU, RAM, GPU, almacenamiento, modelos, recursos y supervisión
- [ ] Elegir las carpetas de modelos desde la interfaz (hoy por `NEXUS_RUTAS_MODELOS` o la carpeta de datos)
- [ ] Definir cómo se reparten las tareas de IA entre nodos (Rayon para cómputo local)
- [x] 2026-12-27 — Definir el formato de mensajes con Protocol Buffers (`crates/nexus-p2p/proto/nexus.proto`)
- [x] 2026-12-27 — Definir los datos de SQLite: tabla `autorizaciones` (fecha de otorgamiento y de retirada) y `recursos_permitidos` (tipo y nombre)

## Desarrollo
- [x] 2026-12-27 — Crear la estructura de carpetas (interfaz, nodo P2P, motor de IA, integración VS Code)
- [x] 2026-12-27 — Crear la aplicación base en Rust con Slint
- [x] 2026-12-27 — Crear un `AGENTS.md` por cada carpeta nueva
- [x] 2026-12-27 — Compilar por primera vez en Windows (`cargo build` genera `target/debug/nexus-ai.exe`)
- [x] 2026-12-27 — Ejecutar la ventana por primera vez (`cargo run`) y revisarla: casilla, botones y texto de estado funcionan; se corrigió que el nodo no se detenía al quitar la autorización
- [x] 2026-12-27 — Agregar Tokio 1.55 y Protocol Buffers (`prost` 0.14.6) al workspace y usarlos en `nexus-p2p`
- [x] 2026-12-27 — Agregar Tokio a la aplicación (`nexus-app`)
- [x] 2026-12-27 — Conectar `nexus-app` con el nodo P2P real: "Iniciar nodo" abre el servidor en `0.0.0.0:47800`, "Detener nodo" y la retirada de autorización lo apagan y el estado muestra la dirección real
- [x] 2026-12-27 — Usar `nexus-platform` en `nexus-app` (`nombre_equipo()`) y en `nexus-resources` (`directorio_datos()` para `nexus.db`)
- [x] 2026-12-27 — Descubrimiento de nodos en la LAN con difusión UDP (`nexus-p2p`) y pantalla "Equipos en la LAN" con nombre, dirección y estado (`Equipo`, `Activo`/`Inactivo`)

## Pruebas y entrega
- [x] 2026-12-27 — Agregar la primera prueba de `resources::puede_compartir` (2 pruebas)
- [x] 2026-12-27 — Pasar `cargo check`, `cargo build`, `cargo test`, `cargo fmt --check` y `cargo clippy` en Windows
- [x] 2026-12-27 — Agregar pruebas automáticas de la lógica de la interfaz (4 headless en `nexus-app` y 4 de `app`)
- [ ] Preparar instalador de Windows
- [ ] Probar la instalación y el uso sin Internet
- [ ] (Se agregarán más tareas cuando avance el diseño.)

## Hechas recientemente
- [x] 2026-12-27 — Estructura inicial de documentación (`AGENTS.md`, `README.md`, `TODO.md`)
- [x] 2026-12-27 — Especificación v1.0 registrada
- [x] 2026-12-27 — Base del proyecto en Rust con Slint y guías por carpeta
- [x] 2026-12-27 — Decisiones de arquitectura Windows primero actualizadas
- [x] 2026-12-27 — Primera versión del nodo P2P con Tokio y Protocol Buffers, con 3 pruebas
- [x] 2026-12-27 — Módulo de plataforma `nexus-platform` con abstracciones por sistema operativo, con 4 pruebas
- [x] 2026-12-27 — Pruebas automáticas de la interfaz (iniciar, detener y retirada de autorización) con el backend de pruebas de Slint
- [x] 2026-12-27 — Integrar `nexus-platform` en `nexus-app` y `nexus-resources`
- [x] 2026-12-27 — Integrar `nexus-app` con el nodo P2P real, con Tokio y estado real en la interfaz
- [x] 2026-12-27 — Guardar en SQLite la autorización del propietario y su alcance, con fecha y retirada (`nexus-resources/src/almacen.rs`)
- [x] 2026-12-27 — El nodo iniciado desde la interfaz arranca con autorización aplicada y responde `autorizado = true` a otros nodos
- [x] 2026-12-27 — Descubrimiento UDP (puerto 47801) y pantalla de equipos en la interfaz; verificado en la ventana real con un anuncio de prueba
- [x] 2026-12-27 — Detección real de hardware y administrador de recursos con límites, consentimiento en SQLite conectado a la interfaz y capacidades en P2P; verificado en la ventana real
- [x] 2026-12-27 — Modos de participación Consumidor, Colaborador e Híbrido persistidos en SQLite (`nexus-resources`)
- [x] 2026-12-27 — Tareas distribuidas (PROMPT 4): mensajes `SolicitudTarea`/`RespuestaTarea`, ejecución echo en nodos colaboradores y validación; pruebas en `nexus-p2p`
- [ ] Refrescar la pantalla de equipos con un temporizador para marcar equipos `Inactivo` sin esperar otro anuncio
- [ ] Probar el descubrimiento entre dos PC reales en la misma LAN
- [ ] Conectar el almacén SQLite con la casilla de la interfaz para que el permiso dure entre sesiones
