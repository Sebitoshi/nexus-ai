# NEXUS AI

Red P2P descentralizada en una red local (LAN) sin Internet. Comparte recursos entre equipos y ejecuta IA distribuida con modelos locales. Se integra con VS Code.

**Principio fundamental:** ningún dispositivo aporta recursos sin autorización explícita de su propietario.

## Especificación (v1.0)
| Campo | Valor |
|---|---|
| Lenguaje principal | Rust |
| Interfaz | Slint |
| Plataformas | Windows |
| Arquitectura | P2P descentralizada |
| Inteligencia | Modelos locales |
| Red | LAN sin Internet |
| Objetivo | Compartir recursos y ejecutar IA distribuida |
| Integración | VS Code |

## Estado
Inicio — especificación definida, proyecto en construcción. Ver `TODO.md` para las tareas y `AGENTS.md` para las reglas.

## Requisitos
- Windows
- Rust (versión pendiente de fijar)
- Slint (versión pendiente de fijar)
- VS Code (para la integración)

## Instalación
```bash
# (Pendiente: comandos para compilar el proyecto)
```

## Uso
```bash
# (Pendiente: comando para ejecutar la aplicación)
```

## Estructura del proyecto
| Carpeta / archivo | Para qué es |
|---|---|
| `AGENTS.md` | Reglas generales y guía de orden del proyecto |
| `README.md` | Este archivo |
| `TODO.md` | Lista de tareas pendientes |
| `Cargo.toml` | Manifiesto de Rust |
| `build.rs` | Compila la interfaz Slint |
| `src/main.rs` | Punto de entrada de la aplicación |
| `src/app/` | Capa de aplicación |
| `src/ui/` | Interfaz Slint (`main.slint`) |
| `src/p2p/` | Nodo P2P para la LAN |
| `src/ai/` | Motor de IA con modelos locales |
| `src/resources/` | Recursos compartidos y autorización |
| `src/vscode/` | Integración con VS Code |

Cada carpeta del proyecto tiene su propio `AGENTS.md` con el detalle de sus avances.

## Contribuir
Lee `AGENTS.md` antes de cambiar algo. Respeta el principio fundamental de autorización explícita. Después de cada cambio, actualiza el `AGENTS.md` de la carpeta donde trabajaste.
