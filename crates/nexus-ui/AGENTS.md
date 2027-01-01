# AGENTS.md — carpeta crates/nexus-ui/

## Propósito
Paquete de interfaz de usuario con Slint. La ventana `MainWindow` está en `ui/main.slint` y se compila con `build.rs`. Expone la ventana a la aplicación como librería `nexus_ui`.

## Archivos y avances
| Archivo | Estado | Qué hace / qué avance tiene | Última actualización |
|---|---|---|---|
| `Cargo.toml` | Hecho | Depende de `slint` y de `slint-build` para compilar. | 2026-12-27 |
| `build.rs` | Hecho | Compila `ui/main.slint` con `with_debug_info(true)` (necesario para las pruebas de Slint) y avisa a Cargo cuando cambia. | 2026-12-27 |
| `src/lib.rs` | Hecho | Incluye el código generado por Slint (`slint::include_modules!()`) y el HTML móvil como `MOVIL`. | 2026-12-27 |
| `ui/movil.html` | Hecho | Cliente móvil adaptable servido por el anfitrión (PC o Android): tema oscuro tipo ChatGPT, bienvenida y sugerencias, burbujas, compositor redondeado, ajustes de clave/modelo, historial de seis turnos y opción web solo si el anfitrión la habilita. Conserva `<label id="web-row" ...>` para que el anfitrión la oculte.  Tema claro y oscuro en Slint y web, mapa de hasta seis equipos, selección, tamaño y prueba TCP. | 2027-01-01 |
| `ui/main.slint` | Hecho | Ventana `MainWindow` moderna en tema oscuro (`global Tema`, `preferred` 760×760, `min` 620×600) con cabecera fija de marca/estado en vivo y cuatro pantallas con `ScrollView`: principal (tarjeta hero del nodo local, bloque destacado de consentimiento, acciones "Iniciar nodo"/"Detener nodo", indicadores rápidos y tarjetas de navegación a "Chat", "Conectar VS Code", "Recursos del equipo" y "Ver equipos"), "Chat" (estado vacío guiado, burbujas diferenciadas para usuario y avisos del motor local, barra inferior fija con `LineEdit` y "Enviar"), "Equipos en la LAN" (estado vacío guiado, tarjetas con icono y badge) y "Recursos del equipo" (hardware detectado, compartición, límites editables con `SpinBox` y barra inferior fija "Guardar límites" con feedback éxito/error). Pantalla "Actualizaciones" de escritorio con versión instalada, estado y búsqueda firmada. Tema claro y oscuro en Slint y web, mapa de hasta seis equipos, selección, tamaño y prueba TCP. | 2027-01-01 |
| ui/main.slint | Hecho | Navegación persistente con iconos, paleta azul y resumen de agentes con acciones de recuperación. | 2027-01-01 |

## Reglas de diseño (Sistema visual)
- **Paleta y tema oscuro (`global Tema`)**: prohibido escribir colores sueltos fuera de `Tema` o usar negro puro (`#000000`). Usar capas slate oscuras (`fondo: #0b0f17`, `cabecera: #0f1522`, `superficie: #121826`, `superficie_alt: #182132`, `superficie_hover: #1e293b`), bordes sutiles de `1px` (`#243044`), acento cyan (`#38bdf8`), primario (`#0284c7`), éxito (`#34d399`), aviso (`#fbbf24`) y peligro (`#f87171`). Activar `Palette.color-scheme = ColorScheme.dark;` en `init`.
- **Tipografía y jerarquía**: escala fija (`20–22px` nombre de nodo, `18px` título de pantalla, `14–16px` títulos de tarjeta/indicadores, `13px` cuerpo/botones, `12px` etiquetas/valores, `11px` eyebrows/badges en mayúsculas con `letter-spacing`). Mantener alto contraste (`#f1f5f9` principal, `#94a3b8` secundario).
- **Espaciado y forma**: múltiplos de `4px`/`8px` (`4, 8, 12, 16, 20px`); radios coherentes (`8px` controles, `12px` tarjetas, `16px` tarjeta hero, `999px` píldoras).
- **Componentes reutilizables**: usar `Tarjeta`, `InsigniaEstado`, `BotonPrimario`, `BotonSecundario`, `BotonPeligro`, `TarjetaNavegacion`, `IconoChat`, `IconoVscode`, `IconoCpu`, `IconoRed`, `FilaRecurso`, `FilaLimite` y `EtiquetaSeccion`. Evitar pantallas sin estilo basadas solo en `VerticalBox`.
- **Layout responsivo y desplazamiento**: definir `preferred-width/height` y `min-width/height` (nunca `width/height` junto con `min-*` en `Window`). Las píldoras llevan `horizontal-stretch: 0` y `width: contenido.preferred-width`; las listas y formularios dentro de `ScrollView` usan `alignment: start` y las tarjetas `vertical-stretch: 0` para evitar estiramientos verticales vacíos.
- **Acciones principales siempre visibles**: en pantallas de configuración largas (como "Recursos del equipo"), fijar la barra inferior de guardado fuera del `ScrollView`.
- **Estados claros y no solo color**: cada estado (nodo, supervisión, equipo) se muestra con punto de color + texto. Los botones tienen estados hover, pressed y disabled; los mensajes de guardado diferencian éxito y error (`mensaje_error`).
- **Autorización visible**: la casilla de consentimiento del propietario siempre ocupa un bloque destacado y reversible en la pantalla principal.
- **Accesibilidad y pruebas**: todo control interactivo personalizado debe definir `accessible-role`, `accessible-label`, `accessible-enabled`/`accessible-checked` y `accessible-action-default`, conservando las etiquetas exactas verificadas en `crates/nexus-app/src/pruebas_interfaz.rs`.
- **Sin dependencias ni imágenes externas**: iconos y emblemas geométricos se dibujan con primitivas de Slint (`Rectangle`, `Path`) y widgets de `std-widgets.slint`.

