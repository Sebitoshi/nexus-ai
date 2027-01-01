# AGENTS.md — Guía general del proyecto

Este archivo es la fuente de verdad para cualquier agente o persona que trabaje en este proyecto.
Léelo antes de tocar cualquier archivo. Cada carpeta tiene su propio `AGENTS.md` con el detalle de sus avances.

## 1. Datos generales

| Campo | Valor |
|---|---|
| Nombre del proyecto | NEXUS AI |
| Descripción | Red P2P descentralizada en una red local (LAN) sin Internet. Comparte recursos entre equipos y ejecuta IA distribuida con modelos locales. Se integra con VS Code. |
| Versión de la especificación | 1.0 |
| Estado | Workspace de Cargo con 6 paquetes; compila y pasa pruebas en Windows (`cargo check`, `test`, `fmt --check`, `clippy` con `--workspace` pasan) |
| Fecha de inicio | 2026-12-27 |
| Plataforma inicial | Windows 10/11 de 64 bits (terminal en Git Bash) |
| Toolchain | Rust 1.101.0 stable, MSVC (`stable-x86_64-pc-windows-msvc`), Visual Studio Community 2026 (MSVC 14.52) |
| Versiones de dependencias | Slint 1.19.1 (fijada en `Cargo.lock`) |
| Repositorio remoto | `https://github.com/Sebitoshi/nexus-ai.git` |
| Ruta local | `C:\Users\Areiza\.config\freebuff-desktop\local-projects\802d0bfd-465e-460e-b620-f01fc03a3625` |
| Idioma de trabajo | Español |
| Lenguaje principal | Rust stable |
| Interfaz | Slint (aplicación nativa de Windows) |
| Plataformas | Windows 10/11 x64 primero. Diseño preparado para Linux y Android más adelante. |
| Arquitectura | P2P descentralizada con Cargo Workspaces |
| Inteligencia | Modelos locales con llama.cpp |
| Red | LAN sin Internet (rust-libp2p y Quinn) |
| Persistencia | SQLite |
| Mensajes | Protocol Buffers |
| Integración | VS Code |

### Principio fundamental
> Ningún dispositivo aporta recursos sin autorización explícita de su propietario.

## 2. Reglas del proyecto

### Código y archivos
- Edita archivos existentes antes de crear nuevos.
- Usa las convenciones y librerías que ya existan en el proyecto. No agregues librerías nuevas sin avisar.
- No hagas más de lo que se pidió. Si algo extra sirve, ofrécelo como paso siguiente, no lo agregues.
- No borres ni sobrescribas trabajo previo sin confirmarlo.

### Seguridad y entorno
- La autorización del propietario es obligatoria: un dispositivo no aporta recursos (CPU, GPU, memoria, disco, modelos) sin permiso explícito de su dueño. Cualquier función nueva debe respetar este principio.
- No ejecutes acciones difíciles de deshacer (`git reset`, borrar ramas, despliegues) sin que el usuario lo pida.
- No escribas credenciales en el código ni en los commits. Usa un archivo `.env` y documenta las variables en `.env.example`.
- Trabaja dentro de la carpeta del proyecto. No leas archivos fuera de ella sin indicación.
- Archivos temporales van en la carpeta temporal del sistema, no en el proyecto.

### Desarrollo (Windows primero)
- La primera versión se compila, ejecuta y prueba solo en Windows 10/11 de 64 bits.
- No supongas herramientas ni APIs exclusivas de Linux.
- No escribas código específico de Windows en los módulos centrales (`app`, `p2p`, `ai`, `resources`). Ese código va detrás de abstracciones en un módulo de plataforma.
- No desarrolles Linux ni Android todavía. Primero una versión funcional y estable en Windows.
- No afirmes que algo es multiplataforma sin haberlo verificado.
- Cada fase de código incluye pruebas reales en Windows.
- Antes de cerrar un cambio de código, ejecuta `cargo check`, `cargo test`, `cargo fmt --check` y `cargo clippy`.
- Usa la toolchain MSVC y Rust stable.
- La versión final debe poder instalarse y ejecutarse sin Internet después de preparar instaladores, dependencias y modelos.

### Git
- Rama principal: `main`. Remoto: `origin` = `https://github.com/Sebitoshi/nexus-ai.git`.
- Después de cada cambio, haz un commit con un mensaje claro que diga qué cambió y por qué, y luego `git push` a `origin main`.
- Un commit por bloque de cambios relacionados (un commit por pedido), no uno por archivo.
- Hacen falta nombre y correo de Git configurados para poder hacer commit.
- Si el `push` falla, avisa al usuario y no ocultes el error.
- No subas secretos ni la carpeta `.freebuff/` (ya está en `.gitignore`).
- Antes de hacer commit, revisa `git status` para no incluir archivos no deseados.

### Comunicación
- Responde en español, corto y directo.
- Di lo que hiciste, lo que comprobaste y lo que no pudiste comprobar.
- Si falta un dato que no puedes encontrar, pregunta. Si puedes elegir algo razonable, elígelo, dilo y sigue.

## 3. Arquitectura y desarrollo (Windows primero)

### Plataforma inicial
- Windows 10/11 de 64 bits.
- Toda la primera versión se compila, ejecuta y prueba en Windows.
- No supongas herramientas ni APIs exclusivas de Linux.
- Terminal de desarrollo: Git Bash, con los mismos comandos de Rust que en otros sistemas.

