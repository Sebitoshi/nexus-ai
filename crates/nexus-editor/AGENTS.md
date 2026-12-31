# AGENTS.md — carpeta crates/nexus-editor/

## Propósito
Editor de código nativo en Rust + Slint con panel de IA local. Abre y guarda archivos de texto y envía preguntas al motor local a través de `nexus-ai --consulta` (el mismo puente que usa la extensión de VS Code).

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Binario `nexus-editor`; depende de `slint`, `slint-build` y `serde_json`. | 2026-12-30 |
| `build.rs` | Hecho | Compila `ui/editor.slint`. | 2026-12-30 |
| `ui/editor.slint` | Hecho | Ventana `EditorWindow` en tema oscuro: barra de ruta (Abrir, Guardar, Nuevo), editor de código (`TextEdit`) y panel de IA (historial de mensajes, pregunta, Aplicar al editor). | 2026-12-30 |
| `src/main.rs` | Hecho | Abre/guarda archivos, consulta `nexus-ai --consulta` con JSON (`q`, `history`, `context`) en un hilo y actualiza la interfaz. Acepta una ruta como argumento. | 2026-12-30 |

## Decisiones
- 2026-12-30 — Se conecta al motor local con `nexus-ai --consulta` (subproceso), sin modificar el paquete `nexus-ai` ni la aplicación. La ruta del ejecutable se busca con `NEXUS_AI_EXE`, junto al propio ejecutable o en el `PATH`.
- 2026-12-30 — El archivo abierto se envía como contexto (hasta 2500 caracteres), igual que la extensión de VS Code.
- 2026-12-30 — `ui/editor.slint` adopta el diseño de Freebuff adaptado a NEXUS: fondo casi negro, acento verde lima `#9efc62`, tipografía monoespaciada, cabecera tipo terminal, cuadro de sesión, mensajes con prefijo `›`/`●` y pie con modelo, archivo y atajo. Sigue conectado a la IA local por `nexus-ai --consulta`.

## Pendientes
- [ ] Abrir archivo con diálogo nativo del sistema (hoy se escribe la ruta).
- [ ] Resaltado de sintaxis y pestañas.
- [ ] Que la tarjeta «Conectar VS Code» de `nexus-app` abra este editor en lugar de VS Code.
