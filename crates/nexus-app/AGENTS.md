# AGENTS.md — carpeta crates/nexus-app/

## Propósito
Paquete binario `nexus-ai`. Punto de entrada y capa de aplicación: conecta la interfaz Slint con el almacén SQLite, el administrador de recursos, el hardware real (`nexus-platform`) y el nodo P2P.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Depende de `nexus-ai` (llama por defecto), `slint`, `nexus-ui`, `nexus-resources`, `nexus-p2p`, `nexus-platform` y `tokio`. En `dev-dependencies`: `i-slint-backend-testing = "=1.19.1"`. | 2026-12-27 |
| `src/app.rs` | Hecho | Lógica de aplicación: identidad, máquina de estados del nodo (`iniciar_nodo_con`, `iniciar_nodo_con_instantanea`), descubrimiento, consentimiento (`recuperar_consentimiento`, `otorgar_consentimiento`, `revocar_consentimiento`, `guardar_limites_consentimiento`), capacidades y recursos en Protobuf (`capacidades_proto`, `recursos_proto`, `aplicar_instantanea_a_nodo`), `supervisar_una_vez` y textos de la pantalla (`describir_recursos`, `VistaRecursos`). 20 pruebas. | 2026-12-27 |
| `src/main.rs` | Hecho | Conecta la ventana con `EstadoAplicacion` (almacén, administrador, nodo, equipos, historial de chat). Recupera el consentimiento y los límites al iniciar; guarda o revoca el permiso en SQLite al cambiar la casilla; inicia el nodo con la última foto de recursos; publica capacidades en el servidor en marcha; guarda límites desde la pantalla; hilo supervisor cada 5 s que detecta hardware sin bloquear la interfaz y actualiza pantalla y nodo. También expone `nombre_equipo`, `nodo_activo`, `supervision_activa`, `mensaje_error`, `cambiar_chat` y `enviar_mensaje` (con inferencia local en segundo plano y hasta tres turnos de contexto). `--consulta` acepta JSON (`q`, `history`, `context`) o texto plano para VS Code. Si la base de datos no abre, usa SQLite en memoria y avisa.  Diagnóstico TCP de equipos LAN y registro de eventos sin mensajes ni credenciales. Prueba de tema y mapa sin iniciar el nodo. | 2027-01-01 |
| `src/pruebas_interfaz.rs` | Hecho | 12 pruebas headless: iniciar/detener/retirada, tarjeta "Conectar VS Code" visible en la pantalla principal, pantalla de equipos, pantalla de recursos, abrir/volver, guardar límites con acotado, persistencia y revocación del consentimiento al reabrir la base, y apertura/cierre/envío de mensajes en Chat.  Diagnóstico TCP de equipos LAN y registro de eventos sin mensajes ni credenciales. Prueba de tema y mapa sin iniciar el nodo. | 2027-01-01 |
| src/agentes.rs, src/main.rs y src/pruebas_interfaz.rs | Hecho | Evita duplicar el mensaje inicial del puente. Distingue el cierre de conexión, la falta de permiso y el modelo ocupado. Prueba del aviso y acceso a LAN. | 2027-01-01 |

## Decisiones
- 2027-01-01 — El editor solicita roles de programación a los agentes autorizados en paralelo y el PC integra los aportes. Se informa cada fallo y se reintenta en Markdown si falta código. Se valida el archivo contra la vista previa antes de escribir. Prueba real de botón local correcta, teléfono con permiso retirado.

- 2027-01-01 — src/main.rs valida el encendido antes de repartir tareas o iniciar inferencia. src/pruebas_interfaz.rs cubre el apagado, los agentes y las conexiones pendientes.

- 2027-01-01 — src/main.rs espera READY antes de abrir el chat remoto y conserva la vista ante errores. src/pruebas_interfaz.rs comprueba el aviso LAN con el panel manual cerrado.

