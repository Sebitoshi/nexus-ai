# AGENTS.md — carpeta src/app/

## Propósito
Capa de aplicación. Conecta la interfaz con el nodo P2P, los recursos compartidos y el motor de IA.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `mod.rs` | Hecho | `estado_inicial()`, `iniciar_nodo(autorizado)` y `detener_nodo()`. Inicia el nodo solo si hay autorización explícita. | 2026-12-27 |

## Decisiones
- 2026-12-27 — `iniciar_nodo` consulta a `resources::puede_compartir` para respetar el principio fundamental.

## Pendientes
- [ ] Guardar el estado del nodo en una estructura propia.
- [ ] Llamar al nodo P2P real y al motor de IA desde aquí.
