# AGENTS.md — carpeta crates/nexus-platform/

## Propósito
Paquete de abstracciones del sistema operativo (`Plataforma`) y detección real de hardware (CPU, RAM física, almacenamiento, GPU y modelos locales). Los paquetes centrales no llevan código de Windows: piden estos datos por este paquete. Solo Windows está implementado; Linux y Android quedan reservados.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Paquete `nexus-platform`, librería `nexus_platform`. Depende de `sysinfo` 0.40 (features `system` y `disk`). | 2026-12-27 |
| `src/lib.rs` | Hecho | Trait `Plataforma` (`sistema`, `nombre_equipo`, `directorio_datos`, `detectar_hardware`), `Sistema`, `plataforma_actual()`, `nombre_equipo()`, `directorio_datos()`, `detectar_hardware()` y `detectar_hardware_con(config)`. 6 pruebas. | 2026-12-27 |
| `src/hardware.rs` | Hecho | Tipos de detección: `Detectado<T>` (`Disponible`, `NoSoportado`, `NoDisponible`, `Desconocido`), `EstadoDeteccion`, `CpuInfo`, `MemoriaInfo`, `UnidadInfo`, `GpuInfo`, `ModeloLocal`, `Hardware`, `ConfiguracionHardware` y `detectar_modelos()`. 3 pruebas. | 2026-12-27 |
| `src/windows.rs` | Hecho | Implementación de Windows: CPU y RAM con `sysinfo`, unidades con `sysinfo`, GPU con `Win32_VideoController` vía PowerShell/CIM (en caché) y modelos con `detectar_modelos`. 5 pruebas con hardware real. | 2026-12-27 |
| `src/desconocido.rs` | Hecho | Implementación de reserva: datos de entorno y hardware `NoSoportado`. | 2026-12-27 |
| src/red.cjs y src/red.test.cjs | Hecho | En modo automático se omite el aviso interactivo antes de READY y se espera el envío del error antes de salir. | 2027-01-01 |

## Decisiones

- 2027-01-01 — src/red.cjs y src/red.test.cjs: aviso único tras HTTP 202, prueba de rechazo y diagnóstico de conexión.

