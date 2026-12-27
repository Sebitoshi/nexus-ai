# AGENTS.md — carpeta crates/

## Propósito
Paquetes del workspace de Cargo. El manifiesto raíz define los miembros, la versión y las dependencias compartidas (`slint`, `slint-build` y las rutas entre paquetes que ya se usan). Las rutas de los paquetes sin conectar se agregan cuando se usen.

## Paquetes
| Paquete | Tipo | Estado | Qué hace | Su guía |
|---|---|---|---|---|
| `nexus-app` | Binario `nexus-ai` | Hecho | Punto de entrada y capa de aplicación | `nexus-app/AGENTS.md` |
| `nexus-ui` | Librería `nexus_ui` | Hecho | Ventana Slint (`ui/main.slint`) | `nexus-ui/AGENTS.md` |
| `nexus-resources` | Librería `nexus_resources` | Hecho | Autorización explícita del propietario y pruebas | `nexus-resources/AGENTS.md` |
| `nexus-p2p` | Librería `nexus_p2p` | Pendiente | Nodo P2P para la LAN | `nexus-p2p/AGENTS.md` |
| `nexus-ai` | Librería `nexus_ai_engine` | Pendiente | Motor de IA con modelos locales | `nexus-ai/AGENTS.md` |
| `nexus-vscode` | Librería `nexus_vscode` | Pendiente | Integración con VS Code | `nexus-vscode/AGENTS.md` |

## Decisiones
- 2026-12-27 — Reorganización en Cargo Workspaces con `resolver = "3"`, versión y edición compartidas (`0.1.0`, 2021).
- 2026-12-27 — El binario se llama `nexus-ai` y lo genera el paquete `nexus-app`. El motor se llama `nexus-ai` como paquete y `nexus_ai_engine` como librería para no confundirlos.
- 2026-12-27 — Los módulos centrales (`nexus-p2p`, `nexus-ai`, `nexus-resources`) no dependen de Windows ni de Slint.
- 2026-12-27 — `nexus-app` solo declara las dependencias que usa (`slint`, `nexus-ui`, `nexus-resources`). Las demás se agregan cuando se conecten.
- 2026-12-27 — Comandos del workspace: `cargo check --workspace`, `cargo test --workspace`, `cargo fmt --check`, `cargo clippy --workspace`.

## Pendientes
- [ ] Conectar `nexus-p2p`, `nexus-ai` y `nexus-vscode` a `nexus-app`.
- [ ] Crear el módulo de plataforma con abstracciones para Windows, Linux y Android.