### Tecnologías
| Área | Tecnología |
|---|---|
| Lenguaje | Rust stable |
| Toolchain | MSVC (`stable-x86_64-pc-windows-msvc`) |
| Interfaz | Slint (aplicación nativa de Windows) |
| Red y tiempo asíncrono | Tokio |
| Red P2P | rust-libp2p |
| Transporte | Quinn (QUIC) |
| Cómputo paralelo local | Rayon |
| Persistencia | SQLite |
| Inferencia | llama.cpp |
| Mensajes | Protocol Buffers |
| Organización del código | Cargo Workspaces |

### Interfaz
- Toda la aplicación se desarrolla en Rust + Slint.
- La primera versión es una aplicación nativa de Windows.
- Los cambios visuales deben seguir las reglas de diseño y tokens de tema oscuro (`global Tema`) definidos en `crates/nexus-ui/AGENTS.md` (sin colores sueltos, componentes reutilizables, `ScrollView`, accesibilidad y etiquetas compatibles con pruebas).

### Arquitectura multiplataforma
- Diseñar desde el principio para Windows, Linux y Android.
- El código específico de cada sistema operativo va detrás de abstracciones en `crates/nexus-platform` (trait `Plataforma`). Los módulos centrales no usan `cfg(windows)` ni dependencias de Windows.
- No introducir dependencias de Windows en los módulos centrales.
- No desarrollar Linux ni Android todavía. Primero una versión funcional y estable de Windows.

### Compatibilidad
Verificar antes de afirmar que algo es multiplataforma:
- Targets de Rust instalados (`rustup target list --installed`).
- APIs de Windows usadas.
- Dependencias nativas, incluida la compilación de llama.cpp con MSVC.
- Compilación de Slint.
- Compatibilidad de rust-libp2p y Quinn.

### Pruebas
- Cada fase incluye pruebas reales en Windows.
- Comandos obligatorios antes de cerrar un cambio de código:
  - `cargo check`
  - `cargo test`
  - `cargo fmt --check`
  - `cargo clippy`
- Priorizar builds reproducibles y documentación específica de Windows.
- La versión final debe instalarse y ejecutarse sin Internet después de preparar instaladores, dependencias y modelos.

## 4. Orden del proyecto y memoria de avances

### Regla principal
> Después de cada cambio, actualiza el `AGENTS.md` de la carpeta donde trabajaste y, si cambia el plan general, este archivo.

### Formato de cada `AGENTS.md` de carpeta
Cada carpeta del proyecto lleva su propio `AGENTS.md` con esta estructura:

```markdown
# AGENTS.md — carpeta <ruta>

## Propósito
Para qué existe esta carpeta y qué responsabilidad tiene.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `ejemplo.ext` | Hecho / En curso / Pendiente | Descripción corta | 2026-12-27 |

## Decisiones
- Fecha — Decisión tomada y por qué.

## Pendientes
- [ ] Tarea pendiente de esta carpeta.
```

### Reglas de mantenimiento
- Un `AGENTS.md` por carpeta, no uno por archivo. Los archivos se listan en la tabla de esa carpeta.
- Si nace una carpeta nueva, crea su `AGENTS.md` en el mismo paso.
- Si renombras o borras un archivo, actualiza la tabla de esa carpeta.
- Si terminas una tarea, quita el `[ ]` o márcala como `[x]` y anota la fecha.
- No uses este archivo para notas largas; las decisiones van en la sección "Decisiones" de la carpeta que corresponde.
- La carpeta interna `.freebuff/` es del programa y no se documenta.

## 5. Mapa de carpetas

| Carpeta | Para qué es | Su guía |
|---|---|---|
| raíz | Documentación y manifiesto del workspace | `AGENTS.md` (este archivo) |
| `crates/` | Paquetes del workspace de Cargo | `crates/AGENTS.md` |
| `crates/nexus-app/` | Binario `nexus-ai`: punto de entrada y capa de aplicación | `crates/nexus-app/AGENTS.md` |
| `crates/nexus-ui/` | Librería `nexus_ui`: ventana Slint (`ui/main.slint`) | `crates/nexus-ui/AGENTS.md` |
| `crates/nexus-resources/` | Librería `nexus_resources`: autorización del propietario y pruebas | `crates/nexus-resources/AGENTS.md` |
| `crates/nexus-platform/` | Librería `nexus_platform`: abstracciones por sistema operativo | `crates/nexus-platform/AGENTS.md` |
| `crates/nexus-p2p/` | Librería `nexus_p2p`: nodo P2P por TCP y mensajes Protocol Buffers | `crates/nexus-p2p/AGENTS.md` |
| `crates/nexus-ai/` | Librería `nexus_ai_engine`: motor de IA con modelos locales | `crates/nexus-ai/AGENTS.md` |
| `crates/nexus-vscode/` | Librería `nexus_vscode`: integración con VS Code | `crates/nexus-vscode/AGENTS.md` |
| `docs/` | Capturas reales de la aplicación para `README.md` | `docs/AGENTS.md` |
| `.freebuff/` | Configuración del programa. No tocar. | — |

El proyecto está organizado en Cargo Workspaces (`crates/`). Los comandos se ejecutan con `--workspace`.

