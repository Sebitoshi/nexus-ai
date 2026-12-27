# TODO — Tareas del proyecto

Lista general de tareas. Las tareas de una carpeta específica van en el `AGENTS.md` de esa carpeta.

Estados: `[ ]` pendiente · `[x]` hecha · `[~]` en curso

## Definición del proyecto
- [x] 2026-12-27 — Definir nombre y descripción del proyecto (NEXUS AI)
- [x] 2026-12-27 — Confirmar tecnologías: Rust, Slint, Windows
- [x] 2026-12-27 — Escribir los requisitos en `README.md`

## Base del repositorio
- [x] Crear `AGENTS.md` en la raíz con reglas y orden
- [x] Crear `README.md`
- [x] Crear `TODO.md`
- [x] Crear `.gitignore`
- [ ] Crear `.env.example` (solo si se necesitan variables de entorno)
- [x] 2026-12-27 — Configurar la identidad de Git local como `Sebitoshi` (cambiar el correo si se quiere usar el real)
- [x] 2026-12-27 — Crear el repositorio remoto en GitHub (`Sebitoshi/nexus-ai`) y agregar `origin`
- [x] 2026-12-27 — Iniciar el repositorio con Git (rama `main`)
- [ ] Instalar Rust en el equipo (no está instalado)
- [ ] Fijar versiones de Rust y Slint en `Cargo.toml` después de la primera compilación

## Diseño de la arquitectura
- [ ] Definir el nodo P2P: descubrimiento de equipos en la LAN y conexión entre nodos
- [x] 2026-12-27 — Definir el modelo de autorización explícita del propietario (`src/resources/`)
- [ ] Definir qué recursos se comparten (CPU, GPU, memoria, disco, modelos)
- [ ] Definir cómo se reparten las tareas de IA entre nodos
- [ ] Definir el formato de mensajes entre nodos

## Desarrollo
- [x] 2026-12-27 — Crear la estructura de carpetas (interfaz, nodo P2P, motor de IA, integración VS Code)
- [x] 2026-12-27 — Crear la aplicación base en Rust con Slint
- [x] 2026-12-27 — Crear un `AGENTS.md` por cada carpeta nueva
- [ ] Compilar y ejecutar la aplicación por primera vez (`cargo run`)

## Pruebas y entrega
- [ ] Agregar la primera prueba de `resources::puede_compartir`
- [ ] (Se agregarán más tareas cuando avance el diseño.)

## Hechas recientemente
- [x] 2026-12-27 — Estructura inicial de documentación (`AGENTS.md`, `README.md`, `TODO.md`)
- [x] 2026-12-27 — Especificación v1.0 registrada
- [x] 2026-12-27 — Base del proyecto en Rust con Slint y guías por carpeta
