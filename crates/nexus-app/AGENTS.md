# AGENTS.md — carpeta crates/nexus-app/

## Propósito
Paquete binario `nexus-ai`. Punto de entrada y capa de aplicación: conecta la interfaz Slint con el almacén SQLite, el administrador de recursos, el hardware real (`nexus-platform`) y el nodo P2P.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Depende de `slint`, `nexus-ui`, `nexus-resources`, `nexus-p2p`, `nexus-platform` y `tokio`. En `dev-dependencies`: `i-slint-backend-testing = "=1.19.1"`. | 2026-12-27 |
| `src/app.rs` | Hecho | Lógica de aplicación: identidad, máquina de estados del nodo (`iniciar_nodo_con`, `iniciar_nodo_con_instantanea`), descubrimiento, consentimiento (`recuperar_consentimiento`, `otorgar_consentimiento`, `revocar_consentimiento`, `guardar_limites_consentimiento`), capacidades y recursos en Protobuf (`capacidades_proto`, `recursos_proto`, `aplicar_instantanea_a_nodo`), `supervisar_una_vez` y textos de la pantalla (`describir_recursos`, `VistaRecursos`). 20 pruebas. | 2026-12-27 |
| `src/main.rs` | Hecho | Conecta la ventana con `EstadoAplicacion` (almacén, administrador, nodo, equipos, historial de chat). Recupera el consentimiento y los límites al iniciar; guarda o revoca el permiso en SQLite al cambiar la casilla; inicia el nodo con la última foto de recursos; publica capacidades en el servidor en marcha; guarda límites desde la pantalla; hilo supervisor cada 5 s que detecta hardware sin bloquear la interfaz y actualiza pantalla y nodo. También expone `nombre_equipo`, `nodo_activo`, `supervision_activa`, `mensaje_error`, `cambiar_chat` y `enviar_mensaje` (con aviso honesto mientras no esté integrado `llama.cpp`). Si la base de datos no abre, usa SQLite en memoria y avisa. | 2026-12-27 |
| `src/pruebas_interfaz.rs` | Hecho | 11 pruebas headless: iniciar/detener/retirada, pantalla de equipos, pantalla de recursos, abrir/volver, guardar límites con acotado, persistencia y revocación del consentimiento al reabrir la base, y apertura/cierre/envío de mensajes en Chat. | 2026-12-27 |

## Decisiones
- 2026-12-27 — La interfaz ya usa SQLite: la casilla recupera el consentimiento al iniciar, lo otorga al marcarla (con límites y alcance según la última supervisión) y lo revoca al desmarcarla (detiene el nodo, retira la autorización y borra los recursos autorizados).
- 2026-12-27 — Cambiar los límites en la pantalla "Recursos del equipo" valida, guarda en SQLite, recalcula disponibilidad y actualiza el alcance de la autorización activa y el nodo P2P en marcha (`actualizar_compartido`).
- 2026-12-27 — Si el nodo se inicia antes de la primera supervisión, arranca autorizado con listas vacías; el hilo supervisor publica las capacidades en cuanto termina la primera detección.
- 2026-12-27 — El hilo supervisor usa `ConfiguracionHardware::por_defecto()` y llama a `app::supervisar_una_vez`; nunca toca el hilo de la interfaz (actualiza con `slint::invoke_from_event_loop`).
- 2026-12-27 — Datos de hardware en pruebas unitarias de `app.rs`: se usa un hardware sintético marcado como tal solo para probar consentimiento, límites y capacidades; las métricas reales se verifican en `nexus-platform` y en la ventana real.
- 2026-12-27 — Las pruebas de interfaz usan `usar_direccion_de_prueba(\"127.0.0.1:0\")`, `usar_descubrimiento_de_prueba(...)` y una base en memoria o temporal para no tocar los datos reales del usuario.
- 2026-12-27 — Verificado en Windows el 2026-12-27: 30 pruebas en este paquete (20 de `app` y 10 de interfaz). En la ventana real la pantalla "Recursos del equipo" mostró supervisión activa, CPU AMD Ryzen 5 5600GT (12 lógicos, 6 físicos), RAM 15.4 GiB (5.1 disponibles, 10.3 en uso), GPU AMD Radeon(TM) Graphics (512 MiB), 1 unidad de 301.4 GiB (170.3 libres), modelos no disponibles, autorizados ninguno y disponibles CPU (3 nucleos) · RAM (1024 MiB).

## Pendientes
- [ ] Temporizador que pase equipos a `Inactivo` sin esperar otro anuncio.
- [ ] Conectar la pantalla de equipos con consultas de recursos/capacidades a un equipo encontrado.
- [ ] Ver el historial de autorizaciones en la interfaz.
- [ ] Compartir modelos configurando carpetas desde la interfaz.
- [ ] Conectar la pantalla de Chat con inferencia real cuando se integre `llama.cpp` en `nexus-ai`.
- [ ] Agregar `nexus-ai` y `nexus-vscode` como dependencias cuando se conecten.
