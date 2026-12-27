# AGENTS.md — carpeta crates/nexus-resources/

## Propósito
Paquete de recursos compartidos y autorización explícita del propietario.
Principio fundamental: ningún dispositivo aporta recursos sin autorización explícita.
La autorización se guarda en SQLite (con fecha, alcance y retirada) dentro de la carpeta de datos del sistema.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-resources`, librería `nexus_resources`. Depende de `nexus-platform` y `rusqlite` (0.44, con SQLite incluido: no hace falta instalar SQLite). | 2026-12-27 |
| `src/lib.rs` | Hecho | `puede_compartir(permiso_explicito)` y `ruta_base_datos()` (`<directorio_datos>/nexus.db`). Reexporta el almacén. 3 pruebas. | 2026-12-27 |
| `src/almacen.rs` | Hecho | Almacén SQLite: `AlmacenAutorizaciones` (`abrir`, `abrir_en`, `en_memoria`, `otorgar`, `otorgar_en`, `activa`, `recursos_permitidos`, `retirar`, `retirar_en`, `historial`), `Autorizacion`, `RecursoPermitido`, `TipoRecurso`, `ErrorAlmacen` y `ahora_unix()`. 6 pruebas. | 2026-12-27 |

## Decisiones
- 2026-12-27 — La autorización se controla en un solo lugar para que ningún módulo la pueda saltar.
- 2026-12-27 — Sin dependencias de Windows ni de Slint en este paquete; el acceso al sistema va por las abstracciones de `nexus-platform`.
- 2026-12-27 — `ruta_base_datos()` usa `directorio_datos()` de `nexus-platform`: en Windows queda en `%APPDATA%\nexus-ai\nexus.db`.
- 2026-12-27 — Tablas: `autorizaciones` (`id`, `otorgada_en`, `retirada_en`) y `recursos_permitidos` (`autorizacion_id`, `tipo`, `nombre`).
- 2026-12-27 — Fechas en segundos desde 1970-01-01 (UTC), como enteros (`ahora_unix()`). `otorgar_en` y `retirar_en` reciben la fecha para pruebas deterministas.
- 2026-12-27 — El alcance es la lista de `RecursoPermitido` con su `TipoRecurso` (CPU, GPU, memoria, disco, modelo) y su nombre.
- 2026-12-27 — Solo hay una autorización activa a la vez: `activa()` devuelve la más reciente sin retirar. `otorgar` crea una nueva activa y `retirar` marca la fecha de retirada; el historial no se borra.
- 2026-12-27 — `abrir()` crea la carpeta de datos si no existe y usa `ruta_base_datos()`. `en_memoria()` y `abrir_en(ruta)` sirven para pruebas.
- 2026-12-27 — `rusqlite` usa la característica `bundled`: SQLite se compila con MSVC junto con el proyecto.
- 2026-12-27 — 9 pruebas en este paquete (3 de `lib.rs` y 6 de `almacen.rs`), incluidas la persistencia en archivo y la retirada. Verificado en Windows el 2026-12-27.

## Pendientes
- [ ] Conectar el almacén con la casilla de la interfaz y con `puede_compartir` para que el permiso dure entre sesiones.
- [ ] Que el propietario elija los recursos permitidos desde la interfaz.
- [ ] Medir los recursos reales (CPU, GPU, memoria, disco, modelos) para llenar el alcance.
- [ ] Activar `PRAGMA foreign_keys = ON` y borrar recursos asociados si se borra una autorización.
- [ ] Guardar la fecha en formato legible al mostrarla al usuario.
