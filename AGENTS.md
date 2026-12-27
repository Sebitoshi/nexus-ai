# AGENTS.md — Guía general del proyecto

Este archivo es la fuente de verdad para cualquier agente o persona que trabaje en este proyecto.
Léelo antes de tocar cualquier archivo. Cada carpeta tiene su propio `AGENTS.md` con el detalle de sus avances.

## 1. Datos generales

| Campo | Valor |
|---|---|
| Nombre del proyecto | NEXUS AI |
| Descripción | Red P2P descentralizada en una red local (LAN) sin Internet. Comparte recursos entre equipos y ejecuta IA distribuida con modelos locales. Se integra con VS Code. |
| Versión de la especificación | 1.0 |
| Estado | Inicio — proyecto vacío, especificación definida |
| Fecha de inicio | 2026-12-27 |
| Sistema | Windows (terminal en Git Bash) |
| Repositorio remoto | `https://github.com/Sebitoshi/nexus-ai.git` |
| Ruta local | `C:\Users\Areiza\.config\freebuff-desktop\local-projects\802d0bfd-465e-460e-b620-f01fc03a3625` |
| Idioma de trabajo | Español |
| Lenguaje principal | Rust |
| Interfaz | Slint |
| Plataformas | Windows |
| Arquitectura | P2P descentralizada |
| Inteligencia | Modelos locales |
| Red | LAN sin Internet |
| Integración | VS Code |

### Principio fundamental
> Ningún dispositivo aporta recursos sin autorización explícita de su propietario.

## 2. Reglas del proyecto

### Código y archivos
- Edita archivos existentes antes de crear nuevos.
- Usa las convenciones y librerías que ya existan en el proyecto. No agregues librerías nuevas sin avisar.
- No hagas más de lo que se pidió. Si algo extra sirve, ofrécelo como paso siguiente, no lo agregues.
- No borres ni sobrescribas trabajo previo sin confirmarlo.

### Seguridad y entorno
- La autorización del propietario es obligatoria: un dispositivo no aporta recursos (CPU, GPU, memoria, disco, modelos) sin permiso explícito de su dueño. Cualquier función nueva debe respetar este principio.
- No ejecutes acciones difíciles de deshacer (`git push`, `git reset`, despliegues) sin que el usuario lo pida.
- No escribas credenciales en el código ni en los commits. Usa un archivo `.env` y documenta las variables en `.env.example`.
- Trabaja dentro de la carpeta del proyecto. No leas archivos fuera de ella sin indicación.
- Archivos temporales van en la carpeta temporal del sistema, no en el proyecto.

### Git
- Rama principal: `main`. Remoto: `origin` = `https://github.com/Sebitoshi/nexus-ai.git`.
- Después de cada cambio, haz un commit con un mensaje claro que diga qué cambió y por qué, y luego `git push` a `origin main`.
- Un commit por bloque de cambios relacionados (un commit por pedido), no uno por archivo.
- Hacen falta nombre y correo de Git configurados para poder hacer commit.
- Si el `push` falla, avisa al usuario y no ocultes el error.
- No subas secretos ni la carpeta `.freebuff/` (ya está en `.gitignore`).
- Antes de hacer commit, revisa `git status` para no incluir archivos no deseados.

### Comunicación
- Responde en español, corto y directo.
- Di lo que hiciste, lo que comprobaste y lo que no pudiste comprobar.
- Si falta un dato que no puedes encontrar, pregunta. Si puedes elegir algo razonable, elígelo, dilo y sigue.

## 3. Orden del proyecto y memoria de avances

### Regla principal
> Después de cada cambio, actualiza el `AGENTS.md` de la carpeta donde trabajaste y, si cambia el plan general, este archivo.

### Formato de cada `AGENTS.md` de carpeta
Cada carpeta del proyecto lleva su propio `AGENTS.md` con esta estructura:

```markdown
# AGENTS.md — carpeta <ruta>

## Propósito
Para qué existe esta carpeta y qué responsabilidad tiene.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `ejemplo.ext` | Hecho / En curso / Pendiente | Descripción corta | 2026-12-27 |

## Decisiones
- Fecha — Decisión tomada y por qué.

## Pendientes
- [ ] Tarea pendiente de esta carpeta.
```

