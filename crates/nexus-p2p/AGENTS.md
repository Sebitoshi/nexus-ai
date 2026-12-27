# AGENTS.md — carpeta crates/nexus-p2p/

## Propósito
Paquete del nodo P2P para la red local (LAN sin Internet): mensajes con Protocol Buffers y primera versión del nodo por TCP (saludo y consulta de recursos).

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-p2p`, librería `nexus_p2p`. Depende de `prost` y `tokio`; compila con `prost-build` y `protoc-bin-vendored`. | 2026-12-27 |
| `build.rs` | Hecho | Compila `proto/nexus.proto` con el `protoc` incluido en `protoc-bin-vendored` (no hace falta instalar `protoc` en Windows). | 2026-12-27 |
| `proto/nexus.proto` | Hecho | Mensajes `Saludo`, `Latido`, `SolicitudRecursos`, `RespuestaRecursos`, `Recurso`, `TipoRecurso` y `Mensaje` (paquete `nexus.v1`). | 2026-12-27 |
| `src/lib.rs` | Hecho | Expone `mensajes`, `nodo`, los tipos de `v1`, `NodoP2p` y `ServidorNodo`. | 2026-12-27 |
| `src/mensajes.rs` | Hecho | Codifica y lee mensajes por TCP con prefijo de longitud de 4 bytes big-endian y límite de 1 MiB. Prueba de ida y vuelta. | 2026-12-27 |
| `src/nodo.rs` | Hecho | `NodoP2p` con `nuevo`, `autorizar`, `id`, `nombre_equipo`, `escuchar` y `conectar`. `ServidorNodo` con `direccion` y `detener` (implementa `Debug`). 2 pruebas. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Versión 1 del protocolo (`VERSION_PROTOCOLO = 1`): el nodo que se conecta envía `Saludo`, recibe el `Saludo` del otro, envía `SolicitudRecursos` y recibe `RespuestaRecursos`.
- 2026-12-27 — Principio fundamental en la red: `NodoP2p` empieza sin autorización. Si el propietario no llamó a `autorizar`, la respuesta lleva `autorizado = false` y la lista de recursos vacía.
- 2026-12-27 — Transporte de esta versión: TCP con Tokio y mensajes con prefijo de longitud. rust-libp2p y Quinn se agregarán después; hay que verificarlos en Windows.
- 2026-12-27 — Los mensajes usan Protocol Buffers con `prost`; `protoc` viene de `protoc-bin-vendored` para que el build funcione en Windows sin herramientas extra.
- 2026-12-27 — Sin dependencias de Windows ni APIs exclusivas de Linux en este paquete. Si necesita datos del sistema, los pide por las abstracciones de `nexus-platform`.
- 2026-12-27 — `Latido` está definido en el `.proto` pero todavía no se usa.
- 2026-12-27 — Verificado en Windows el 2026-12-27: `cargo check`, `cargo test` (3 de 3 en este paquete), `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan.

## Pendientes
- [ ] Descubrimiento de equipos en la LAN (por ejemplo difusión UDP) para no escribir la dirección a mano.
- [ ] Reemplazar o ampliar el transporte con rust-libp2p y Quinn; verificar su compilación con MSVC en Windows.
- [ ] Usar `Latido` para detectar nodos conectados.
- [ ] Consultar la autorización real desde `nexus-resources` en lugar de recibir los recursos con `autorizar`.
- [ ] Definir qué recursos se comparten (CPU, GPU, memoria, disco, modelos) y cómo se miden.
- [ ] Aceptar conexiones solo de la LAN y cerrar las conexiones inactivas.
- [ ] Agregar pruebas de versión de protocolo distinta y de mensajes inválidos.