## Decisiones

- 2027-01-01 — ui/main.slint separa Encender IA de Alojar IA. Enter y Enviar conservan el borrador cuando el chat está apagado.

- 2027-01-01 — ui/main.slint fija el estado y la cancelación de solicitudes sobre la lista LAN.

- 2027-01-01 — ui/main.slint muestra Aceptar y Rechazar con IP, código y alcance desde cualquier vista.
- 2027-01-01 — Nombre del equipo editable en la tarjeta hero (`editando_nombre`, `borrador_nombre`, `aviso_nombre`, `error_nombre`, callback `guardar_nombre`). En reposo solo añade el botón compacto «Editar nombre» en la fila del nombre para no desplazar las tarjetas de navegación.
- 2027-01-01 — Pantalla «Actualizaciones» en la app de escritorio (`ver_actualizaciones`): tarjeta de versión instalada, estado con punto de color, botón «Buscar actualización» y nota de versiones firmadas. Entrada desde la tarjeta de navegación «Actualizaciones» de la pantalla principal. Prueba headless `actualizaciones_muestra_version_estado_y_vuelve`.
- 2027-01-01 — Tema claro y oscuro en Slint y web, mapa de hasta seis equipos, selección, tamaño y prueba TCP.
- 2026-12-27 — El botón "Iniciar nodo" está desactivado hasta marcar la casilla de autorización.
- 2026-12-27 — Al quitar la autorización se llama a `detener()` y a `cambio_autorizacion()` en el evento `toggled` de la casilla (no `changed`, que no se dispara en modo headless). También se llama a `cambio_autorizacion()` al marcar.
- 2026-12-27 — Pantalla de equipos: propiedad `ver_equipos`, modelo `equipos` (lista de `Equipo`: nombre, id, dirección, estado) y llamada `cambiar_vista()`.
- 2026-12-27 — Pantalla de recursos: propiedad `ver_recursos`, textos `cpu_texto`, `memoria_texto`, `gpu_texto`, `almacenamiento_texto`, `modelos_texto`, `autorizados_texto`, `disponibles_texto`, `comprometidos_texto`, `estado_supervision` y `mensaje_recursos`; límites como enteros `limite_cpu`, `limite_gpu`, `limite_ram_mb`, `limite_almacenamiento_mb` y `limite_modelos` enlazados a `SpinBox`; llamadas `cambiar_recursos()` y `guardar_limites()`. Las pantallas son excluyentes entre sí.
- 2026-12-27 — Verificado: Slint 1.19.1 compila con MSVC en Windows y la ventana real muestra la pantalla de recursos con hardware real y los cinco controles de límites.
- 2026-12-27 — Rediseño visual moderno en tema oscuro (`global Tema` + componentes reutilizables) con propiedades de estado booleanas (`nodo_activo`, `supervision_activa`, `mensaje_error`) y `nombre_equipo` para evitar parsear textos en Slint. Se documentan las reglas de diseño en este archivo.
- 2026-12-27 — En las pruebas headless (`i-slint-backend-testing`), los elementos recortados fuera del área visible de `ScrollView` no se devuelven; la barra de "Guardar límites" queda fija debajo del `ScrollView` y las filas de recursos se compactan para mantener hardware y compartición visibles sin desplazarse.
- 2026-12-27 — Pantalla de chat (`ver_chat`, `mensajes_chat: [MensajeChat]`, `borrador_chat`, `estado_ia`, `ia_disponible`, `cambiar_chat()`, `enviar_mensaje(string)`) con barra inferior fija (`LineEdit` + "Enviar") fuera del `ScrollView`. El estado refleja la configuración del motor y la propiedad generando evita envíos simultáneos.

- 2026-12-27 — ui/main.slint, src/lib.rs y ui/movil.html — Panel de red y cliente web adaptable con historial por pestaña.

