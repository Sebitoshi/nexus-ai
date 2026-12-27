# AGENTS.md — carpeta src/vscode/

## Propósito
Integración con VS Code: puente local entre la extensión de VS Code y el nodo NEXUS AI.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `mod.rs` | Pendiente | Solo documentación del módulo. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — El puente será local; no saldrá de la máquina.
- 2026-12-27 — Los mensajes usan Protocol Buffers.
- 2026-12-27 — La integración se prueba primero en Windows.

## Pendientes
- [ ] Definir cómo se comunican VS Code y el nodo (por ejemplo un servidor local).
- [ ] Crear la extensión de VS Code en su propia carpeta con su `AGENTS.md`.
