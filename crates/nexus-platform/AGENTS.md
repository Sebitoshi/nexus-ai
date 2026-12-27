# AGENTS.md — carpeta crates/nexus-platform/

## Propósito
Paquete de plataforma: abstracciones para todo el código específico de cada sistema operativo. Los módulos centrales (`nexus-app`, `nexus-p2p`, `nexus-ai`, `nexus-resources`, `nexus-vscode`) usan estas abstracciones y no llevan dependencias ni `cfg(windows)` propios.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-platform`, librería `nexus_platform`, sin dependencias. | 2026-12-27 |
| `src/lib.rs` | Hecho | Enum `Sistema` (Windows, Linux, Android, Desconocido), trait `Plataforma` (`sistema`, `nombre_equipo`, `directorio_datos`) y funciones `plataforma_actual`, `sistema_actual`, `nombre_equipo`, `directorio_datos`. 4 pruebas. | 2026-12-27 |
| `src/windows.rs` | Hecho | Implementación `Windows` (solo se compila en Windows): `COMPUTERNAME` y carpeta `%APPDATA%\nexus-ai` (o `%LOCALAPPDATA%`, o carpeta temporal). | 2026-12-27 |
| `src/desconocido.rs` | Hecho | Implementación de reserva `Desconocido` para sistemas sin soporte y como base de pruebas. | 2026-12-27 |

## Decisiones
- 2026-12-27 — Todo el código dependiente del sistema operativo va detrás del trait `Plataforma`. Los módulos centrales piden los datos por estas funciones.
- 2026-12-27 — Solo Windows está implementado y verificado. Linux y Android tienen variantes reservadas en `Sistema`, pero su implementación se hará más adelante y habrá que verificarla.
- 2026-12-27 — Las implementaciones por sistema se eligen con `#[cfg]` en `lib.rs`. El paquete no depende de ninguna librería externa.
- 2026-12-27 — Si el equipo no informa su nombre, se usa `"equipo-desconocido"`; nunca se deja vacío.
- 2026-12-27 — La implementación de reserva se puede usar en pruebas y en sistemas no soportados.
- 2026-12-27 — Verificado en Windows el 2026-12-27: 4 pruebas pasan y `cargo check`, `cargo fmt --check` y `cargo clippy --workspace --all-targets` pasan.

## Pendientes
- [ ] Crear `src/linux.rs` con `XDG_DATA_HOME`/`/etc/hostname` y verificarlo en Linux.
- [ ] Crear `src/android.rs` y verificarlo en Android.
- [x] 2026-12-27 — Usar `directorio_datos()` en `nexus-resources` (ruta de la base SQLite).
- [x] 2026-12-27 — Usar `nombre_equipo()` en `nexus-app` al crear el nodo.
- [ ] Agregar a `Plataforma` los datos de CPU, GPU, memoria y disco cuando exista `nexus-resources`.
