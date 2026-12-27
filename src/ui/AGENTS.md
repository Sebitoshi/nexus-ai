# AGENTS.md — carpeta src/ui/

## Propósito
Interfaz de usuario con Slint. La ventana principal está en `main.slint` y se compila con `build.rs`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `main.slint` | Hecho | Ventana `MainWindow` con título, casilla de autorización, botones "Iniciar nodo" y "Detener nodo", y texto de estado. | 2026-12-27 |
| `mod.rs` | Hecho | Módulo Rust de la interfaz (por ahora solo documentación). | 2026-12-27 |

## Decisiones
- 2026-12-27 — El botón "Iniciar nodo" está desactivado hasta marcar la casilla de autorización.
- 2026-12-27 — El texto de estado y la autorización son propiedades de la ventana; `main.rs` los actualiza.

## Pendientes
- [ ] Agregar pantalla de equipos de la LAN.
- [ ] Agregar pantalla de recursos compartidos y modelos locales.
- [ ] Mostrar el estado real del nodo.
