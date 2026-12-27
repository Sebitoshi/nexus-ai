# AGENTS.md — carpeta crates/nexus-resources/

## Propósito
Paquete de recursos compartidos y autorización explícita del propietario. Principio fundamental: ningún dispositivo aporta recursos sin autorización explícita. Incluye el almacén SQLite de autorizaciones y límites, y el administrador que calcula la disponibilidad real con una política conservadora. Todavía no se ejecutan modelos ni se distribuyen tareas de IA.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Depende de `nexus-platform` y `rusqlite` 0.44 (`bundled`, compila SQLite con MSVC). | 2026-12-27 |
| `src/lib.rs` | Hecho | `puede_compartir`, `ruta_base_datos()`, módulos `almacen`, `limites` y `administrador`, y reexportes. 3 pruebas. | 2026-12-27 |
| `src/limites.rs` | Hecho | `LimitesRecursos` (`cpu_porcentaje`, `gpu_porcentaje`, `memoria_mb`, `almacenamiento_mb`, `max_modelos`), validación, `acotar()` y constantes conservadoras. 3 pruebas. | 2026-12-27 |
| `src/almacen.rs` | Hecho | Almacén SQLite: autorizaciones con fecha, alcance y retirada; historial; límites guardados (`guardar_limites`, `limites`, `actualizar_limites`), instantánea de límites por autorización (`limites_de_autorizacion`), `actualizar_alcance_activo` y `otorgar_con_limites`. Modo de participación (`ModoParticipacion`: Consumidor, Colaborador, Híbrido) persistido en SQLite (`guardar_modo_participacion`, `modo_participacion`). 16 pruebas. | 2026-12-27 |
| `src/administrador.rs` | Hecho | `AdministradorRecursos`, `InstantaneaRecursos`, `RecursoOferta`, `EstadoSupervision`, `calcular_disponibles`, `calcular_autorizados`, `detectar_cambios`, `alcance_permitido`, topes conservadores y `comprometidos` (vacío). 11 pruebas con hardware sintético claramente marcado. | 2026-12-27 |

## Decisiones
- 2026-12-27 — La base vive en `ruta_base_datos()` = `directorio_datos()/nexus.db`; en Windows, `%APPDATA%\nexus-ai\nexus.db`.
- 2026-12-27 — Fechas en segundos UTC (`ahora_unix()`). Las variantes `otorgar_en` y `retirar_en` reciben la fecha para pruebas.
- 2026-12-27 — Alcance = lista de `RecursoPermitido` (tipo CPU/GPU/memoria/disco/modelo y nombre). Solo hay una autorización activa; el historial no se borra.
- 2026-12-27 — Tablas nuevas: `limites_recursos` (una fila, id = 1) y `limites_autorizacion` (instantánea de límites por autorización). Al otorgar se copian los límites vigentes; `actualizar_limites` actualiza también la autorización activa.
- 2026-12-27 — Límites por defecto conservadores: CPU 25 %, GPU 0 %, RAM 1024 MiB, almacenamiento 0 MiB, modelos 0. El consentimiento general no es permiso ilimitado.
- 2026-12-27 — Política conservadora (siempre se aplica encima del límite del usuario): CPU máximo 50 % de los núcleos lógicos (al menos 1 si el límite no es 0); GPU máximo 50 %; RAM: reserva el mayor entre 1 GiB y el 25 % del total, y nunca ofrece más de la mitad de la disponible; almacenamiento: por unidad reserva el mayor entre 1 GiB y el 10 % del total, y solo ofrece hasta la mitad de lo libre; modelos: como máximo `max_modelos`.
- 2026-12-27 — Distinción de capacidades: hardware detectado (total), `disponibles` (lo que se podría compartir con límites y disponibilidad actual), `autorizados` (vacío sin consentimiento) y `comprometidos` (vacío: todavía no se ejecutan tareas). No se suma la RAM de varios equipos como memoria única.
- 2026-12-27 — `AdministradorRecursos`: `fijar_autorizacion(false)` borra `autorizados` y `comprometidos` al momento y deja el cambio pendiente para la próxima supervisión; `actualizar(hardware, ahora)` procesa una detección y marca `EstadoSupervision::Activo` si hay algún dato o `ConErrores` si no hay ninguno; `detectar_cambios` avisa cambios de autorización, límites, RAM ≥ 20 % del total, GPU y recursos disponibles.
- 2026-12-27 — Modo de participación persistido en SQLite: tabla `modo_participacion` (una fila, id = 1), por defecto Consumidor. `ModoParticipacion` expone `puede_enviar_tareas` y `puede_ejecutar_tareas`.
- 2026-12-27 — Verificado en Windows el 2026-12-27: 33 pruebas en este paquete. Las pruebas con hardware simulado están marcadas como tales; las de CPU, RAM y almacenamiento usan datos reales en `nexus-platform`.

## Pendientes
- [ ] Relacionar `comprometidos` con tareas reales cuando exista inferencia distribuida (no avanzar todavía).
- [ ] Activar `PRAGMA foreign_keys = ON` y borrar recursos asociados si se borra una autorización.
- [ ] Medir recursos reales ya hecho en `nexus-platform`; falta compartir modelos si el usuario configura carpetas.