### Archivos de la raíz
| Archivo | Para qué es |
|---|---|
| `AGENTS.md` | Este archivo: datos generales, reglas y orden |
| `README.md` | Presentación, especificación y uso |
| `TODO.md` | Lista general de tareas |
| `Cargo.toml` | Manifiesto del workspace: miembros, versión y dependencias compartidas |
| `Cargo.lock` | Versiones exactas de las dependencias del workspace (se sube al repositorio) |
| `.gitignore` | Excluye `target/`, `.env` y `.freebuff/` |

## 6. Bitácora general

- **2026-12-27** — Se crea `AGENTS.md` de la raíz con datos generales, reglas y el sistema de guías por carpeta. El proyecto todavía no tiene código.
- **2026-12-27** — Se crean `README.md` (presentación y uso) y `TODO.md` (tareas generales) con estructura básica.
- **2026-12-27** — Se registra la especificación v1.0 de NEXUS AI: Rust, Slint, Windows, P2P descentralizada, modelos locales, LAN sin Internet, integración con VS Code.
- **2026-12-27** — Se crea la base del proyecto: `Cargo.toml`, `build.rs`, `.gitignore`, módulos en `src/` (`app`, `ui`, `p2p`, `ai`, `resources`, `vscode`), ventana `src/ui/main.slint` y un `AGENTS.md` por carpeta. Rust no está instalado en el equipo, así que no se pudo compilar.
- **2026-12-27** — Se inicia el repositorio Git en la rama `main` y se hace el primer commit con la documentación y la base del proyecto.
- **2026-12-27** — Se agrega la regla de Git en `AGENTS.md`: un commit por cada bloque de cambios y `git push` solo si el usuario lo pide.
- **2026-12-27** — Se conecta el remoto `origin` (GitHub) y se sube la rama `main`. Desde ahora cada cambio se confirma y se sube.
- **2026-12-27** — Se actualizan las decisiones de arquitectura y desarrollo a Windows primero: Rust stable con MSVC, Slint, Tokio, rust-libp2p, Quinn, Rayon, SQLite, llama.cpp, Protocol Buffers y Cargo Workspaces. Diseño preparado para Linux y Android, sin desarrollarlos todavía.
- **2026-12-27** — Se instala Rust 1.101.0 (`stable-x86_64-pc-windows-msvc`) con `winget install Rustlang.Rustup`. Se verifican los targets instalados (`x86_64-pc-windows-msvc`) y MSVC 14.52.
- **2026-12-27** — Primera compilación y pruebas en Windows: `cargo check`, `cargo build`, `cargo test` (2 pruebas de `resources::puede_compartir`), `cargo fmt --check` y `cargo clippy` pasan. Slint 1.19.1 compila con MSVC y se genera `target/debug/nexus-ai.exe`. Solo se probó Windows.
- **2026-12-27** — Se ejecuta la ventana con `cargo run` y se revisa en Windows: casilla de autorización, botones y texto de estado funcionan. Corrección: al quitar la autorización con el nodo iniciado, el nodo no se detenía; se agregó `changed autorizado` en `src/ui/main.slint` para llamar a `detener()`. Revisado de nuevo y confirmado. La revisión de la interfaz fue manual, sin pruebas automáticas de UI.
- **2026-12-27** — Reorganización en Cargo Workspaces: se elimina `src/` y el `build.rs` de la raíz; se crean `crates/nexus-app` (binario `nexus-ai`), `crates/nexus-ui`, `crates/nexus-resources`, `crates/nexus-p2p`, `crates/nexus-ai` (librería `nexus_ai_engine`) y `crates/nexus-vscode`, cada uno con su `AGENTS.md`. El manifiesto raíz es ahora un workspace (`resolver = "3"`). `cargo check`, `cargo test`, `cargo fmt --check` y `cargo clippy` con `--workspace` pasan en Windows; no se volvió a abrir la ventana.
- **2026-12-27** — Se agregan Tokio 1.55, `prost` 0.14.6, `prost-build` 0.14.6 y `protoc-bin-vendored` 3.3.0 al workspace. Se define `crates/nexus-p2p/proto/nexus.proto` (saludo, latido, solicitud y respuesta de recursos) y se implanta la primera versión de `NodoP2p` por TCP con prefijo de longitud: `escuchar` y `conectar`, sin compartir recursos sin autorización. `cargo test` pasa 3 pruebas en `nexus-p2p` (2 de nodo y 1 de ida y vuelta de Protocol Buffers); `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan en Windows. Todavía no se usa rust-libp2p ni Quinn y el nodo no está conectado a la aplicación.
- **2026-12-27** — Se crea el paquete `crates/nexus-platform` con el trait `Plataforma` (`sistema`, `nombre_equipo`, `directorio_datos`), la implementación `Windows` (solo compilada en Windows) y la implementación de reserva `Desconocido`. Linux y Android quedan reservados en el enum `Sistema`, sin implementación todavía. `cargo test` pasa 4 pruebas nuevas en `nexus-platform`; `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos. Solo se verificó Windows.
- **2026-12-27** — Se agregan pruebas automáticas de la interfaz en `crates/nexus-app`: `src/pruebas_interfaz.rs` usa el backend headless de Slint (`i-slint-backend-testing = "=1.19.1"`, solo para pruebas) y `src/app.rs` tiene pruebas de su lógica. `crates/nexus-ui/build.rs` activa `with_debug_info(true)` para la API de pruebas. Se cambia la retirada de autorización de `changed autorizado` a `toggled` de la casilla, porque `changed` no se dispara en modo headless. `cargo test --workspace` pasa 17 pruebas en Windows (8 en `nexus-app`, 3 en `nexus-p2p`, 4 en `nexus-platform` y 2 en `nexus-resources`). La ventana real se revisó otra vez y la retirada de autorización sigue deteniendo el nodo.
- **2026-12-27** — Se integra `nexus-platform` en los paquetes centrales: `nexus-app` usa `nombre_equipo()` en `identidad_nodo()` y `crear_nodo()` (el nodo se crea al pulsar "Iniciar nodo" y se suelta al detener); `nexus-resources` usa `directorio_datos()` en `ruta_base_datos()` (`nexus.db`). Se agrega el getter `NodoP2p::nombre_equipo()`. `cargo test --workspace` pasa 20 pruebas en Windows (10 en `nexus-app`, 3 en `nexus-p2p`, 4 en `nexus-platform`, 3 en `nexus-resources`); `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos. El nodo todavía no abre el servidor y la base de datos todavía no se crea.
- **2026-12-27** — Se conecta `nexus-app` con el nodo P2P real: se agrega Tokio al paquete y `NodoEnEjecucion` (runtime + `ServidorNodo`). "Iniciar nodo" arranca el servidor en `0.0.0.0:47800` y el texto muestra la dirección real; "Detener nodo" y la retirada de autorización apagan el servidor y liberan el puerto. Verificado en la ventana real con `netstat`: el puerto queda en LISTENING al iniciar y libre al detener o retirar la autorización. `cargo test --workspace` pasa 21 pruebas en Windows (11 en `nexus-app`, 3 en `nexus-p2p`, 4 en `nexus-platform`, 3 en `nexus-resources`); `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos.
- **2026-12-27** — Se agrega el almacén SQLite de autorizaciones en `nexus-resources` (`src/almacen.rs`) con `rusqlite` 0.44 (`bundled`, compila SQLite con MSVC). Guarda autorización con fecha, alcance (recursos permitidos con tipo) y fecha de retirada; la base vive en `ruta_base_datos()` (`directorio_datos()` de `nexus-platform`). `cargo test --workspace` pasa 27 pruebas en Windows (9 en `nexus-resources`, 11 en `nexus-app`, 3 en `nexus-p2p`, 4 en `nexus-platform`); `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos. La interfaz todavía no usa el almacén.
- **2026-12-27** — El nodo que arranca desde la interfaz ahora se crea con autorización aplicada (`crear_nodo(true)` llama a `NodoP2p::autorizar`, con lista de recursos vacía). Se agrega una prueba de conexión real entre nodos: el servidor de `iniciar_nodo_en` responde `autorizado = true` a otro `NodoP2p`. `cargo test --workspace` pasa 29 pruebas en Windows (13 en `nexus-app`, 9 en `nexus-resources`, 3 en `nexus-p2p`, 4 en `nexus-platform`); `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos. La interfaz sigue sin leer ni escribir el almacén SQLite.
- **2026-12-27** — Se agrega el descubrimiento de nodos en la LAN por difusión UDP (`nexus-p2p/src/descubrimiento.rs`, puerto 47801, mensaje `Anuncio` en Protocol Buffers) y la pantalla "Equipos en la LAN" en la interfaz (botones "Ver equipos" y "Volver"), que muestra nombre, dirección y estado (`Activo`/`Inactivo`) de los equipos encontrados. Verificado en la ventana real: el nodo escucha TCP en `0.0.0.0:47800` y UDP en `0.0.0.0:47801`; al enviar un anuncio de prueba por UDP aparece `PC-B / 127.0.0.1:47800 / Activo`; al volver y detener el nodo se liberan los dos puertos. `cargo test --workspace` pasa 40 pruebas en Windows (21 en `nexus-app`, 9 en `nexus-resources`, 6 en `nexus-p2p`, 4 en `nexus-platform`); `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos. Límite conocido: la lista se refresca al recibir un anuncio o al abrir la pantalla; no hay temporizador que pase un equipo a `Inactivo` sin otro evento.
- **2026-12-27** — Se agrega la detección real de hardware en `nexus-platform` (`src/hardware.rs`, `src/windows.rs`) con `sysinfo` 0.40 para CPU, RAM física y almacenamiento, y `Win32_VideoController` (PowerShell/CIM) para GPU; modelos locales por carpetas y formatos configurables (`NEXUS_RUTAS_MODELOS`, `gguf`/`ggml`/`safetensors`). En `nexus-resources`: `LimitesRecursos` con política conservadora (CPU y GPU máx. 50 %, reserva de RAM y disco, mitad de lo disponible) y `AdministradorRecursos` con `InstantaneaRecursos`, detección de cambios y `comprometidos` vacío; SQLite guarda límites y su instantánea por autorización. En `nexus-p2p`: `RespuestaRecursos` lleva `recursos_disponibles` y `CapacidadesNodo` (solo con autorización), estado compartido actualizable en caliente y validación estricta de mensajes. En `nexus-app`: la casilla recupera, otorga y revoca el consentimiento en SQLite; hilo supervisor cada 5 s; publicación de capacidades en el nodo en marcha; pantalla "Recursos del equipo" en Slint con límites editables (`SpinBox`). Verificado en la ventana real: CPU AMD Ryzen 5 5600GT (12 lógicos, 6 físicos), RAM 15.4 GiB (5.1 disponibles), GPU AMD Radeon(TM) Graphics (512 MiB), 1 unidad de 301.4 GiB (170.3 libres), modelos no disponibles, supervisión `Activa`, disponibles `CPU (3 nucleos) · RAM (1024 MiB)` y autorizados `Ninguno`. `cargo test --workspace` pasa 87 pruebas en Windows (30 en `nexus-app`, 30 en `nexus-resources`, 14 en `nexus-p2p`, 13 en `nexus-platform`); `cargo check --workspace --all-targets`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos.
- **2026-12-27** — Se añaden los modos de participación Consumidor, Colaborador e Híbrido en `nexus-resources` (tabla `modo_participacion` en SQLite, por defecto Consumidor) y las tareas distribuidas (PROMPT 4) en `nexus-p2p`: mensajes `SolicitudTarea` y `RespuestaTarea`, nodo colaborador/híbrido ejecuta tareas (echo) y devuelve el resultado, nodo consumidor no acepta tareas. `NodoP2p` gana `acepta_tareas`, `con_aceptacion_tareas` y `enviar_tarea`. Validación de solicitudes y respuestas de tarea en `mensajes.rs`. `cargo test --workspace` pasa 107 pruebas en Windows (30 en `nexus-app`, 33 en `nexus-resources`, 20 en `nexus-p2p`, 13 en `nexus-platform`); `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan sin avisos.
- **2026-12-27** — Rediseño moderno de la interfaz Slint (`crates/nexus-ui/ui/main.slint`): tema oscuro slate + cyan/emerald (`global Tema`, `Palette.color-scheme = ColorScheme.dark`), cabecera fija con emblema vectorial y estado en vivo, tarjetas e iconos geométricos propios, píldoras de estado compactas, `ScrollView` en las tres vistas, barra inferior fija para "Guardar límites" y propiedades booleanas de estado (`nodo_activo`, `supervision_activa`, `mensaje_error`, `nombre_equipo`) en `crates/nexus-app/src/main.rs`. Se documentan las reglas de diseño en `crates/nexus-ui/AGENTS.md` y se enlazan desde este archivo.
- **2026-12-27** — Se agrega el apartado "Chat" en `crates/nexus-ui/ui/main.slint` (`ver_chat`, `MensajeChat`, `IconoChat`, historial con burbujas y barra inferior fija con `LineEdit` y "Enviar"), conectado en `crates/nexus-app/src/main.rs` con respuesta honesta de motor local pendiente (`llama.cpp` aún no integrado) y cubierto por una prueba nueva en `crates/nexus-app/src/pruebas_interfaz.rs` (88 pruebas totales en el workspace).
- **2026-12-27** — Se renueva `README.md` con diseño moderno (badges, diagrama Mermaid, tablas limpias y galería de capturas reales) y se capturan en Windows las 4 pantallas (`docs/inicio.png`, `docs/inicio-autorizado.png`, `docs/chat.png`, `docs/recursos.png`, `docs/equipos.png`), creando `docs/AGENTS.md`.
- **2026-12-27** — Se instalan LLVM 23.1.7 (libclang) y CMake 4.5.2 en Windows con winget y se implementa `MotorLlamaCpp` en `crates/nexus-ai` detrás del feature `llama`, que carga un modelo GGUF y genera texto. `cargo build --features llama`, `cargo check`, `cargo test`, `cargo fmt --check` y `cargo clippy` pasan sin avisos.

