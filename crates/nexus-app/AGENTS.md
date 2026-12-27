# AGENTS.md — carpeta crates/nexus-app/

## Propósito
Paquete binario `nexus-ai`. Contiene el punto de entrada y la capa de aplicación que conecta la interfaz con los recursos, el nodo P2P y el motor de IA.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-app`, binario `nexus-ai`. Depende de `slint`, `nexus-ui`, `nexus-resources`, `nexus-p2p` y `nexus-platform`. En `dev-dependencies`: `i-slint-backend-testing = "=1.19.1"`. | 2026-12-27 |
| `src/main.rs` | Hecho | Punto de entrada. `conectar_ventana` crea el estado inicial, conecta `iniciar` y `detener` con `app` y guarda un `NodoP2p` mientras el nodo está iniciado. Al iniciar crea el nodo con `app::crear_nodo()`; al detener lo suelta. | 2026-12-27 |
| `src/app.rs` | Hecho | `identidad_nodo()` y `crear_nodo()` (usan `nexus_platform::nombre_equipo()`), `estado_inicial()`, `iniciar_nodo(autorizado)` y `detener_nodo()`. Inicia solo con autorización explícita. Incluye 6 pruebas unitarias. | 2026-12-27 |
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
- 2026-12-27 — Al pulsar "Iniciar nodo" se crea el objeto `NodoP2p` (sin abrir el servidor todavía) y al pulsar "Detener nodo" o retirar la autorización se suelta.
- 2026-12-27 — 10 pruebas en este paquete: 6 de `app` y 4 de interfaz. Verificado en Windows el 2026-12-27.

## Pendientes
- [ ] Guardar el estado del nodo en una estructura propia.
- [ ] Iniciar el servidor del nodo con `NodoP2p::escuchar` y detenerlo de verdad al salir.
- [ ] Agregar `nexus-ai` y `nexus-vscode` como dependencias cuando se conecten.
- [ ] Agregar el runtime de Tokio.
