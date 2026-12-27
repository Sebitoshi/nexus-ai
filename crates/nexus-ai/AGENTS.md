# AGENTS.md — carpeta crates/nexus-ai/

## Propósito
Paquete del motor de IA distribuida con modelos locales: carga de modelos y reparto de tareas entre nodos. El paquete se llama `nexus-ai` y la librería `nexus_ai_engine`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-ai`, librería `nexus_ai_engine`, sin dependencias todavía. | 2026-12-27 |
| `src/lib.rs` | Pendiente | Solo documentación del paquete. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Los modelos son locales; no se usa ningún servicio en la nube.
- 2026-12-27 — Inferencia con llama.cpp.
- 2026-12-27 — Cómputo paralelo local con Rayon.
- 2026-12-27 — Sin dependencias de Windows en este paquete. Si necesita datos del sistema, los pide por las abstracciones de `nexus-platform`.
- 2026-12-27 — El nombre de librería `nexus_ai_engine` evita confusión con el binario `nexus-ai`.

## Pendientes
- [ ] Elegir cómo se cargan y ejecutan los modelos locales con llama.cpp.
- [ ] Agregar llama.cpp y Rayon al manifiesto.
- [ ] Verificar la compilación de llama.cpp con MSVC en Windows.
- [ ] Definir cómo se reparten las tareas entre nodos autorizados.
- [ ] Registrar el uso de CPU, GPU y memoria de cada tarea.