- 2026-12-27 — ui/movil.html y ui/main.slint — Muestra el modelo compartido, tokens y opción de búsqueda. Contexto móvil por coincidencia de palabras con permiso.

- 2026-12-27 — ui/main.slint — Botón Conectar VS Code en Chat y estado de instalación.
- 2026-12-27 — ui/main.slint — El estado vacío de «Equipos en la LAN» explica los pasos para ver el celular (autorización, Iniciar nodo, misma Wi‑Fi, casilla de visibilidad) y el subtítulo de Chat menciona la conexión con VS Code.

- 2026-12-27 — ui/movil.html — Rediseño tipo ChatGPT en tema oscuro (cabecera con «Nuevo chat», bienvenida con sugerencias, ajustes plegables, burbujas diferenciadas, compositor redondeado y tokens/fuentes). `red.cjs` y el anfitrión Android ocultan la fila web si no está disponible. El historial sigue solo en memoria de la pestaña.
- 2026-12-27 — ui/main.slint — Tarjeta «Conectar VS Code» visible en la pantalla principal (icono `IconoVscode` tipo 3) junto a «Chat», «Recursos del equipo» y «Ver equipos»; reutiliza `conectar_vscode`, `instalando_vscode` y `aviso_vscode`. También sigue disponible en Chat. Verificado en la ventana real y en prueba headless (`la_pantalla_principal_muestra_conectar_vscode`).

- 2026-12-30 — ui/movil.html · Chat adaptable azul y turquesa, estado del modelo, copiar respuesta y protección del historial al cambiar de clave. Prueba de lógica con servidor simulado.

- 2026-12-30 — ui/main.slint · Usar IA desde Equipos, revisar solicitudes en Chat, desconectar, revocar y ocultar el acceso manual por defecto.

- 2026-12-30 — ui/main.slint · Ver equipos explica cómo consumir una IA sin aportar recursos.
- 2026-12-30 — ui/main.slint · Botones de modo con estado seleccionado, «Enviar tarea» habilitado para Android y nota que indica que «Iniciar nodo» es opcional para usar la IA en la LAN.

## Pendientes
- [x] 2026-12-27 — Selector en Chat con tamaño, descarga, progreso en MB y activación de modelos instalados.
- [x] 2027-01-01 — Pantalla principal estilo móvil: tarjeta «Participación» (Consumidor, Colaborador, Híbrido), tarjeta «IA en este PC» (modelo, descarga y «Alojar IA en este PC»/«Detener servicio» sin pasar por Chat) y botón «Aportar recursos a la red»/«Dejar de aportar recursos» (habilitado solo con autorización y modo Colaborador o Híbrido). Las pruebas de interfaz usan `set_modo_participacion(1)` porque el nuevo bloque queda fuera del área visible headless.
- [x] 2027-01-01 — Panel «Estadísticas de hoy» en el inicio (solo PC): componentes `TarjetaDato`, `TarjetaUso` con `BarraUso` animada y `TarjetaVentilador` con `Timer` de rotación (lenta si no hay sensor de RPM). Datos enlazados a `stat_tokens_*`, `stat_respuestas`, `uso_*` y `ventilador_*`. No se tocó Android.
- [x] 2027-01-01 — Chat: SpinBox «Máximo de tokens por respuesta» (64–4096), botón «Archivos del PC» con panel de carpeta/permiso y tarjeta de «Cambios propuestos» con «Aplicar cambios»/«Descartar». Nuevo struct `CambioPropuesta` y propiedades `max_tokens_chat`, `panel_archivos`, `archivos_activos`, `carpeta_trabajo`, `aviso_archivos`, `cambios_pendientes`. Se quitó el botón «Compartir IA · Celular y otros equipos» del Chat local; «Ver conexión LAN» solo aparece en modo remoto.
- [x] 2027-01-01 — «Ver equipos» simplificado: una sola acción «Usar IA» por equipo (habilitada aunque haya servicio activo, salvo mientras genera o descarga) y texto guía que separa «Usar IA» de «Aportar recursos a la red».
- [x] 2027-01-01 — Inicio: tarjeta «Agentes conectados». Nueva vista `ver_agentes` con tarjetas de dispositivos (`AgenteVisto`) y tareas repartidas (`TareaVista`); botón «Agente» en cada equipo de «Ver equipos» y aviso `aviso_agentes`.
- [x] 2027-01-01 — «Ver equipos»: panel plegable «Conexión manual · editar huella y clave» con campos `manual_url`, `manual_huella`, `manual_clave`, aviso `aviso_manual` y callback `conectar_manual()`.
- [ ] Mostrar el historial de autorizaciones.
- [x] 2026-12-27 — Mostrar progreso, respuestas y fallos del motor local.
- [x] 2026-12-27 — Revisar visualmente las pantallas "Chat", "Equipos en la LAN", "Recursos del equipo" y la pantalla principal (con y sin autorización) en la ventana real de Windows (capturas guardadas en `docs/`).