- 2026-12-27 — Chat local con llama habilitado por defecto. Catálogo Qwen, descarga HTTPS bajo petición, verificación SHA-256 y selección persistente. Pendiente prueba de extremo a extremo con CMake y acceso HTTPS.
- 2026-12-30 — Se crea el paquete `crates/nexus-editor` (binario `nexus-editor`): editor de código en Slint con apertura/guardado de archivos y panel de IA local conectado por el subproceso `nexus-ai --consulta`. No se modificó `nexus-ai` ni la aplicación. `cargo check`, `cargo test` (3 pruebas nuevas), `cargo fmt --check` y `cargo clippy` pasan en el workspace.

- 2026-12-27 — README.md — IA compartida experimental con navegador móvil, modelo único y colaboradores RPC Windows. Falta comprobar en equipos físicos separados.

- 2026-12-27 — ChatML, tokens por respuesta, Bing bajo petición, contexto móvil opcional y extensión local para VS Code en crates/nexus-vscode.

- 2026-12-27 — VS Code se instala y abre desde Chat → Conectar VS Code en el ejecutable de NEXUS AI.

- 2026-12-27 — Por petición expresa se agrega android/AGENTS.md, APK ARM64 experimental y conexión desde src/red.cjs mediante TLS con huella y clave efímera. APK firmado y protocolo probado en loopback, pendiente dispositivo físico.

