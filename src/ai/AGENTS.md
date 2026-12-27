# AGENTS.md — carpeta src/ai/

## Propósito
Motor de IA distribuida con modelos locales: carga de modelos y reparto de tareas entre nodos.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `mod.rs` | Pendiente | Solo documentación del módulo. Sin código todavía. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Los modelos son locales; no se usa ningún servicio en la nube.

## Pendientes
- [ ] Elegir cómo se cargan y ejecutan los modelos locales.
- [ ] Definir cómo se reparten las tareas entre nodos autorizados.
- [ ] Registrar el uso de CPU, GPU y memoria de cada tarea.
