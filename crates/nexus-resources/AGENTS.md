# AGENTS.md — carpeta crates/nexus-resources/

## Propósito
Paquete de recursos compartidos y autorización explícita del propietario.
Principio fundamental: ningún dispositivo aporta recursos sin autorización explícita.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-resources`, librería `nexus_resources`. Depende de `nexus-platform`. | 2026-12-27 |
| `src/lib.rs` | Hecho | `puede_compartir(permiso_explicito)`: devuelve `true` solo con permiso explícito. `ruta_base_datos()` devuelve `<directorio_datos>/nexus.db`. Incluye 3 pruebas unitarias. | 2026-12-27 |

## Decisiones
- 2026-12-27 — La autorización se controla en un solo lugar para que ningún módulo la pueda saltar.
- 2026-12-27 — Los datos de autorización y de recursos se guardarán en SQLite.
- 2026-12-27 — Sin dependencias de Windows ni de Slint en este paquete; el acceso al sistema va por las abstracciones de `nexus-platform`.
- 2026-12-27 — `ruta_base_datos()` usa `directorio_datos()` de `nexus-platform`: en Windows queda en `%APPDATA%\nexus-ai\nexus.db`. El archivo todavía no se crea.
- 2026-12-27 — 3 pruebas unitarias en este paquete. Verificado en Windows el 2026-12-27.
- 2026-12-27 — Pruebas unitarias: `cargo test --workspace` pasa 2 de 2 en Windows.

## Pendientes
- [ ] Crear la carpeta de datos si no existe y abrir la base con `rusqlite` en `ruta_base_datos()`.
- [ ] Guardar la autorización con su fecha y alcance en SQLite.
- [ ] Definir las tablas de SQLite para autorización y recursos.
- [ ] Poder retirar la autorización en cualquier momento.
- [ ] Definir qué recursos se pueden compartir: CPU, GPU, memoria, disco, modelos.