- 2027-01-01 — src/main.rs restaura la ventana con la solicitud y guarda al agente después de READY. src/pruebas_interfaz.rs comprueba el aviso en Inicio y Chat.
- 2027-01-01 — Conexión simplificada en PC: la tarjeta de cada equipo en «Ver equipos» tiene una sola acción principal, «Usar IA» (se quitó «Probar», «Agente» y «Enviar tarea» de la tarjeta). «Usar IA» y la conexión manual cierran cualquier servicio activo y conectan con el equipo elegido si no se está generando ni descargando, así que ya no quedan desactivados por tener un servicio propio. Conectar guarda el equipo como agente para el reparto automático. El aporte de CPU/RAM sigue siendo la acción separada «Aportar recursos a la red» en Inicio.
- 2027-01-01 — Agentes conectados (`src/agentes.rs`): lista `agentes.json` junto a `nexus.db` con `{nombre, host, huella, clave}` (clave vacía = permiso de emparejamiento guardado). En «Ver equipos» el botón «Agente» guarda un equipo; «Usar IA» y la conexión manual también lo guardan. Al escribir en el Chat (si no es modo remoto) o al usar `--consulta`, `repartir` da a cada agente una parte de la pregunta (coordina, analiza pasos, revisa, ejemplo) y `consultar` la envía al puerto 47802 con el protocolo TLS de `red.cjs` (`NX_REMOTE_AUTO=1` evita pedir emparejamiento nuevo). Los aportes se añaden al Chat y a la respuesta de la extensión; las tareas se ven en el nuevo apartado «Agentes conectados». No usa recursos ni datos sin que el chat o la extensión envíen una tarea; el agente remoto debe autorizar el emparejamiento o tener huella/clave manual.
- 2027-01-01 — Conexión manual a un anfitrión: `parsear_conexion_manual` valida IP privada (puerto 47802), huella SHA-256 de 64 hex (acepta dos puntos y minúsculas) y clave de 16 a 64 caracteres alfanuméricos, `_` o `-`. Se pasa a `OpcionesRed { clave, huella }` y `red.cjs` usa `connectKey` (huella fijada + `Bearer clave`). Un fallo muestra el aviso en la tarjeta de «Ver equipos»; un `READY|` pasa a Chat.
- 2027-01-01 — Chat con archivos reales: `src/archivos.rs` lista la carpeta, valida rutas relativas dentro de ella (rechaza rutas absolutas, `..`, `.git`, `target`, `node_modules`, etc.), parsea propuestas (`<<<ARCHIVO>>>`…`<<<FIN>>>` o JSON `{"cambios":[...]}`), calcula antes/después y aplica solo cuando el usuario pulsa «Aplicar cambios». La carpeta de trabajo se recuerda en `carpeta_trabajo.txt`; el permiso (`archivos_activos`) empieza desactivado en cada sesión. El chat usa `max_tokens_chat` (64–4096, por defecto 1024) en `motor_chat_con`; el pie muestra «Tokens generados · N / límite».
- 2027-01-01 — Estadísticas del inicio: `tokens_entrada`, `tokens_salida` y `respuestas` se acumulan en `EstadoAplicacion` durante la sesión desde el chat local (con `MotorIA::ultimos_tokens`) y el chat LAN (`respuesta_red` lee `tokens` de salida). `iniciar_metricas` actualiza cada 2 s CPU, GPU, RAM y ventilador con `nexus_platform::metricas_equipo()`; si un dato falta se muestra «—», «No disponible» o «Sin sensor».
- 2027-01-01 — El PC anuncia su presencia por UDP (`anunciar_presencia`) cada 2 s mientras la app está abierta, aunque no se esté en «Ver equipos»; se omite si hay nodo P2P o servicio activo (ellos anuncian su propio puerto). Así el celular encuentra el PC sin abrir Chat ni alojar IA.
- 2027-01-01 — Nombre del equipo editable en la tarjeta del nodo local («Editar nombre», «Guardar» y «Cancelar», de 1 a 32 caracteres). `app::guardar_nombre_equipo` lo guarda en `nombre_equipo.txt` junto a `nexus.db`, `app::cargar_nombre_equipo` lo lee al iniciar y `identidad_nodo` lo usa en anuncios, chat y nodo. El anuncio de «Compartir IA» lee el nombre en cada envío. Pruebas unitarias y de interfaz nuevas.
- 2027-01-01 — Actualizaciones en escritorio: lee el código de versión de `%LOCALAPPDATA%/NexusMobilePC/version` (o muestra «Desarrollo»), y «Buscar actualización» ejecuta `nexus-runtime/node.exe actualizar.cjs <código>` junto al ejecutable instalado. Sin runtime o script junto al exe avisa y no hace nada. La comprobación silenciosa solo informa que terminó; el script firmado instala en segundo plano. Prueba headless nueva.
- 2027-01-01 — Diagnóstico TCP de equipos LAN y registro de eventos sin mensajes ni credenciales. Prueba de tema y mapa sin iniciar el nodo.
- 2026-12-27 — La interfaz ya usa SQLite: la casilla recupera el consentimiento al iniciar, lo otorga al marcarla (con límites y alcance según la última supervisión) y lo revoca al desmarcarla (detiene el nodo, retira la autorización y borra los recursos autorizados).
- 2026-12-27 — Cambiar los límites en la pantalla "Recursos del equipo" valida, guarda en SQLite, recalcula disponibilidad y actualiza el alcance de la autorización activa y el nodo P2P en marcha (`actualizar_compartido`).
- 2026-12-27 — Si el nodo se inicia antes de la primera supervisión, arranca autorizado con listas vacías; el hilo supervisor publica las capacidades en cuanto termina la primera detección.
- 2026-12-27 — El hilo supervisor usa `ConfiguracionHardware::por_defecto()` y llama a `app::supervisar_una_vez`; nunca toca el hilo de la interfaz (actualiza con `slint::invoke_from_event_loop`).
- 2026-12-27 — Datos de hardware en pruebas unitarias de `app.rs`: se usa un hardware sintético marcado como tal solo para probar consentimiento, límites y capacidades; las métricas reales se verifican en `nexus-platform` y en la ventana real.
- 2026-12-27 — Las pruebas de interfaz usan `usar_direccion_de_prueba(\"127.0.0.1:0\")`, `usar_descubrimiento_de_prueba(...)` y una base en memoria o temporal para no tocar los datos reales del usuario.
- 2026-12-27 — Verificado en Windows el 2026-12-27: 30 pruebas en este paquete (20 de `app` y 10 de interfaz). En la ventana real la pantalla "Recursos del equipo" mostró supervisión activa, CPU AMD Ryzen 5 5600GT (12 lógicos, 6 físicos), RAM 15.4 GiB (5.1 disponibles, 10.3 en uso), GPU AMD Radeon(TM) Graphics (512 MiB), 1 unidad de 301.4 GiB (170.3 libres), modelos no disponibles, autorizados ninguno y disponibles CPU (3 nucleos) · RAM (1024 MiB).