- 2026-12-27 — El APK `target/Nexus-Android.apk` era anterior y no incluía la casilla «Mostrar mi celular en la red privada»; el APK con anuncio UDP es `target/Nexus-Android-LAN.apk`. Se endurece `android/Main.java` (respaldo `255.255.255.255` y envío directo a la IP del PC), se recompila el APK, se agrega prueba de compatibilidad del anuncio Android en `nexus-p2p` (110 pruebas pasan) y se actualizan README y la pista de «Equipos en la LAN». Verificado en Windows: `target/debug/nexus-ai.exe --conectar-vscode` instala la extensión `sebitoshi-nexus.nexus-local@0.2.0` y `--consulta` responde con el modelo Qwen 0.5B. Falta probar el anuncio UDP con un teléfono físico.

- 2026-12-27 — Extensión VS Code 0.3.0: el chat pasa a una pestaña propia (`WebviewPanel`) con historial, sugerencias, cola de preguntas y «Nuevo chat»; captura la selección del editor al invocar «Preguntar sobre la selección». `--consulta` acepta JSON con pregunta, últimos turnos y contexto (mantiene texto plano) y tiene prueba nueva. `movil.html` se rediseña en tema oscuro tipo ChatGPT y Android añade `Host.java` para alojar `llama-server` ARM64 con consentimiento explícito, elegir o descargar un GGUF (SHA-256) y servir HTTPS en el puerto 47802; la app nativa separa Chat y Dispositivo con la misma estética. Verificado en Windows: `cargo check/test/fmt/clippy` (111 pruebas), `node --check`, instalación de `sebitoshi-nexus.nexus-local@0.3.0`, `--consulta` con JSON y APK `target/Nexus-Android-LAN.apk` firmado (12.3 MB) con asset, motor y `Host` incluidos. Falta probar alojamiento local, descarga GGUF y UI en un teléfono físico y revisar la pestaña en la ventana real de VS Code.

