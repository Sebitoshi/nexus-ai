# AGENTS.md — carpeta crates/nexus-ai/

## Propósito
Paquete del motor de IA distribuida con modelos locales: carga de modelos y reparto de tareas entre nodos. El paquete se llama `nexus-ai` y la librería `nexus_ai_engine`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-ai`, librería `nexus_ai_engine`. Dependencia opcional `llama-cpp-2` detrás del feature `llama`. | 2026-12-27 |
| `src/lib.rs` | Hecho | Trait `MotorIA`, `MotorTexto` (echo, contar, mayúsculas, etc.) y `ejecutar`. Con feature `llama`: `MotorLlamaCpp` que carga un GGUF y genera texto. | 2026-12-27 |

## Decisiones
- 2027-01-01 — `MotorIA::ultimos_tokens()` devuelve `(entrada, salida)` del último mensaje; `MotorLlamaCpp` guarda los tokens del prompt y los generados. Los motores que no cuentan tokens devuelven `None`.
- 2026-12-27 — Los modelos son locales; no se usa ningún servicio en la nube.
- 2026-12-27 — Inferencia con llama.cpp detrás del feature `llama` (dependencia opcional).
- 2026-12-27 — Cómputo paralelo local con Rayon.
- 2026-12-27 — Sin dependencias de Windows en este paquete. Si necesita datos del sistema, los pide por las abstracciones de `nexus-platform`.
- 2026-12-27 — El nombre de librería `nexus_ai_engine` evita confusión con el binario `nexus-ai`.
- 2026-12-27 — LLVM/libclang y CMake instalados en Windows para compilar llama.cpp con MSVC.

- 2026-12-27 — src/lib.rs — Muestreo con penalización de repetición y conteo de tokens generados. Se quita una conversión innecesaria a `i32` para dejar `cargo clippy` sin avisos.

- 2027-01-01 — `MotorLlamaCpp::ejecutar` ajusta el contexto de llama.cpp al tamaño necesario (entrada + tokens a generar + margen, redondeado a 256, mínimo 2048 y máximo 8192 tokens, sin superar el contexto de entrenamiento del modelo) y fija `n_batch` igual al contexto. Antes usaba el valor por defecto de 512 tokens, que hacía fallar el agente de VS Code con «Mensaje demasiado largo para el contexto del modelo». Si la entrada no cabe en el máximo, devuelve el error con el número de tokens. Comprobado con `--consulta` real usando ~2800 tokens de entrada y 700 tokens de salida.

## Pendientes
- [ ] Definir cómo se reparten las tareas entre nodos autorizados.
- [ ] Registrar el uso de CPU, GPU y memoria de cada tarea.
- [x] Verificar la compilación de llama.cpp con MSVC en Windows.