# AGENTS.md — carpeta crates/nexus-p2p/

## Propósito
Paquete del nodo P2P para la red local (LAN sin Internet): descubrimiento de equipos y conexión entre nodos.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-p2p`, librería `nexus_p2p`, sin dependencias todavía. | 2026-12-27 |
| `src/lib.rs` | Pendiente | Solo documentación del paquete. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Red P2P con rust-libp2p y transporte QUIC con Quinn.
- 2026-12-27 — Red asíncrona sobre Tokio.
- 2026-12-27 — Mensajes entre nodos en Protocol Buffers.
- 2026-12-27 — Sin dependencias de Windows ni APIs exclusivas de Linux en este paquete.
- 2026-12-27 — Verificar la compatibilidad de rust-libp2p y Quinn en Windows antes de asegurarla.

## Pendientes
- [ ] Elegir el mecanismo de descubrimiento en la LAN (por ejemplo difusión UDP).
- [ ] Agregar rust-libp2p, Quinn, Tokio y Protocol Buffers al manifiesto.
- [ ] Verificar la compilación de rust-libp2p y Quinn con MSVC en Windows.
- [ ] Definir los mensajes en Protocol Buffers.
- [ ] Implementar la conexión y el cierre de conexión.
- [ ] No usar Internet: todo el tráfico queda en la LAN.