### Reglas de mantenimiento
- Un `AGENTS.md` por carpeta, no uno por archivo. Los archivos se listan en la tabla de esa carpeta.
- Si nace una carpeta nueva, crea su `AGENTS.md` en el mismo paso.
- Si renombras o borras un archivo, actualiza la tabla de esa carpeta.
- Si terminas una tarea, quita el `[ ]` o márcala como `[x]` y anota la fecha.
- No uses este archivo para notas largas; las decisiones van en la sección "Decisiones" de la carpeta que corresponde.
- La carpeta interna `.freebuff/` es del programa y no se documenta.

## 4. Mapa de carpetas

| Carpeta | Para qué es | Su guía |
|---|---|---|
| raíz | Documentación y configuración general del proyecto | `AGENTS.md` (este archivo) |
| `src/` | Código fuente en Rust. Punto de entrada en `src/main.rs` | `src/AGENTS.md` |
| `src/app/` | Capa de aplicación: une interfaz, nodo y motor de IA | `src/app/AGENTS.md` |
| `src/ui/` | Interfaz de usuario con Slint (`main.slint`) | `src/ui/AGENTS.md` |
| `src/p2p/` | Nodo P2P para la LAN | `src/p2p/AGENTS.md` |
| `src/ai/` | Motor de IA con modelos locales | `src/ai/AGENTS.md` |
| `src/resources/` | Recursos compartidos y autorización del propietario | `src/resources/AGENTS.md` |
| `src/vscode/` | Integración con VS Code | `src/vscode/AGENTS.md` |
| `.freebuff/` | Configuración del programa. No tocar. | — |

### Archivos de la raíz
| Archivo | Para qué es |
|---|---|
| `AGENTS.md` | Este archivo: datos generales, reglas y orden |
| `README.md` | Presentación, especificación y uso |
| `TODO.md` | Lista general de tareas |
| `Cargo.toml` | Manifiesto de Rust: nombre, versión y dependencias (`slint`) |
| `build.rs` | Compila `src/ui/main.slint` antes de construir |
| `.gitignore` | Excluye `target/`, `.env` y `.freebuff/` |

## 5. Bitácora general

- **2026-12-27** — Se crea `AGENTS.md` de la raíz con datos generales, reglas y el sistema de guías por carpeta. El proyecto todavía no tiene código.
- **2026-12-27** — Se crean `README.md` (presentación y uso) y `TODO.md` (tareas generales) con estructura básica.
- **2026-12-27** — Se registra la especificación v1.0 de NEXUS AI: Rust, Slint, Windows, P2P descentralizada, modelos locales, LAN sin Internet, integración con VS Code.
- **2026-12-27** — Se crea la base del proyecto: `Cargo.toml`, `build.rs`, `.gitignore`, módulos en `src/` (`app`, `ui`, `p2p`, `ai`, `resources`, `vscode`), ventana `src/ui/main.slint` y un `AGENTS.md` por carpeta. Rust no está instalado en el equipo, así que no se pudo compilar.
- **2026-12-27** — Se inicia el repositorio Git en la rama `main` y se hace el primer commit con la documentación y la base del proyecto.
- **2026-12-27** — Se agrega la regla de Git en `AGENTS.md`: un commit por cada bloque de cambios y `git push` solo si el usuario lo pide.
- **2026-12-27** — Se conecta el remoto `origin` (GitHub) y se sube la rama `main`. Desde ahora cada cambio se confirma y se sube.

## 6. Cómo se pide un cambio (para quien trabaja aquí)

1. Leer este archivo y el `AGENTS.md` de la carpeta afectada.
2. Revisar los archivos que se van a tocar.
3. Hacer el cambio más pequeño que cumpla el pedido.
4. Comprobar lo mínimo necesario (compilar, ejecutar la prueba que cubre el cambio o revisar el texto).
5. Actualizar el `AGENTS.md` de la carpeta y este archivo si cambió el plan general.
6. Informar qué se hizo y qué no se pudo comprobar.