- 2026-12-27 — Se publica la release `v0.2.0-beta.1` (pre-release) con el APK `Nexus-Android-LAN.apk` (12 301 521 bytes, SHA-256 `3FCC57C3D04587FAE89E97A7915D4BE3B5A21ABD93B848FF365E6E18767EDCC9`) en https://github.com/Sebitoshi/nexus-ai/releases/tag/v0.2.0-beta.1. Se descargó el asset y se verificó que coincide con el APK local.

- 2026-12-27 — Se agrega la pestaña **LAN** en Android (`android/Main.java`, `android/Lan.java`): escucha anuncios UDP 47801, lista equipos activos/inactivos y mueve allí la casilla **Mostrar mi celular en la red privada**; `Lan.java` arma y decodifica el anuncio v1 (probado en JVM con anuncios PC y Android). En Windows, la tarjeta **Conectar VS Code** aparece en la pantalla principal además de Chat, con prueba headless nueva. `target/Nexus-Android-LAN.apk` versión 0.2.0-beta.2 (código 4) pesa 12 301 522 bytes (SHA-256 `3412500C2902567878460089685417C5F33975F49AFAB8A58B079E95E70D32B5`) y `target/Nexus-Windows-x64.zip` pesa 73 987 516 bytes (SHA-256 `ADD9B7140A60A9C552D22EBFB69662D78DE8BF85B2903B450513EC88A7E587B6`). `cargo check`, `fmt --check`, `clippy --workspace --all-targets -D warnings` y `cargo test --workspace` (112 pruebas) pasan en Windows; el APK se recompiló, firmó y contiene `Lan`. Se publica la release `v0.2.0-beta.2` (pre-release) con `Nexus-Android-LAN.apk` y `Nexus-Windows-x64.zip` en https://github.com/Sebitoshi/nexus-ai/releases/tag/v0.2.0-beta.2. Falta probar la recepción LAN en un teléfono físico.

- 2026-12-30 — Emparejamiento LAN experimental entre clientes y anfitriones Windows y Android. El permiso de chat se recuerda hasta su revocación y se mantiene separado del permiso de cómputo. Falta probar equipos físicos separados.
- 2026-12-30 — Modos de participación activos en caliente, catálogo de 4 IA en PC y Android, y aporte de recursos del celular a la LAN sin códigos (`android/NodoRed.java`, protocolo v1 en el puerto 47803). La IA en LAN ya no exige «Iniciar nodo»: el PC anuncia el modelo mientras aloja y el celular tiene «Activar LAN» opcional. `cargo check/test/fmt/clippy` pasan; APK compilado y prueba cruzada Java↔Rust de recursos y tareas pasan. Falta probar en teléfono físico y Wi-Fi real.
- 2026-12-31 — Editor de código con diseño estilo Freebuff adaptado (`crates/nexus-editor/ui/editor.slint`), conectado a la IA local por `nexus-ai --consulta`. Se prueba «Compartir IA» en el PC: el servicio queda «Modelo disponible en la LAN» y el chat responde con Qwen 2.5 0.5B. Se sube Android a 0.2.0-beta.5 (código 7), se reconstruye `target/Nexus-Android-LAN.apk` (12 317 905 bytes, SHA-256 `165506a452dc759d48e49a88400e24a9bae612c4e1101d6e751bede60e93ae0b`) y se publica la release `v0.2.0-beta.5` (pre-release) con el APK. Falta probar en teléfono físico.

- 2027-01-01 — NEXUS AI Mobile beta 6 inicia una línea Android con firma persistente y búsqueda y descarga opcionales desde GitHub Releases. Ver android/AGENTS.md.

- 2027-01-01 — Extensión VS Code 0.4.0 con modo **Agente**: plan de tareas, permiso antes de aplicar cada cambio (diferencia antes/después) y permiso antes de compilar. `--consulta` acepta `max_tokens` (64 a 1200) para el agente. `node --check`, pruebas Node de utilidades y `cargo check/test/fmt/clippy` pasan; falta probar el flujo completo en VS Code con un modelo real.

