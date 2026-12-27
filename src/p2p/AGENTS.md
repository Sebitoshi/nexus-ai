# AGENTS.md — carpeta src/p2p/

## Propósito
Nodo P2P para la red local (LAN sin Internet): descubrimiento de equipos y conexión entre nodos.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `mod.rs` | Pendiente | Solo documentación del módulo. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Sin decisiones de diseño todavía.

## Pendientes
- [ ] Elegir el mecanismo de descubrimiento en la LAN (por ejemplo difusión UDP).
- [ ] Definir el formato de los mensajes entre nodos.
- [ ] Implementar la conexión y el cierre de conexión.
- [ ] No usar Internet: todo el tráfico queda en la LAN.
