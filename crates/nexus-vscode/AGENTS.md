# AGENTS.md — carpeta crates/nexus-vscode/

## Propósito
Paquete de integración con VS Code: puente local entre la extensión de VS Code y el nodo NEXUS AI.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-vscode`, librería `nexus_vscode`, sin dependencias todavía. | 2026-12-27 |
| `src/lib.rs` | Hecho | Incluye `extension.js` y `package.json` como recursos embebidos. | 2026-12-27 |
| `extension.js` | Hecho | Extensión 0.4.3: barra de estado, `WebviewPanel` con modos **Chat** y **Agente** en pestaña propia. El agente crea un plan de tareas, pide aprobación, propone cambios (diferencia antes/después) y solo los aplica tras «Aplicar cambio». Al terminar pregunta antes de ejecutar `cargo check` o `npm run build`. Límites: solo edita dentro de la carpeta del proyecto y no toca `.git`, `node_modules`, `target` ni `.freebuff`. Utilidades puras marcadas entre `<agente-utilidades>` para pruebas con Node. | 2027-01-01 |
| `package.json` | Hecho | Manifiesto de `nexus-local` 0.4.3 con comandos `nexus.chat`, `nexus.agente` y `nexus.preguntar`, y botón `nexus.agente` en la barra del editor. | 2027-01-01 |

## Decisiones
- 2027-01-01 — Versión 0.4.3: si el archivo no existe, `aplicarCambio` lo crea (con carpetas) usando `reemplazar` como contenido; un `buscar` con marcas `<<<archivo>>>`/`<<<fin>>>` se limpia y se trata como archivo nuevo. `limpiarCambio` descarta cambios con solo marcas; `contenidoDebil` detecta contenido de relleno o demasiado corto en archivos nuevos y el agente reintenta una vez con instrucciones más estrictas. `promptCambios` incluye un ejemplo de creación y evita copiar marcas. `--consulta` de la extensión usa la versión instalada de `nexus-ai.exe`.
- 2027-01-01 — Versión 0.4.2: `--consulta` reparte automáticamente una parte de cada pregunta a los agentes guardados en `agentes.json` y añade sus aportes a la respuesta (la extensión no cambia).
- 2027-01-01 — Versión 0.4.1: el agente pide `max_tokens` 1200 por tarea (antes 700). El error «Mensaje demasiado largo para el contexto del modelo» venía del contexto fijo de 512 tokens en `nexus-ai`; ahora se amplía a 2048–8192. Instalada con `--conectar-vscode`.
- 2027-01-01 — Agente en la extensión sin dependencias nuevas: el modelo local (`--consulta` con `max_tokens` acotado a 1200) devuelve un plan numerado de hasta 5 tareas y luego cambios en JSON `{cambios:[{ruta,buscar,reemplazar}]}` (o bloque `ARCHIVO:` + cerrado). La extensión valida rutas, muestra cada propuesta y espera permiso antes de aplicar y antes de compilar. `--consulta` acepta `max_tokens` opcional en el JSON (por defecto 300). Verificado con `node --check`, pruebas Node de las utilidades y `cargo`; falta probar el flujo completo en VS Code con un modelo real.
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