- 2027-01-01 — src/red.cjs y src/red.test.cjs: permiso por sesión, nueva solicitud por toque y aviso en Windows. El agente automático no solicita permiso ni puede recuperar un acceso revocado.
- 2027-01-01 — Conexión remota robusta: `discoverPin` reintenta el saludo TLS ante ECONNRESET/ECONNREFUSED/EPIPE y `/pair` reintenta cortes transitorios; las sesiones remotas (`connectPeer`/`connectKey`) exponen `release()` que llama a `POST /stop` al cerrar la entrada estándar, para apagar la IA del celular al desconectar. Prueba Node `--pair` pasa.
- 2027-01-01 — `connectPeer` avisa en el PC «Solicitud enviada. Acepta en el celular el aviso «Solicitud de conexión» (código …)» y el error de conexión remota recuerda activar «Alojar IA en el celular», mantener NEXUS abierto y aceptar en el celular. Prueba Node `--pair` pasa.
- 2027-01-01 — `OpcionesRed.agente_auto` pasa `NX_REMOTE_AUTO=1` a `red.cjs`: `connectPeer(host, port, notify, auto)` no pide `/pair` si no hay token guardado y falla rápido si el permiso está pendiente o retirado. Así las consultas automáticas de agentes no abren solicitudes en el otro equipo. `red.test.cjs --pair` cubre el rechazo sin token y la reconexión automática.
- 2027-01-01 — `red.cjs` añade `connectKey(host, port, huella, clave)`: fija la huella SHA-256 indicada por el usuario y consulta `/modelos` y `/chat` con `Authorization: Bearer clave`; `remoteRequest` acepta un parámetro `method` (por defecto POST) para poder hacer GET. `NX_REMOTE_KEY` y `NX_REMOTE_PIN` se pasan desde `windows.rs` con `OpcionesRed { clave, huella }`.
- 2027-01-01 — `Plataforma::elegir_carpeta()` abre `FolderBrowserDialog` con PowerShell (`-STA`) en Windows y devuelve la carpeta elegida o `None`; las demás plataformas devuelven `None`.
- 2027-01-01 — `MetricasEquipo` (CPU, GPU, RAM y RPM) con `Plataforma::metricas_equipo()`: CPU/RAM con un `System` de sysinfo reutilizado; GPU con un proceso PowerShell oculto que consulta `Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine` cada 2 s y termina al morir el proceso padre; ventilador siempre `None` (Windows no da RPM sin controladores extra). Todo dato ausente queda en `None`.
- 2026-12-27 — Sin datos inventados: si algo no se detecta vuelve con estado explícito (`NoSoportado`, `NoDisponible` o `Desconocido`).
- 2026-12-27 — **CPU**: `sysinfo` da nombre comercial, núcleos lógicos y (si el sistema lo informa) núcleos físicos. Se detecta una vez y se guarda en caché porque no cambia mientras corre la app.
- 2026-12-27 — **RAM**: `sysinfo` da total, disponible y usada en bytes. Es memoria física; no incluye memoria virtual ni archivo de paginación. Se refresca en cada detección.
- 2026-12-27 — **Almacenamiento**: `sysinfo` lista las unidades montadas con nombre, punto de montaje, sistema de archivos, total, disponible y si son removibles. Se refresca en cada detección.
- 2026-12-27 — **GPU**: `Win32_VideoController` (nombre, fabricante `AdapterCompatibility`, memoria `AdapterRAM`) mediante PowerShell con `CREATE_NO_WINDOW`. Límite conocido: `AdapterRAM` es de 32 bits, puede venir vacío o toparse en 4 GiB; si PowerShell falla o no devuelve adaptadores, el resultado es `NoDisponible`. Se detecta una vez y se guarda en caché.
- 2026-12-27 — **Modelos locales**: se buscan archivos con extensiones configurables (`gguf`, `ggml`, `safetensors` por defecto) en carpetas configurables (`ConfiguracionHardware`). Por defecto se usa la variable de entorno `NEXUS_RUTAS_MODELOS` (rutas separadas por `;`) o `<directorio_datos>/modelos`. Se recorre un máximo de 2 niveles y se listan hasta 256 modelos. `ModeloLocal` solo guarda nombre de archivo, formato y tamaño (sin ruta). Si ninguna carpeta existe: `NoDisponible`.
- 2026-12-27 — Verificado en Windows el 2026-12-27: 13 pruebas pasan (incluidas CPU, memoria, almacenamiento y GPU con datos reales del equipo). En la ventana real se vio: AMD Ryzen 5 5600GT (12 lógicos, 6 físicos), 15.4 GiB de RAM, AMD Radeon(TM) Graphics (512 MiB) y 1 unidad de 301.4 GiB.

- 2026-12-27 — Plataforma expone descarga HTTPS y SHA-256. Windows usa curl.exe y certutil.exe en segundo plano, sin ventanas adicionales.

- 2026-12-27 — src/lib.rs, src/windows.rs, src/red.cjs y src/red.test.cjs — Servicio HTTPS Node 24, TLS-PSK para RPC, reintento local y Wikipedia opcional. Prueba real en loopback con un GGUF pequeño.

- 2026-12-27 — src/red.cjs, src/lib.rs y src/windows.rs — Búsquedas opcionales por Bing RSS, Wikipedia en el navegador y tokens de llama-server.

- 2026-12-27 — src/lib.rs, src/windows.rs y src/vscode.ps1 — Instala el VSIX integrado, comprueba versión y abre Code con perfil alternativo si falla el habitual.

- 2026-12-27 — src/red.cjs — Al servir `movil.html`, la fila web se oculta por su `id="web-row"` cuando `NX_WEB` no es `1`; el HTML renovado conserva esa etiqueta. El anfitrión Android aplica el mismo ocultamiento porque no ofrece búsqueda web.

- 2026-12-27 — Por petición expresa se agrega android/AGENTS.md, APK ARM64 experimental y conexión desde src/red.cjs mediante TLS con huella y clave efímera. APK firmado y protocolo probado en loopback, pendiente dispositivo físico.

- 2026-12-30 — src/lib.rs, src/windows.rs, src/red.cjs y src/red.test.cjs · Cliente LAN, certificado local persistente, comprobación de identidad antes de enviar credenciales y autorización por dispositivo. Ejecutar red.test.cjs --pair con NX_OPENSSL.

## Pendientes
- [ ] Implementar y verificar Linux y Android (reservados).
- [ ] Mejorar la memoria de GPU en Windows (por ejemplo con DXGI) porque `AdapterRAM` se limita a 4 GiB.
- [ ] Detectar cambios de GPU sin reiniciar (hoy está en caché).
