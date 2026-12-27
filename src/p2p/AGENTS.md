# AGENTS.md — carpeta src/p2p/

## Propósito
Nodo P2P para la red local (LAN sin Internet): descubrimiento de equipos y conexión entre nodos.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `mod.rs` | Pendiente | Solo documentación del módulo. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Red P2P con rust-libp2p y transporte QUIC con Quinn.
- 2026-12-27 — Red asíncrona sobre Tokio.
- 2026-12-27 — Mensajes entre nodos en Protocol Buffers.
- 2026-12-27 — Sin dependencias de Windows ni APIs exclusivas de Linux en este módulo.
- 2026-12-27 — Verificar la compatibilidad de rust-libp2p y Quinn en Windows antes de asegurarla.

## Pendientes
- [ ] Elegir el mecanismo de descubrimiento en la LAN (por ejemplo difusión UDP).
- [ ] Verificar la compilación de rust-libp2p y Quinn con MSVC en Windows.
- [ ] Definir los mensajes en Protocol Buffers.
- [ ] Definir el formato de los mensajes entre nodos.
- [ ] Implementar la conexión y el cierre de conexión.
- [ ] No usar Internet: todo el tráfico queda en la LAN.
