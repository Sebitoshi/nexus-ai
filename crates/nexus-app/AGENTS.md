# AGENTS.md — carpeta crates/nexus-app/

## Propósito
Paquete binario `nexus-ai`. Contiene el punto de entrada y la capa de aplicación que conecta la interfaz con los recursos, el nodo P2P y el motor de IA.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-app`, binario `nexus-ai`. Depende de `slint`, `nexus-ui`, `nexus-resources`, `nexus-p2p`, `nexus-platform` y `tokio`. En `dev-dependencies`: `i-slint-backend-testing = "=1.19.1"`. | 2026-12-27 |
| `src/main.rs` | Hecho | Punto de entrada. `conectar_ventana` crea el estado inicial y conecta `iniciar` y `detener` con `app`. Mantiene el `NodoEnEjecucion` real: al pulsar "Iniciar nodo" llama a `app::iniciar_nodo`, muestra la dirección real y guarda el nodo; al pulsar "Detener nodo" o retirar la autorización lo apaga y suelta. Si el nodo ya está iniciado, ignora otra pulsación. | 2026-12-27 |
| `src/app.rs` | Hecho | `identidad_nodo()` y `crear_nodo(autorizado)` (usan `nexus_platform::nombre_equipo()` y aplican la autorización al nodo), `NodoEnEjecucion` (runtime de Tokio + `ServidorNodo`), `iniciar_nodo(autorizado)` e `iniciar_nodo_en(autorizado, direccion)`, `mensaje_iniciado(direccion)`, `estado_inicial()` y `detener_nodo()`. Inicia solo con autorización explícita. Incluye 9 pruebas unitarias. | 2026-12-27 |
| `src/pruebas_interfaz.rs` | Hecho | 4 pruebas automáticas de la interfaz con el backend de pruebas de Slint (sin ventana): estado inicial, marcar autorización, iniciar, detener y retirada de autorización. | 2026-12-27 |

## Decisiones
- 2026-12-27 — `iniciar_nodo` consulta a `nexus_resources::puede_compartir` para respetar el principio fundamental.
- 2026-12-27 — El binario conserva el nombre `nexus-ai`, así que el ejecutable sigue siendo `nexus-ai.exe`.
- 2026-12-27 — La aplicación usará Tokio como runtime asíncrono y Rayon para cómputo local paralelo.
- 2026-12-27 — Sin dependencias de Windows en esta capa; los datos del sistema llegan por las abstracciones de `nexus-platform` (`plataforma_actual()`).
- 2026-12-27 — No se declaran dependencias sin usar: `nexus-p2p`, `nexus-ai` y `nexus-vscode` se agregan al conectarlas.
- 2026-12-27 — Pruebas de interfaz automáticas con `i-slint-backend-testing` (versión exacta `=1.19.1`, la misma de Slint) y `init_no_event_loop()`. Buscan los elementos por su etiqueta accesible y los activan como un usuario. Requieren la información de depuración que activa `crates/nexus-ui/build.rs`.
- 2026-12-27 — Las pruebas viven en el binario (`src/pruebas_interfaz.rs` y el módulo `tests` de `app.rs`) porque el paquete es binario; `cargo test --workspace` las ejecuta.
- 2026-12-27 — 8 pruebas en este paquete: 4 de `app` y 4 de interfaz. Verificado en Windows el 2026-12-27.
- 2026-12-27 — Usa `nexus-platform`: `nombre_equipo()` da el nombre real del equipo y el identificador del nodo (`nexus-<equipo>`, en minúsculas y con guiones). Sin código de Windows en este paquete.
- 2026-12-27 — Al pulsar "Iniciar nodo" se abre el servidor real con `NodoP2p::escuchar` sobre Tokio (`Runtime::new` + `block_on` solo para el arranque) en la dirección `0.0.0.0:47800` (`DIRECCION_ESCUCHA`, todos los adaptadores de la LAN). Al pulsar "Detener nodo" o retirar la autorización se aborta el servidor y se suelta el runtime, de modo que el puerto queda libre.
- 2026-12-27 — El estado muestra la dirección real: `Nodo iniciado: compartiendo recursos autorizados en <dirección>`. Si el puerto está ocupado, muestra el error de enlace.
- 2026-12-27 — Las pruebas de interfaz usan `usar_direccion_de_prueba("127.0.0.1:0")` (solo bajo `cfg(test)`) para escuchar en loopback con puerto libre y no tocar la red real.
- 2026-12-27 — El nodo se crea con autorización aplicada: `crear_nodo(true)` llama a `NodoP2p::autorizar` (por ahora con lista de recursos vacía, porque todavía no se miden recursos reales); `crear_nodo(false)` deja el nodo sin autorización.
- 2026-12-27 — Prueba de conexión real entre nodos: el servidor que abre `iniciar_nodo_en` responde a otro `NodoP2p` con el id del equipo y `autorizado = true`.
- 2026-12-27 — 13 pruebas en este paquete: 9 de `app` y 4 de interfaz. Verificado en Windows el 2026-12-27, también en la ventana real con `netstat`: el puerto 47800 queda en LISTENING al iniciar y libre al detener o retirar la autorización.

## Pendientes
- [ ] Guardar el estado del nodo en una estructura propia.
- [ ] Permitir elegir el puerto o la interfaz de red (hoy fijo en `0.0.0.0:47800`).
- [ ] Compartir recursos reales en el nodo autorizado (hoy se autoriza con lista de recursos vacía).
- [ ] Leer el alcance permitido desde el almacén SQLite de `nexus-resources` al iniciar el nodo.
- [ ] Agregar `nexus-ai` y `nexus-vscode` como dependencias cuando se conecten.