- 2027-01-01 — Nombre del dispositivo editable en la app de escritorio y en Android (beta 11, código 13). En PC se guarda en `nombre_equipo.txt` junto a `nexus.db`; en Android en preferencias. Se usa en anuncios, nodo y portada. Publicada la release `v0.2.0-beta.11` con `Nexus-Mobile-13.apk` (12 334 290 bytes, SHA-256 `4b78eb769dad558de7432cd2be81da63d21b163d30a46aa8e4cd9e8e6725de1e`), `Nexus-Setup-13.exe` (95 980 544 bytes, SHA-256 `b496922ba979ae2d851a3f07cf5ae8f3995262fd11fdcfec8ad133ed399c5111`) y su `.sig`. `cargo check/test/fmt/clippy` y `node publicar.cjs` pasan. Pendiente probar en teléfono físico y la instalación real del EXE.

- 2027-01-01 — PC reordenado como el celular: «Participación» (Consumidor/Colaborador/Híbrido), tarjeta «IA en este PC» para descargar y alojar sin entrar a Chat, y botón «Aportar recursos a la red» en lugar de «Iniciar/Detener nodo». El PC anuncia su presencia por UDP cada 2 s mientras la app está abierta (sin anunciar recursos). Android beta 12 (código 14): bloqueo multicast para recibir anuncios, «Actualizar lista» reanuda la escucha y el anuncio propio, y distingue PC visible sin IA de PC con IA. `cargo check/test/fmt/clippy` y `android/build.ps1` pasan; APK `Nexus-Mobile-14.apk` (12 334 289 bytes, SHA-256 `9cf52b3dd785dbedef19df23e766bdb3f3cc97a63621e5db9cad613e3b0fd1f3`). Falta probar en teléfono físico y Wi-Fi real.

- 2027-01-01 — Panel de estadísticas en el inicio de PC (solo escritorio): tarjetas de tokens usados, tokens de salida, promedio por respuesta y respuestas de la sesión; uso de CPU, GPU y RAM con barras animadas cada 2 s; y tarjeta de ventilador con rotación decorativa (sin sensor de RPM en Windows). `nexus-platform::MetricasEquipo` lee CPU/RAM con sysinfo y GPU con un lector PowerShell oculto de `Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine`; `MotorIA::ultimos_tokens` da entrada/salida de llama.cpp. `cargo check/test/fmt/clippy` pasan; falta ver la ventana real y probar en un PC con GPU distinta.

- 2027-01-01 — Chat del PC: límite de tokens por respuesta configurable (64 a 4096, por defecto 1024) y permiso opcional para que la IA cree y edite archivos reales. Se elige una carpeta de trabajo (diálogo de Windows o ruta manual); la IA propone cambios con `<<<ARCHIVO>>>`/`<<<BUSCAR>>>`/`<<<REEMPLAZAR>>>` o JSON, la app valida rutas seguras dentro de la carpeta y muestra una tarjeta con «Aplicar cambios»/«Descartar» antes de escribir. `archivos.rs` nuevo con pruebas de rutas, parser, crear y editar. `cargo check/test/fmt/clippy` pasan; falta probar el flujo con un modelo real en la ventana.

- 2027-01-01 — Conexión manual en «Ver equipos» del PC: botón «Conexión manual · editar huella y clave» con campos para IP/URL del anfitrión, huella SHA-256 y clave de la sesión. `red.cjs` añade `connectKey` (verifica la huella fijada y usa `Authorization: Bearer clave` en `/modelos` y `/chat`); `OpcionesRed` lleva `clave` y `huella` y Windows las pasa como `NX_REMOTE_KEY` y `NX_REMOTE_PIN`. Si falla, el error se muestra en la tarjeta y se vuelve a «Ver equipos»; al conectar, abre Chat. `cargo check/test/fmt/clippy` y la prueba Node de emparejamiento (con `connectKey`) pasan; falta probar entre PC y teléfono reales.

- 2027-01-01 — Corregido «Mensaje demasiado largo para el contexto del modelo» en el agente de VS Code: `MotorLlamaCpp` usa contexto dinámico de 2048 a 8192 tokens (antes 512) y la extensión 0.4.1 pide hasta 1200 tokens por tarea. Probado con `--consulta` real sobre ~2800 tokens de entrada y 700 de salida, y extensión 0.4.1 instalada con `--conectar-vscode`.

- 2027-01-01 — App de escritorio: pantalla «Actualizaciones» con versión instalada, estado con punto de color y botón «Buscar actualización» que usa `actualizar.cjs` firmado. `cargo check`, `cargo test`, `cargo fmt --check` y `cargo clippy` pasan; falta probar la descarga e instalación real desde la pantalla.

- 2027-01-01 — Beta 10 (código 12): rediseño del apartado «Actualizaciones» en Android. APK `Nexus-Mobile-12.apk` (12 330 194 bytes, SHA-256 `eb58715a95b60004bc49a0bcb9bfb9c914e3f29dc448f19459117394b3b42c3b`) publicado en la release `v0.2.0-beta.10`. Falta probar en teléfono físico.

- 2027-01-01 — Beta 7. Interfaz clara y oscura, mapa LAN, diagnóstico, instalación por usuario y publicación local con pruebas.

## Distribución desde Windows

