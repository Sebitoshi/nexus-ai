# AGENTS.md — carpeta crates/nexus-p2p/

## Propósito
Paquete del nodo P2P para la red local (LAN sin Internet): mensajes con Protocol Buffers, nodo por TCP (saludo, consulta de recursos y capacidades resumidas) y descubrimiento de equipos por difusión UDP.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Depende de `prost` y `tokio` (con `net`, `time` y `sync`); compila con `prost-build` y `protoc-bin-vendored`. | 2026-12-27 |
| `build.rs` | Hecho | Compila `proto/nexus.proto` con el `protoc` incluido en `protoc-bin-vendored`. | 2026-12-27 |
| `proto/nexus.proto` | Hecho | Mensajes `Saludo`, `Latido`, `SolicitudRecursos`, `RespuestaRecursos`, `SolicitudTarea`, `RespuestaTarea`, `Recurso`, `TipoRecurso`, `EstadoNodo`, `CapacidadesNodo`, `CapacidadCpu`, `CapacidadMemoria`, `CapacidadAlmacenamiento`, `CapacidadGpu`, `CapacidadModelo`, `Mensaje` y `Anuncio` (paquete `nexus.v1`). | 2026-12-27 |
| `src/lib.rs` | Hecho | Expone `mensajes`, `nodo`, `descubrimiento`, los tipos de `v1`, `NodoP2p`, `ServidorNodo`, `Anuncio` y `Descubrimiento`. | 2026-12-27 |
| `src/mensajes.rs` | Hecho | Escritura y lectura por TCP con prefijo de longitud y límite de 1 MiB. Validación de respuestas, capacidades, solicitudes y respuestas de tarea. 6 pruebas + 4 de tarea. | 2026-12-27 |
| `src/nodo.rs` | Hecho | `NodoP2p` con estado compartido actualizable en caliente (`autorizar`, `con_capacidades`, `actualizar_compartido`), `escuchar`, `conectar` (valida la respuesta), `enviar_tarea` y aceptación de tareas (`con_aceptacion_tareas`, `acepta_tareas`). `ServidorNodo` con `direccion` y `detener`. 7 pruebas. | 2026-12-27 |
| `src/descubrimiento.rs` | Hecho | Descubrimiento UDP en el puerto 47801: `Anuncio` (Protocol Buffers), `abrir_socket_difusion`, `enviar_anuncio`, `iniciar_descubrimiento`, `Descubrimiento`. 4 pruebas (incluye compatibilidad con el anuncio del cliente Android). | 2026-12-27 |

## Decisiones
- 2026-12-27 — Versión 1 del protocolo (`VERSION_PROTOCOLO = 1`): saludo, solicitud de recursos y respuesta. Los campos nuevos de `RespuestaRecursos` son aditivos y compatibles.
- 2026-12-27 — Sin autorización el nodo responde `autorizado = false`, listas vacías y `capacidades = None`: no filtra hardware ni recursos.
- 2026-12-27 — Con autorización, `RespuestaRecursos` lleva `recursos` (autorizados), `recursos_disponibles` y `capacidades` (`CapacidadesNodo`): id del nodo, versión del protocolo, estado, CPU, memoria, almacenamiento resumido (unidades y totales), GPUs, modelos (nombre, formato, tamaño) y ambas listas de recursos. Sin rutas privadas.
- 2026-12-27 — El estado del nodo es compartido (`Arc<RwLock<...>>`) y `actualizar_compartido` permite cambiar autorización, alcance y capacidades sin reiniciar el servidor; con `autorizado = false` borra todo de inmediato.
- 2026-12-27 — Validación al recibir (`validar_respuesta`): máximos de 128 caracteres por nombre, 16 por unidad, 16 GPUs, 256 modelos y 512 recursos; rechaza cantidades no finitas o negativas, tipos desconocidos, estados inválidos, memoria disponible mayor que la total, nombres con rutas y recursos/capacidades sin autorización. Error `InvalidData`.
- 2026-12-27 — Transporte TCP + UDP con Tokio. rust-libp2p y Quinn quedan pendientes.
- 2026-12-27 — Descubrimiento: difusión UDP en `0.0.0.0:47801` hacia `255.255.255.255:47801`; ignora su propio id y otras versiones de protocolo.
- 2026-12-27 — Tareas distribuidas (PROMPT 4): `SolicitudTarea` y `RespuestaTarea` en el protocolo; un nodo colaborador o híbrido ejecuta tareas (echo) y devuelve el resultado; un nodo consumidor no acepta tareas. `enviar_tarea` conecta, intercambia saludos y valida la respuesta.
- 2026-12-27 — Verificado en Windows el 2026-12-27: 21 pruebas en este paquete.
- 2026-12-27 — Prueba de compatibilidad: los bytes que arma `android/Lan.java` (`presence`) se decodifican con `Anuncio::decodificar` (versión 1, id `android-…`, nombre `Android xxxx`, puerto 47803).

- 2026-12-30 — src/descubrimiento.rs · El anuncio UDP incluye el nombre del modelo solo al alojarlo. No otorga confianza.

- 2026-12-30 — src/descubrimiento.rs · Mantener la escucha tras un rechazo UDP de un destino.

## Pendientes
- [ ] Reemplazar o ampliar el transporte con rust-libp2p y Quinn; verificar su compilación con MSVC en Windows.
- [ ] Usar `Latido` para detectar nodos conectados.
- [ ] Probar el descubrimiento entre dos PC reales en la misma LAN.
- [ ] Aceptar conexiones solo de la LAN y cerrar las conexiones inactivas.
