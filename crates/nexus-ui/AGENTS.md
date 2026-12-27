# AGENTS.md — carpeta crates/nexus-ui/

## Propósito
Paquete de interfaz de usuario con Slint. La ventana `MainWindow` está en `ui/main.slint` y se compila con `build.rs`. Expone la ventana a la aplicación como librería `nexus_ui`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-ui`, librería `nexus_ui`. Depende de `slint` y de `slint-build` para compilar. | 2026-12-27 |
| `build.rs` | Hecho | Compila `ui/main.slint` con información de depuración (`with_debug_info(true)`, necesaria para la API de pruebas de Slint) y avisa a Cargo cuando cambia. | 2026-12-27 |
| `src/lib.rs` | Hecho | Incluye el código generado por Slint (`slint::include_modules!()`). | 2026-12-27 |
| `ui/main.slint` | Hecho | Ventana `MainWindow`: título, casilla de autorización, botones "Iniciar nodo" y "Detener nodo" y texto de estado. La casilla llama a `detener()` en `toggled` cuando queda sin marcar. Revisada en Windows. | 2026-12-27 |

## Decisiones
- 2026-12-27 — El botón "Iniciar nodo" está desactivado hasta marcar la casilla de autorización.
- 2026-12-27 — El texto de estado y la autorización son propiedades de la ventana; `nexus-app` las actualiza.
- 2026-12-27 — Al quitar la autorización se llama a `detener()`, para que el nodo no comparta recursos sin permiso. Se usa el evento `toggled` de la casilla (no `changed autorizado`): `changed` no se dispara en modo headless y además `toggled` es la acción real del usuario. Verificado en la ventana real y en las pruebas automáticas.
- 2026-12-27 — Interfaz completa en Rust + Slint, como aplicación nativa de Windows.
- 2026-12-27 — Verificado: Slint 1.19.1 compila con MSVC en Windows y genera el binario.

## Pendientes
- [ ] Agregar pantalla de equipos de la LAN.
- [ ] Agregar pantalla de recursos compartidos y modelos locales.
- [ ] Mostrar el estado real del nodo.
- [x] 2026-12-27 — Pruebas automáticas de la interfaz en `crates/nexus-app/src/pruebas_interfaz.rs` (4 pruebas headless con `cargo test --workspace`).
