# AGENTS.md — carpeta crates/nexus-app/

## Propósito
Paquete binario `nexus-ai`. Contiene el punto de entrada y la capa de aplicación que conecta la interfaz con los recursos, el nodo P2P y el motor de IA.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-app`, binario `nexus-ai`. Depende de `slint`, `nexus-ui` y `nexus-resources`. | 2026-12-27 |
| `src/main.rs` | Hecho | Crea la ventana `MainWindow` de `nexus-ui`, conecta `iniciar` y `detener` con `app` y ejecuta la ventana. | 2026-12-27 |
| `src/app.rs` | Hecho | `estado_inicial()`, `iniciar_nodo(autorizado)` y `detener_nodo()`. Inicia solo con autorización explícita. | 2026-12-27 |

## Decisiones
- 2026-12-27 — `iniciar_nodo` consulta a `nexus_resources::puede_compartir` para respetar el principio fundamental.
- 2026-12-27 — El binario conserva el nombre `nexus-ai`, así que el ejecutable sigue siendo `nexus-ai.exe`.
- 2026-12-27 — La aplicación usará Tokio como runtime asíncrono y Rayon para cómputo local paralelo.
- 2026-12-27 — Sin dependencias de Windows en esta capa; los datos del sistema llegan por las abstracciones de `nexus-platform` (`plataforma_actual()`).
- 2026-12-27 — No se declaran dependencias sin usar: `nexus-p2p`, `nexus-ai` y `nexus-vscode` se agregan al conectarlas.

## Pendientes
- [ ] Guardar el estado del nodo en una estructura propia.
- [ ] Agregar `nexus-p2p`, `nexus-ai` y `nexus-vscode` como dependencias cuando se conecten.
- [ ] Agregar el runtime de Tokio.
- [ ] Agregar `nexus-platform` como dependencia y usar `nombre_equipo()` al crear el nodo.
