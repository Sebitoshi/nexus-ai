# AGENTS.md — carpeta src/ui/

## Propósito
Interfaz de usuario con Slint. La ventana principal está en `main.slint` y se compila con `build.rs`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `main.slint` | Hecho | Ventana `MainWindow` con título, casilla de autorización, botones "Iniciar nodo" y "Detener nodo", y texto de estado. Al quitar la autorización (`changed autorizado`) llama a `detener()`. Revisada y probada en Windows. | 2026-12-27 |
| `mod.rs` | Hecho | Módulo Rust de la interfaz (por ahora solo documentación). | 2026-12-27 |

## Decisiones
- 2026-12-27 — El botón "Iniciar nodo" está desactivado hasta marcar la casilla de autorización.
- 2026-12-27 — El texto de estado y la autorización son propiedades de la ventana; `main.rs` los actualiza.
- 2026-12-27 — Interfaz completa en Rust + Slint, como aplicación nativa de Windows.
- 2026-12-27 — Verificar la compilación de Slint con MSVC antes de afirmar compatibilidad.
- 2026-12-27 — Verificado: Slint 1.19.1 compila con MSVC en Windows y genera el binario.
- 2026-12-27 — Revisión de la ventana en Windows: estado inicial "Nodo detenido" con "Iniciar nodo" desactivado; al marcar la casilla se activa; al iniciar muestra "Nodo iniciado: compartiendo recursos autorizados"; al detener muestra "Nodo detenido"; al quitar la casilla se detiene el nodo.
- 2026-12-27 — Corrección: al quitar la autorización el nodo no se detenía y el texto seguía diciendo "compartiendo recursos autorizados". Se agregó `changed autorizado` para llamar a `detener()`.

## Pendientes
- [ ] Agregar pantalla de equipos de la LAN.
- [ ] Agregar pantalla de recursos compartidos y modelos locales.
- [ ] Mostrar el estado real del nodo.
- [ ] Agregar pruebas automáticas de la interfaz (hoy la revisión fue manual).
- [x] 2026-12-27 — Verificar la compilación de Slint con la toolchain MSVC en Windows.
