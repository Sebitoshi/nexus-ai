# AGENTS.md — carpeta crates/nexus-editor/

## Propósito
Editor de código nativo en Rust + Slint con panel de IA local. Abre y guarda archivos de texto y envía preguntas al motor local a través de `nexus-ai --consulta` (el mismo puente que usa la extensión de VS Code).

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Slint, serde_json e i-slint-backend-testing para pruebas. | 2027-01-01 |
| `build.rs` | Hecho | Compila `ui/editor.slint`. | 2026-12-30 |
| `ui/editor.slint` | Hecho | Explorador, pestañas, conversaciones, adjuntos y modo Solo chat.  Selector de tema y ajuste por deslizador del ancho del panel de chat. | 2027-01-01 |
| `src/main.rs` | Hecho | Sesión multiproyecto, selector de Windows, protección de cambios, historial y consultas locales. | 2027-01-01 |

## Decisiones
- 2027-01-01 — Agente opcional con contexto del archivo activo, lista de rutas y adjuntos para la LAN autorizada. Propuestas JSON o bloques de código, revisión por archivo, prioridad a la integración local y protección de pestañas modificadas. Pendiente probar dos modelos físicos con permiso activo.
- 2027-01-01 — Selector de tema y ajuste por deslizador del ancho del panel de chat.
- 2027-01-01 - Se guarda la lista de proyectos y los turnos en %LOCALAPPDATA%\NexusEditor.json en texto plano. Los borradores y adjuntos son de sesión. Se envían hasta tres turnos correctos y 2500 caracteres repartidos entre hasta seis archivos elegidos por conversación. Las respuestas se abren como documentos nuevos. Los diálogos usan Windows Forms por PowerShell.
- 2026-12-30 — Se conecta al motor local con `nexus-ai --consulta` (subproceso), sin modificar el paquete `nexus-ai` ni la aplicación. La ruta del ejecutable se busca con `NEXUS_AI_EXE`, junto al propio ejecutable o en el `PATH`.
- 2026-12-30 — El archivo abierto se envía como contexto (hasta 2500 caracteres), igual que la extensión de VS Code.
- 2026-12-30 — `ui/editor.slint` adopta el diseño de Freebuff adaptado a NEXUS: fondo casi negro, acento verde lima `#9efc62`, tipografía monoespaciada, cabecera tipo terminal, cuadro de sesión, mensajes con prefijo `›`/`●` y pie con modelo, archivo y atajo. Sigue conectado a la IA local por `nexus-ai --consulta`.

## Pendientes
- [x] 2027-01-01 - Selector nativo de archivos y carpetas.
- [ ] Resaltado de sintaxis.
- [ ] Que la tarjeta «Conectar VS Code» de `nexus-app` abra este editor en lugar de VS Code.
