# AGENTS.md — carpeta src/resources/

## Propósito
Recursos compartidos y autorización explícita del propietario.
Principio fundamental: ningún dispositivo aporta recursos sin autorización explícita.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `mod.rs` | Hecho | `puede_compartir(permiso_explicito)`: devuelve `true` solo con permiso explícito. | 2026-12-27 |

## Decisiones
- 2026-12-27 — La autorización se controla en un solo lugar para que ningún módulo la pueda saltar.
- 2026-12-27 — Los datos de autorización y de recursos se guardan en SQLite.
- 2026-12-27 — Sin dependencias de Windows en este módulo; el acceso al sistema va por abstracciones.

## Pendientes
- [ ] Guardar la autorización con su fecha y alcance en SQLite.
- [ ] Definir las tablas de SQLite para autorización y recursos.
- [ ] Poder retirar la autorización en cualquier momento.
- [ ] Definir qué recursos se pueden compartir: CPU, GPU, memoria, disco, modelos.
