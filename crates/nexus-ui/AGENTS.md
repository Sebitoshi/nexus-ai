# AGENTS.md — carpeta crates/nexus-ui/

## Propósito
Paquete de interfaz de usuario con Slint. La ventana `MainWindow` está en `ui/main.slint` y se compila con `build.rs`. Expone la ventana a la aplicación como librería `nexus_ui`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Depende de `slint` y de `slint-build` para compilar. | 2026-12-27 |
| `build.rs` | Hecho | Compila `ui/main.slint` con `with_debug_info(true)` (necesario para las pruebas de Slint) y avisa a Cargo cuando cambia. | 2026-12-27 |
| `src/lib.rs` | Hecho | Incluye el código generado por Slint (`slint::include_modules!()`). | 2026-12-27 |
| `ui/main.slint` | Hecho | Ventana `MainWindow` (600×620) con tres pantallas: principal (casilla de autorización, "Iniciar nodo", "Detener nodo", estado, "Recursos del equipo", "Ver equipos"), "Equipos en la LAN" (nombre, dirección, estado; "Volver") y "Recursos del equipo" (supervisión, CPU, RAM, GPU, almacenamiento, modelos locales, autorizados, disponibles, comprometidos, límites con `SpinBox` y "Guardar límites"; "Volver"). Revisada en Windows. | 2026-12-27 |

## Decisiones
- 2026-12-27 — El botón "Iniciar nodo" está desactivado hasta marcar la casilla de autorización.
- 2026-12-27 — Al quitar la autorización se llama a `detener()` y a `cambio_autorizacion()` en el evento `toggled` de la casilla (no `changed`, que no se dispara en modo headless). También se llama a `cambio_autorizacion()` al marcar.
- 2026-12-27 — Pantalla de equipos: propiedad `ver_equipos`, modelo `equipos` (lista de `Equipo`: nombre, id, dirección, estado) y llamada `cambiar_vista()`.
- 2026-12-27 — Pantalla de recursos: propiedad `ver_recursos`, textos `cpu_texto`, `memoria_texto`, `gpu_texto`, `almacenamiento_texto`, `modelos_texto`, `autorizados_texto`, `disponibles_texto`, `comprometidos_texto`, `estado_supervision` y `mensaje_recursos`; límites como enteros `limite_cpu`, `limite_gpu`, `limite_ram_mb`, `limite_almacenamiento_mb` y `limite_modelos` enlazados a `SpinBox`; llamadas `cambiar_recursos()` y `guardar_limites()`. Las pantallas son excluyentes entre sí.
- 2026-12-27 — Verificado: Slint 1.19.1 compila con MSVC en Windows y la ventana real muestra la pantalla de recursos con hardware real y los cinco controles de límites.

## Pendientes
- [ ] Pantalla de modelos locales con detalle y selección.
- [ ] Mostrar el historial de autorizaciones.
- [ ] Usar una lista con desplazamiento si se encuentran muchos equipos o modelos.
