# AGENTS.md — carpeta crates/nexus-vscode/

## Propósito
Paquete de integración con VS Code: puente local entre la extensión de VS Code y el nodo NEXUS AI.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-vscode`, librería `nexus_vscode`, sin dependencias todavía. | 2026-12-27 |
| `src/lib.rs` | Hecho | Incluye `extension.js` y `package.json` como recursos embebidos. | 2026-12-27 |
| `extension.js` | Hecho | Extensión 0.3.0: barra de estado, `WebviewPanel` de chat en pestaña propia (historial, sugerencias, cola, «Nuevo chat») y comando para preguntar sobre la selección. Ejecuta `nexus-ai.exe --consulta` con JSON (pregunta, últimos turnos y contexto). | 2026-12-27 |
| `package.json` | Hecho | Manifiesto de `nexus-local` 0.3.0 con comandos `nexus.chat` y `nexus.preguntar`. | 2026-12-27 |

## Decisiones
- 2026-12-27 — El puente será local; no saldrá de la máquina.
- 2026-12-27 — Los mensajes usan Protocol Buffers.
- 2026-12-27 — La integración se prueba primero en Windows.
- 2026-12-27 — Sin dependencias de Windows: si necesita datos del sistema, los pide por las abstracciones de `nexus-platform`.

- 2026-12-27 — extension.js y package.json — Extensión de inicio automático. Ejecuta nexus-ai.exe --consulta al preguntar y envía solo la pregunta y la selección por stdin.

- 2026-12-27 — src/lib.rs y package.json — Manifiesto y extensión 0.2.0 incluidos en NEXUS. El comando local usa stdin.

- 2026-12-27 — extension.js y package.json 0.3.0 — El chat se abre en una pestaña de editor (`WebviewPanel`) con historial local, bienvenida tipo ChatGPT, «Nuevo chat» y cola para preguntas lanzadas mientras el modelo responde. La selección se captura al invocar el comando o se toma del editor activo/último editor. `--consulta` recibe JSON (`q`, `history`, `context`) por stdin; se mantiene compatibilidad con texto plano. Verificado con `node --check`, instalación `@0.3.0` e invocación JSON real; falta revisar la pestaña en la interfaz de VS Code.

## Pendientes
- [x] 2026-12-27 — Definir cómo se comunican VS Code y el nodo (por ejemplo un servidor local).
- [x] 2026-12-27 — Crear la extensión de VS Code en su propia carpeta con su `AGENTS.md`.
