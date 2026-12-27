# AGENTS.md — carpeta src/ai/

## Propósito
Motor de IA distribuida con modelos locales: carga de modelos y reparto de tareas entre nodos.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `mod.rs` | Pendiente | Solo documentación del módulo. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Los modelos son locales; no se usa ningún servicio en la nube.
- 2026-12-27 — Inferencia con llama.cpp.
- 2026-12-27 — Cómputo paralelo local con Rayon.
- 2026-12-27 — Sin dependencias de Windows en este módulo.

## Pendientes
- [ ] Elegir cómo se cargan y ejecutan los modelos locales con llama.cpp.
- [ ] Verificar la compilación de llama.cpp con MSVC en Windows.
- [ ] Definir cómo se reparten las tareas entre nodos autorizados.
- [ ] Registrar el uso de CPU, GPU y memoria de cada tarea.
