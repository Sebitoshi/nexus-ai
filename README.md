<div align="center">

# NEXUS AI

**Red P2P descentralizada en LAN sin Internet para compartir recursos y ejecutar IA distribuida con modelos locales.**

![Rust](https://img.shields.io/badge/Rust-1.101.0_stable-000000?style=flat-square&logo=rust&logoColor=white)
![Slint](https://img.shields.io/badge/UI-Slint_1.19.1-38bdf8?style=flat-square)
![Platform](https://img.shields.io/badge/Windows-10%2F11_x64-0284c7?style=flat-square&logo=windows&logoColor=white)
![Offline](https://img.shields.io/badge/Red-LAN_sin_Internet-34d399?style=flat-square)
![Storage](https://img.shields.io/badge/Persistencia-SQLite-0ea5e9?style=flat-square&logo=sqlite&logoColor=white)
![Protobuf](https://img.shields.io/badge/Mensajes-Protocol_Buffers-64748b?style=flat-square)

<br>

> **Principio fundamental:** ningún dispositivo aporta recursos sin autorización explícita de su propietario.

<br>

<img src="docs/inicio-autorizado.png" alt="NEXUS AI — Pantalla principal con autorización" width="680" />

</div>

---

## Capturas de la aplicación

Todas las capturas fueron tomadas en Windows 11/10 ejecutando la compilación nativa de `nexus-ai.exe`:

| Inicio (sin permiso) | Chat local |
| :---: | :---: |
| ![Inicio sin autorización](docs/inicio.png) | ![Pantalla de Chat](docs/chat.png) |

| Recursos del equipo | Equipos en la LAN |
| :---: | :---: |
| ![Recursos del equipo con hardware real](docs/recursos.png) | ![Equipos en la LAN](docs/equipos.png) |

---

## ¿Qué es NEXUS AI?

NEXUS AI conecta equipos dentro de una misma red local (LAN) **sin depender de Internet ni de la nube**, para:

- Detectar de forma transparente el hardware real del equipo (CPU, RAM, GPU, almacenamiento y modelos locales).
- Permitir que cada propietario **autorice, limite o revoque al instante** qué recursos comparte.
- Descubrir otros nodos de la red local y consultar sus capacidades resumidas (sin exponer rutas privadas).
- Preparar la ejecución distribuida de modelos locales (`llama.cpp`) e integración con **VS Code**.

---

## Estado actual

- **Interfaz nativa (Slint 1.19.1)**: tema oscuro moderno (`global Tema`) con cuatro pantallas: **Inicio**, **Chat**, **Recursos del equipo** y **Equipos en la LAN**. La pantalla principal incluye una tarjeta visible **Conectar VS Code** además de **Chat**.
- **Autorización y persistencia (SQLite)**: consentimiento explícito, historial de autorizaciones, límites configurables y **modos de participación** (`Consumidor`, `Colaborador`, `Híbrido`).
- **Supervisión de hardware real**: detección periódica cada 5 s sin bloquear la interfaz.
- **Red P2P (TCP + UDP)**: descubrimiento por difusión UDP (puerto `47801`), servidor TCP con Protocol Buffers (puerto `47800`) y flujo básico de tareas distribuidas (`PROMPT 4`).
- **IA local y compartida**: inferencia real con `llama.cpp` (Qwen 2.5 GGUF), IA compartida experimental con cliente web móvil, APK Android ARM64 que también puede alojar un modelo local y colaboradores por RPC. El APK incluye una pestaña **LAN** para ver los equipos de la Wi-Fi y mostrarse en la red.
- **VS Code**: extensión `NEXUS AI local` (0.4.0) instalada desde la tarjeta **Conectar VS Code** de la pantalla principal o desde **Chat → Conectar VS Code**; la pestaña tiene modos **Chat** y **Agente**. El agente crea un plan de tareas, pide permiso antes de aplicar cada cambio de archivo y antes de compilar.
- **Pendientes**: transporte `rust-libp2p` / Quinn (QUIC) y validación en equipos físicos separados.

Consulta [`TODO.md`](TODO.md) para las tareas pendientes y [`AGENTS.md`](AGENTS.md) para las reglas del proyecto.

---

## Arquitectura

```mermaid
flowchart LR
    UI["nexus-ui (Slint)"] --> APP["nexus-app (binario nexus-ai)"]
    APP --> RES["nexus-resources (SQLite y límites)"]
    APP --> P2P["nexus-p2p (TCP/UDP + Protobuf)"]
    APP --> PLAT["nexus-platform (trait Plataforma)"]
    RES --> PLAT
    P2P --> LAN[("Otros nodos en la LAN")]
    APP -. pendiente .-> AI["nexus-ai (llama.cpp + Rayon)"]
    APP --> VSC["nexus-vscode (extensión VS Code)"]
```

### Enfoque Windows primero
- La primera versión se compila, ejecuta y prueba solo en **Windows 10/11 de 64 bits** (MSVC).
- Todo el código específico de sistema operativo vive detrás de abstracciones en `crates/nexus-platform` (sin `cfg(windows)` en los módulos centrales).
- El diseño queda preparado para **Linux** y **Android**, sin desarrollarlos ni afirmarlos compatibles todavía.

---

## Tecnologías

| Área | Tecnología | Estado |
|---|---|---|
| Lenguaje y toolchain | Rust 1.101.0 stable (`stable-x86_64-pc-windows-msvc`) | Activo |
| Interfaz de escritorio | Slint 1.19.1 (tema oscuro propio) | Activo |
| Asíncrono y red | Tokio 1.55 (TCP + UDP) | Activo |
| Mensajes | Protocol Buffers (`prost` 0.14.6) | Activo |
| Persistencia | SQLite (`rusqlite` 0.44, `bundled`) | Activo |
| Detección de hardware | `sysinfo` 0.40 + `Win32_VideoController` | Activo |
| Red P2P / transporte | `rust-libp2p` + Quinn (QUIC) | Pendiente |
| Cómputo paralelo local | Rayon | Pendiente |
| Inferencia local | `llama.cpp` | Activo |
| Integración | VS Code | Activo |

---

## Recursos del equipo y límites conservadores

La pantalla **Recursos del equipo** muestra en vivo:

- **CPU**: nombre, núcleos lógicos y físicos (`sysinfo`).
- **RAM**: memoria física total, disponible y en uso (`sysinfo`, sin memoria virtual).
- **GPU**: fabricante, modelo y memoria (`Win32_VideoController`). *Limitación:* `AdapterRAM` es de 32 bits (puede faltar o toparse en 4 GiB) y si PowerShell falla se muestra `No disponible`.
- **Almacenamiento**: unidades, espacio total y libre (`sysinfo`).
- **Modelos locales**: archivos `.gguf`, `.ggml` o `.safetensors` en `%APPDATA%\nexus-ai\modelos` o en las rutas indicadas por `NEXUS_RUTAS_MODELOS` (separadas por `;`). Nunca se envían rutas privadas a otros nodos, solo nombre, formato y tamaño.
- **Supervisión**: hilo en segundo plano cada 5 s con estados `Activa`, `Detenida` o `Con errores`. Si un dato no puede detectarse se muestra `No disponible`, `No soportado` o `Desconocido`.

### Límites configurables

| Control | Campo en SQLite | Valor por defecto | Política conservadora |
|---|---|---:|---|
| CPU (%) | `cpu_porcentaje` | `25` | Nunca más del 50 % de los núcleos lógicos |
| GPU (%) | `gpu_porcentaje` | `0` | Nunca más del 50 % |
| RAM (MiB) | `memoria_mb` | `1024` | Reserva ≥ 1 GiB o 25 % del total; máx. 50 % disponible |
| Almacenamiento (MiB) | `almacenamiento_mb` | `0` | Reserva ≥ 1 GiB o 10 % por unidad; máx. 50 % libre |
| Modelos máximos | `max_modelos` | `0` | Solo se ofrecen los primeros `max_modelos` detectados |

La casilla **Autorizo compartir los recursos de este equipo** guarda el consentimiento en `%APPDATA%\nexus-ai\nexus.db`. Al reabrir la app se recupera; al desmarcarla se revoca de inmediato (detiene el nodo y vacía los recursos autorizados) manteniendo el historial. Si SQLite no abre en disco, se avisa y usa una base en memoria.

---

## Empezar rápido (Windows)

### Requisitos
- **Windows 10/11** de 64 bits
- **Rust 1.101.0 stable** con toolchain MSVC (`stable-x86_64-pc-windows-msvc`) — `winget install Rustlang.Rustup` o <https://rustup.rs>
- **Visual Studio Community 2026** con MSVC 14.52 (carga de trabajo C++)
- **VS Code** (para la integración desde **Chat → Conectar VS Code**)

### Compilar, probar y ejecutar

```bash
# Verificar compilación y tipos
cargo check --workspace --all-targets

# Ejecutar pruebas automáticas (incluye UI headless)
cargo test --workspace

# Revisar formato y lints
cargo fmt --check
cargo clippy --workspace --all-targets

# Abrir la aplicación de escritorio
cargo run -p nexus-app
```

> La versión final está pensada para instalarse y ejecutarse **sin Internet** una vez preparados instaladores, dependencias y modelos locales.

### Descargas de prueba

La última versión de prueba es [`v0.2.0-beta.5`](https://github.com/Sebitoshi/nexus-ai/releases/tag/v0.2.0-beta.5):

- [`Nexus-Android-LAN.apk`](https://github.com/Sebitoshi/nexus-ai/releases/download/v0.2.0-beta.5/Nexus-Android-LAN.apk): app Android ARM64 con pestañas **Chat**, **Dispositivo** y **LAN**; modos Consumidor, Colaborador e Híbrido; catálogo de 4 IA; «Aportar recursos a la red» sin contraseñas ni códigos.
- [`Nexus-Windows-x64.zip`](https://github.com/Sebitoshi/nexus-ai/releases/download/v0.2.0-beta.2/Nexus-Windows-x64.zip): `nexus-ai.exe` con la tarjeta **Conectar VS Code** en la pantalla principal y la carpeta `nexus-runtime` (sigue en la release beta.2). No incluye modelos; se descargan desde **Chat**.

---

## Estructura del workspace

| Ruta | Tipo | Descripción |
|---|---|---|
| [`AGENTS.md`](AGENTS.md) | Doc | Reglas generales, arquitectura y bitácora |
| [`TODO.md`](TODO.md) | Doc | Lista general de tareas |
| [`docs/`](docs/AGENTS.md) | Assets | Capturas reales de la interfaz |
| [`crates/nexus-app/`](crates/nexus-app/AGENTS.md) | Binario `nexus-ai` | Punto de entrada y capa de aplicación |
| [`crates/nexus-ui/`](crates/nexus-ui/AGENTS.md) | Librería `nexus_ui` | Interfaz Slint (`ui/main.slint`) y reglas de diseño |
| [`crates/nexus-resources/`](crates/nexus-resources/AGENTS.md) | Librería `nexus_resources` | Autorizaciones en SQLite, modos y límites |
| [`crates/nexus-platform/`](crates/nexus-platform/AGENTS.md) | Librería `nexus_platform` | Abstracciones por SO y detección real de hardware |
| [`crates/nexus-p2p/`](crates/nexus-p2p/AGENTS.md) | Librería `nexus_p2p` | Nodo P2P TCP/UDP y Protocol Buffers |
| [`crates/nexus-ai/`](crates/nexus-ai/AGENTS.md) | Librería `nexus_ai_engine` | Motor de IA con modelos locales (`llama.cpp`) |
| [`crates/nexus-vscode/`](crates/nexus-vscode/AGENTS.md) | Librería `nexus_vscode` | Extensión e integración con VS Code |

---

## Contribuir

1. Lee [`AGENTS.md`](AGENTS.md) y el `AGENTS.md` de la carpeta que vayas a tocar.
2. Respeta siempre el principio de **autorización explícita del propietario**.
3. Para cambios visuales, sigue las reglas de diseño de [`crates/nexus-ui/AGENTS.md`](crates/nexus-ui/AGENTS.md).
4. Antes de cerrar un cambio de código ejecuta `cargo check`, `cargo test`, `cargo fmt --check` y `cargo clippy` con `--workspace`.
5. Actualiza el `AGENTS.md` correspondiente y sube tu commit.

## IA compartida en Windows y acceso móvil

1. En el PC anfitrión descarga un modelo en **Chat**. En **Recursos** permite CPU, RAM suficiente (prueba 2048 MiB) y al menos un modelo. El modelo activo debe figurar entre los autorizados. Elige Híbrido, autoriza e inicia el nodo.
2. En otro PC de confianza, si quieres repartir capas, autoriza CPU y RAM, elige Colaborador e inicia el nodo. En **Chat → Compartir IA → Aportar CPU y RAM** obtén el código temporal. El colaborador no descarga el GGUF. Entrega el código únicamente al anfitrión de confianza.
3. En el anfitrión abre **Chat → Compartir IA**, pega los códigos separados por coma (hasta cuatro) y pulsa **Alojar modelo**. Puedes dejar el campo vacío. La primera pregunta carga el modelo. Solo se procesa una petición simultánea.
4. En el celular o PC conectado a la misma LAN abre la URL HTTPS indicada. El certificado temporal es autofirmado. Comprueba la huella SHA-256 por un canal de confianza antes de introducir la clave. Si no puedes verificarla, no introduzcas la clave. El puerto del chat es 47802 y el túnel de colaboradores usa 47803.
5. La clave es común a los clientes de esa sesión. Detén el servicio para invalidarla. El navegador mantiene hasta seis turnos de contexto en memoria y pierde el historial al recargar. El anfitrión ve el contenido procesado. Usa solo equipos de confianza.
6. Wikipedia requiere permiso del anfitrión y activación por pregunta. Solo se consulta con la pregunta actual (hasta 250 caracteres). Si no hay resultados o falla la conexión, continúa el modelo local. Los enlaces son fuentes recuperadas, no validación de cada afirmación.

Si falla una inferencia con colaboradores se reintenta en el anfitrión. Reinicia el servicio para reincorporarlos. Si cae el anfitrión, el chat deja de estar disponible. La RAM se comprueba periódicamente, no es una cuota estricta.

### Preparar el servicio auxiliar

Junto al ejecutable de Windows crea la carpeta `nexus-runtime` con `node.exe` de Node 24, `llama-server.exe`, `ggml-rpc-server.exe` y las DLL del [paquete CPU x64 b13735](https://github.com/ggml-org/llama.cpp/releases/download/b13735/llama-b13735-bin-win-cpu-x64.zip). SHA-256 del ZIP probado `00c6c040dd4937e81dd1a0c9960a2e7c26d6b72eb80c0c69d4c42e1f679c21fc`. El anfitrión requiere Git para Windows con OpenSSL en `C:\Program Files\Git\usr\bin\openssl.exe`. La carpeta generada en target no se versiona.

## Usar IA de otro nodo sin Internet · beta 4

1. Conecta ambos equipos a la misma LAN privada. Para consumir una IA, abre Ver equipos en Windows o LAN en Android. Deja desmarcado el permiso para compartir recursos. Solo el PC que aloja el modelo o aporta procesamiento debe iniciar su nodo. El descubrimiento usa UDP 47801 y el chat HTTPS usa TCP 47802. Las redes de invitados pueden aislar los equipos.
2. En el equipo que tiene el modelo, autoriza el alojamiento. En Windows elige Híbrido, habilita CPU, RAM y modelo, inicia el nodo y abre Chat → Compartir IA → Alojar modelo. En Android elige un GGUF en Dispositivo, autoriza y pulsa Alojar IA en el celular. Mantén NEXUS en primer plano.
3. En el otro equipo abre Ver equipos en Windows o LAN en Android y pulsa Usar IA en el equipo que anuncia el modelo. El listado es informativo y no verifica la identidad.
4. Compara el código mostrado en ambas pantallas. Solo si coincide, acepta la solicitud en el anfitrión antes de un minuto. El acceso permite consultar el modelo que aloje ese equipo, incluso si cambia. No habilita el uso de CPU o RAM del cliente. Al volver a elegirlo, se reutiliza el permiso mientras se conserven las credenciales y el certificado.
5. Para retirar todos los permisos de chat guardados pulsa Revocar accesos vinculados. Para invalidar también la clave manual de la web, detén el alojamiento. La clave del navegador se mantiene como opción avanzada. Los colaboradores de cómputo siguen usando su propio código.

Solo el anfitrión necesita el modelo. Cada cliente conserva su propio contexto, pero el anfitrión procesa las preguntas y el contexto enviado. Usa solo equipos de confianza. En Windows protege el directorio privado nexus-ai/lan de LocalAppData. Reinstalar Android, borrar datos o renovar el certificado puede requerir una nueva aprobación. Si se apaga el anfitrión, elige otro nodo activo. No hay migración automática del chat.

## NEXUS para Android ARM64

El APK de prueba con anuncio en la red está en `target/Nexus-Android-LAN.apk`. Requiere Android 9 o superior con sistema de 64 bits. La interfaz Java usa JNI para ejecutar la política de recursos y el servidor GGML desde Rust. Incluye las bibliotecas CPU y RPC de llama.cpp b13735 y el motor `llama-server` ARM64. No contiene modelos: permite elegir un GGUF del teléfono o descargar Qwen 2.5 0.5B (~491 MB) bajo petición, verificando su SHA-256; solo la descarga necesita Internet. El alojamiento local y la descarga aún no se han probado en un teléfono físico.

- **Alojar IA en el celular**. En la pestaña **Dispositivo**, elige un GGUF o descarga el modelo, marca la autorización explícita de CPU y RAM y pulsa **Alojar IA en el celular**. La app mantiene `llama-server` en primer plano, muestra la URL HTTPS, la clave y la huella SHA-256, y atiende el chat y las peticiones de otros equipos de la misma Wi-Fi. Mientras está activa, la pestaña **Chat** usa el modelo del teléfono aunque no haya Wi-Fi. Al salir de la app se detiene el motor y se invalida la clave. Deja al menos 700 MB libres. El teléfono también sirve la página móvil HTTPS en el puerto 47802.
- **Chat tipo ChatGPT**. La pestaña **Chat** de la app y `crates/nexus-ui/ui/movil.html` usan tema oscuro, bienvenida con sugerencias, burbujas de usuario a la derecha, respuestas con avatar, compositor redondeado y botón **Nuevo chat**. El historial de la app conserva seis turnos en memoria.
- **Ver la LAN desde el celular**. La pestaña **LAN** escucha los anuncios UDP del puerto 47801 y muestra los equipos de la misma Wi-Fi con nombre, dirección y estado (`Activo`/`Inactivo`). La casilla **Mostrar mi celular en la red privada** está en esa misma pestaña y anuncia el teléfono cada 2 s. El PC aparece cuando tiene el nodo iniciado y la autorización marcada.

> Si en `target/` también existe `Nexus-Android.apk`, es una compilación anterior sin la casilla **Mostrar mi celular en la red privada** ni la pestaña **LAN**. Instala `Nexus-Android-LAN.apk`.

- **Ver el celular en el PC**. Conecta PC y celular a la misma Wi-Fi privada. En el PC marca **Autorizo compartir los recursos de este equipo**, pulsa **Iniciar nodo** y abre **Ver equipos**. En el celular instala `Nexus-Android-LAN.apk`, abre la pestaña **LAN**, escribe la IP del PC (por ejemplo `192.168.18.30`) en **IP del PC** dentro de **Dispositivo** y marca **Mostrar mi celular en la red privada**. El celular se anuncia cada 2 s por UDP al puerto 47801; si la difusión no llega, la app envía el anuncio directamente a la IP escrita. Debe aparecer como `Android xxxx`. Mantén la pantalla del celular activa: al salir se desactiva la visibilidad. El botón **Iniciar nodo** solo se habilita tras marcar la autorización.

- **Usar el chat con el PC**. En el PC activa el modelo y pulsa **Alojar modelo** desde **Chat → Compartir IA** con los permisos de Recursos. En el teléfono introduce la IP privada, huella SHA-256 y clave del PC. El historial en memoria conserva seis turnos como contexto. La búsqueda Bing solo se solicita si ambos la permiten.
- **Aportar CPU y RAM**. Antes de alojar la sesión, en la parte inferior de la app Android selecciona 256, 512 o 1024 MiB y autoriza el cálculo. Pulsa Aportar recursos y pasa el código completo por un canal privado al anfitrión. Pégalo en el campo de colaboradores y pulsa Alojar modelo. No compartas el código con terceros. Se necesita una Wi-Fi privada sin aislamiento entre clientes.
- El proceso de cálculo utiliza uno o dos hilos y vigila la memoria PSS cada segundo. El límite es supervisado y puede superarse antes de la siguiente medición. Salir de la pantalla detiene la colaboración. El teléfono puede chatear o colaborar en primer plano, no ambas cosas a la vez. No hay conmutación automática si se apaga el PC.

## VS Code con IA de NEXUS

En la app del PC pulsa la tarjeta **Conectar VS Code** de la pantalla principal (o abre **Chat** y pulsa **Conectar VS Code**). Instala la extensión `NEXUS AI local` 0.4.0 (embute una copia de `nexus-ai.exe`), abre VS Code y muestra **NEXUS AI** en la barra inferior (o **NEXUS sin modelo** si no hay `seleccion.txt` en `%APPDATA%\nexus-ai\modelos`). Al pulsarla se abre la pestaña **NEXUS AI** en el área de editores, con bienvenida, sugerencias, historial de la conversación en memoria, botón **Nuevo chat** y compositor fijo. Cada mensaje adjunta hasta 2500 caracteres de la selección del editor y se ejecuta con el modelo activado en la app (la extensión envía pregunta, últimos turnos y contexto a `nexus-ai.exe --consulta`). El comando **NEXUS AI: Preguntar sobre la selección** de la paleta pide la pregunta, captura la selección actual y la envía en esa pestaña. Si tu perfil habitual no permite instalar extensiones, se abre VS Code con un perfil aislado de NEXUS.

Compilación de prueba en Windows con PowerShell 7 y LLVM. El script `android/build.ps1` recibe la carpeta temporal de herramientas. Requiere el JDK 17 extraído en jdk-17*, ECJ 3.38.0 como ecj.jar, Build Tools 35.0.1 en android-15, android.jar en android-35, rust-std-1.101.0-aarch64-linux-android extraído y el archivo oficial llama-b13735-bin-android-arm64.tar.gz extraído en llama-b13735. La clave de firma de prueba cambia al recompilar. Una firma distinta impide actualizar directamente una instalación anterior.