- 2026-12-27 — src/main.rs y Cargo.toml — Control de permisos y ciclo de vida del servicio. Chat del anfitrión por JSON con serde_json.

- 2026-12-27 — src/main.rs — ChatML de Qwen, 300 tokens máximos, búsqueda local opcional y modo --consulta por entrada estándar para VS Code.

- 2026-12-27 — Cargo.toml y src/main.rs — Integra nexus-vscode en el ejecutable y conecta la acción en segundo plano.

- 2026-12-27 — src/main.rs — `mensajes_consulta` lee JSON de `--consulta` con pregunta, hasta tres pares de historial y contexto de selección (recortado a 2500 caracteres); si no es JSON, mantiene una sola pregunta. Prueba `consulta_json_adjunta_historial_y_seleccion`. `nexus-app` pasa 35 pruebas (20 de `app`, 12 de interfaz y 3 de `main`); total del workspace 112.
- 2026-12-27 — src/pruebas_interfaz.rs — Prueba `la_pantalla_principal_muestra_conectar_vscode` verifica que la tarjeta «Conectar VS Code» está en la pantalla principal. La ventana real y la captura `docs/inicio-autorizado.png` muestran la tarjeta junto a Chat, Recursos y Ver equipos.

- 2026-12-30 — src/app.rs y src/main.rs · Anuncio del modelo activo, solicitudes entrantes, estado de cliente y chat LAN separado del historial local. Actualizar la lista cada dos segundos.

- 2026-12-30 — src/main.rs, src/app.rs y src/pruebas_interfaz.rs · Descubrimiento UDP pasivo al abrir Ver equipos sin autorización ni servidor. El chat remoto sigue al retirar el aporte.
- 2026-12-30 — src/main.rs, src/app.rs y crates/nexus-p2p/src/nodo.rs · Los modos se aplican en caliente al nodo (`acepta_tareas` compartido con `AtomicBool`); el catálogo suma Qwen 3B y Llama 3.2 1B; compartir IA o CPU/RAM ya no exige «Iniciar nodo» (solo autorización y modo Colaborador/Híbrido), y el PC anuncia el modelo por UDP mientras aloja para que el celular lo vea. `cargo check/test/fmt/clippy` pasan.

## Pendientes
- [ ] Temporizador que pase equipos a `Inactivo` sin esperar otro anuncio.
- [ ] Conectar la pantalla de equipos con consultas de recursos/capacidades a un equipo encontrado.
- [ ] Ver el historial de autorizaciones en la interfaz.
- [ ] Compartir modelos configurando carpetas desde la interfaz.
- [x] 2026-12-27 — Chat con MotorLlamaCpp por defecto. El selector instala modelos en modelos/ y guarda seleccion.txt tras verificar SHA-256. NEXUS_MODELO_LLAMA queda como alternativa.
- [ ] Verificar con CMake y un GGUF real. La prueba automatizada usa un motor de prueba.
- [x] 2026-12-27 — Integrar nexus-vscode.