| Archivo | Función |
|---|---|
| `Instalar.cs` | Instalador por usuario e inicio de la aplicación y del editor. |
| `actualizar.cjs` | Comprueba GitHub al abrir desde Inicio si el usuario lo activa. Valida versión y firma Ed25519 antes de instalar. |
| `empaquetar.ps1` | Empaqueta ejecutables y runtime local. Requiere la clave privada .nexus-windows.pem. Usar -InicializarFirma solo la primera vez. |
| `publicar.cjs` | Valida y compila. Con --publicar prepara un borrador y publica tras verificar los tres archivos. |

Incrementar versionCode y versionName en android/AndroidManifest.xml para cada entrega. Ejecutar desde la raíz con el entorno de compilación de este PC (Rust MSVC, herramientas Android en TEMP/nxapk, Node, runtime en target/debug/nexus-runtime y Git con OpenSSL). Conservar fuera de Git las claves Android, .env y .nexus-windows.pem y hacer una copia privada. La clave pública de Windows se incorpora al instalador. No regenerar las claves al actualizar.

Usar `node publicar.cjs` para validar sin publicar. Con main limpio y sincronizado, ejecutar `node publicar.cjs --publicar` usando GitHub CLI autenticado o GH_TOKEN del entorno con escritura de contenidos. Si falla la subida, revisar el borrador antes de reintentar. No se publica en cada commit.

El instalador crea accesos en Inicio. Para cambiar la opción de actualización, volver a ejecutar el instalador de la versión actual. El diagnóstico local está en conexion.log junto a nexus.db y en %LOCALAPPDATA%/NexusMobilePC/actualizaciones.log.

- 2027-01-01 — Conexión PC simplificada: una sola acción «Usar IA» por equipo en «Ver equipos», habilitada aunque el PC tenga un servicio activo (lo cierra y conecta con el elegido); «Aportar recursos a la red» queda como la acción separada de CPU/RAM en Inicio. `cargo fmt/test/clippy` pasan (56 pruebas en nexus-app); falta probar el cambio de anfitrión en la ventana real.
- 2027-01-01 — Beta 15 (código 17): conexión más estable y estados claros. El PC reintenta el saludo TLS ante ECONNRESET y muestra «Modelo listo»/«IA apagada» en lugar de «IA local» cuando solo tiene el modelo descargado; al pulsar «Desconectar» o cerrar la app envía `POST /stop` al celular y el celular apaga su IA automáticamente. APK `Nexus-Mobile-17.apk` y `Nexus-Setup-17.exe` compilados, firmados y publicados en `v0.2.0-beta.15`; `red.cjs --pair`, `cargo check/test/fmt/clippy` pasan. Falta probar con el teléfono físico.
- 2027-01-01 — Android beta 14 (código 16): el celular mantiene la IA disponible con la pantalla apagada o NEXUS en segundo plano mientras esté activo «Alojar IA en el celular», con servicio en primer plano y aviso fijo (`HostService.java`). Antes, `onStop` detenía el anfitrión y el puerto 47802 se cerraba, por eso «Usar IA» no conectaba al apagar la pantalla. APK `Nexus-Mobile-16.apk` compilada y firmada; falta probar en teléfono físico.
- 2027-01-01 — Android beta 13 (código 15): al conectar desde el PC con «Usar IA», el celular muestra el diálogo «Solicitud de conexión · código» con Aceptar/Rechazar, publica una notificación de alta prioridad y repite el diálogo al volver a NEXUS si sigue pendiente. El PC muestra «Acepta en el celular…» mientras espera. Requiere «Alojar IA en el celular» activo y NEXUS abierto; el anfitrión se detiene en segundo plano. APK `Nexus-Mobile-15.apk` compilada y firmada; `red.cjs` y pruebas pasan; falta probar en teléfono físico.
- 2027-01-01 — Extensión VS Code 0.4.3: el agente crea archivos nuevos que no existen (incluidas carpetas), limpia marcas `<<<archivo>>>`/`<<<fin>>>` del modelo, reintenta si el contenido nuevo es de relleno y mejora las instrucciones de subtareas. `node --check`, prueba Node de utilidades y `cargo check/test/fmt/clippy` pasan; instalada con `--conectar-vscode`; falta probar el flujo completo en VS Code con un modelo real.
- 2027-01-01 — Agentes conectados en PC: cada equipo guardado como agente recibe automáticamente una parte de las preguntas del Chat o de `--consulta` (extensión VS Code), con aportes visibles y nuevo apartado «Agentes conectados» con sus tareas. `agentes.json` guarda los equipos (clave/huella o permiso emparejado); `red.cjs` admite `NX_REMOTE_AUTO` para reconectar sin pedir permiso nuevo. `cargo check/test/fmt/clippy` (56 pruebas en nexus-app) y la prueba Node de emparejamiento con modo automático pasan; falta probar con el celular físico y revisar la ventana.

## 7. Cómo se pide un cambio (para quien trabaja aquí)

1. Leer este archivo y el `AGENTS.md` de la carpeta afectada.
2. Revisar los archivos que se van a tocar.
3. Hacer el cambio más pequeño que cumpla el pedido.
4. Comprobar lo mínimo necesario (compilar, ejecutar la prueba que cubre el cambio o revisar el texto).
5. Actualizar el `AGENTS.md` de la carpeta y este archivo si cambió el plan general.
6. Informar qué se hizo y qué no se pudo comprobar.
