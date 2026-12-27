# AGENTS.md — carpeta crates/nexus-vscode/

## Propósito
Paquete de integración con VS Code: puente local entre la extensión de VS Code y el nodo NEXUS AI.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-vscode`, librería `nexus_vscode`, sin dependencias todavía. | 2026-12-27 |
| `src/lib.rs` | Pendiente | Solo documentación del paquete. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — El puente será local; no saldrá de la máquina.
- 2026-12-27 — Los mensajes usan Protocol Buffers.
- 2026-12-27 — La integración se prueba primero en Windows.
- 2026-12-27 — Sin dependencias de Windows: si necesita datos del sistema, los pide por las abstracciones de `nexus-platform`.

## Pendientes
- [ ] Definir cómo se comunican VS Code y el nodo (por ejemplo un servidor local).
- [ ] Crear la extensión de VS Code en su propia carpeta con su `AGENTS.md`.
