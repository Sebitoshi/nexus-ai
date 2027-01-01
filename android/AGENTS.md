# AGENTS.md — carpeta android
## Propósito
Cliente Android y colaborador ARM64 de NEXUS bajo consentimiento.
## Archivos y avances
| Archivo | Estado | Qué hace | Última actualización |
|---|---|---|---|
| lib.rs | En curso | Control de recursos y servidor RPC GGML | 2026-12-27 |
| Main.java | En curso | Chat, Dispositivo con resumen, tarjetas desplegables y nombre del dispositivo editable, LAN con mapa interactivo de seis equipos, lista por actividad y diagnóstico. Reintenta la escucha UDP y abre sesiones de inferencia con consentimiento. | 2027-01-01 |
| Lan.java | Hecho | Arma el anuncio v1 de `nexus.proto` (id, nombre, puerto 47803) y lo decodifica con Protocol Buffers; parser estricto con límites de longitud y puerto. Probado con javac/java contra el anuncio PC y Android | 2026-12-27 |
| Host.java | Hecho | Anfitrión local: inicia `llama-server` ARM64 en 127.0.0.1, sirve HTTPS en 47802 con certificado de AndroidKeyStore, atiende `/`, `/modelos` y `/chat` con clave efímera y comparte el mismo motor con el chat nativo. Selección explícita de certificado TLS por servicio | 2027-01-01 |
| Worker.java | En curso | Proceso dedicado GGML RPC con autorización, vigilancia de memoria, clave temporal y TLS | 2027-01-01 |
| AndroidManifest.xml | En curso | ai.nexus.mobile 0.2.0-beta.12 (código 14), procesos, permisos de instalación, Wi-Fi/multicast y tráfico local para llama-server. | 2027-01-01 |
| build.ps1 | En curso | Empaquetado y firma persistente; incluye `llama-server` y bibliotecas ARM64 de llama.cpp b13735, `movil.html` como asset, compila `Main.java`, `Lan.java`, `NodoRed.java`, `Host.java` y `Worker.java`, y genera `target/Nexus-Mobile-<versionCode>.apk` | 2027-01-01 |
| Actualizador.java | Hecho | Consulta versiones públicas, valida APK y abre el instalador de Android. Tarjeta rediseñada: versión instalada, estado con punto de color, permiso automático y botón primario al haber actualización. | 2027-01-01 |
## Decisiones

- 2027-01-01 — Beta 12 (código 14): la pestaña LAN adquiere `WifiManager.MulticastLock` mientras escucha para recibir la difusión del PC; «Actualizar lista» reinicia el receptor si murió, reanuncia el celular si la visibilidad está marcada y avisa si no hay Wi-Fi privada. Las filas de PC distinguen «Usar IA ›» (puerto 47802) de «PC visible» (solo presencia). Compilada y firmada (`Nexus-Mobile-14.apk`, SHA-256 `9cf52b3d…b0fd1f3`); falta probar en teléfono físico.
- 2027-01-01 — Beta 11 (código 13): nombre del dispositivo editable en Dispositivo (1 a 32 caracteres, guardado en preferencias). Se usa en la portada, en los anuncios de presencia y en el nodo de recursos. Reinicia el nodo de recursos si estaba activo para anunciar el nuevo nombre. Compilada y firmada; falta probar en teléfono físico.
- 2027-01-01 — Beta 10 (código 12): rediseño del apartado «Actualizaciones» con versión instalada, estado con punto de color y botón primario al haber actualización. Compilada, firmada y publicada como asset de la release v0.2.0-beta.10. Falta probar en teléfono físico.
- 2027-01-01 — Beta 8 publicada y verificada. Beta 9 experimental: anuncios activos 10 s, caducidad 60 s y reintentos de 0,5 a 8 s. En Dispositivo, elegir Colaborador o Híbrido, autorizar CPU y RAM y pulsar Colaborar en inferencia. Pegar el código privado en Compartir IA del PC antes de alojar. Salir de la pantalla detiene el cálculo. Inferencia y recuperación probadas entre procesos Windows con GGUF y formato TLS móvil simulado. Falta Android físico.

- 2027-01-01 — Beta 8 agrupa los ajustes de Dispositivo y conserva los controles LAN entre anuncios idénticos para evitar interrumpir los toques. Pendiente revisión en teléfono.
- 2027-01-01 — Beta 7 (9). Tema persistente, icono vectorial, transición de pestañas, mapa de hasta seis equipos y diagnóstico de red.
- 2027-01-01 - La beta 6 usa ai.nexus.mobile para convivir con ai.nexus, que usaba claves temporales. No migra datos. Activación en Dispositivo. Consulta al iniciar en red no medida, cada 6 h si no hay novedades. Búsqueda manual también en redes medidas. La instalación requiere confirmación.
- Firma inicial solo una vez con build.ps1 -InicializarFirma. Conservar y respaldar de forma segura .nexus-release.p12 y NX_SIGN de .env, ambos excluidos de Git. Para cada actualización incrementar versionCode y versionName, ejecutar build.ps1 sin parámetros y adjuntar Nexus-Mobile-<versionCode>.apk sin renombrar a una release pública de Sebitoshi/nexus-ai (incluye pre-releases).
- 2026-12-27 — Android solicitado explícitamente. Cálculo limitado al primer plano, sin transferencia del GGUF completo.
- 2026-12-27 — El anuncio de presencia se envía a la dirección de difusión de cada interfaz; si no existe, usa `255.255.255.255`, y si el campo de IP del PC tiene una IPv4 privada, envía directamente a esa IP. El APK se recompiló y se verificó que incluye la casilla «Mostrar mi celular en la red privada».
- 2026-12-27 — El celular puede alojar un GGUF local (elegido del teléfono o descargado de Qwen 2.5 0.5B con SHA-256) solo tras marcar la autorización explícita de CPU y RAM. `Host.java` lanza `llama-server` ARM64 como `libllama-server-exec.so` desde `nativeLibraryDir`, lo expone en `127.0.0.1` y publica HTTPS en 47802 con clave efímera y huella; el chat nativo usa el motor directamente. Se detiene al salir de la app. La UI nativa tiene pestañas Chat y Dispositivo, con chat tipo ChatGPT.
- 2026-12-27 — Verificado en Windows: `build.ps1` genera y firma `target/Nexus-Android-LAN.apk` (12.3 MB) con `movil.html`, `classes.dex` (incluye `Host`) y 10 librerías ARM64; `Host.java` compila con ECJ. No se probó en teléfono físico el arranque de `llama-server`, la descarga del GGUF ni la UI.
- 2026-12-27 — La app Android escucha anuncios UDP en `0.0.0.0:47801` desde `onStart` y los cierra en `onStop`; la pestaña **LAN** muestra los equipos con nombre, dirección, estado activo/inactivo (6 s) y la casilla de visibilidad. `Lan.java` centraliza el anuncio v1 para Android y el PC. La versión 0.2.0-beta.2 (código 4) compila con ECJ, el APK se firma y contiene `Lan`. El parser se probó en JVM con anuncios PC y Android; la pestaña y el socket UDP no se probaron en teléfono físico.
- 2026-12-30 — Main.java y AndroidManifest.xml · Beta 3 (5). Pestañas separadas, accesos de chat y selección del PC activo en LAN. Cambiar IP desde LAN borra la huella y la clave. Falta validación física.

- 2026-12-30 — Main.java, Host.java, Lan.java y AndroidManifest.xml · Beta 4 (6). En LAN se elige un nodo, se compara el código y se espera la aprobación. El anfitrión puede aceptar, rechazar o revocar. Se conserva el acceso manual. Probar en Android ARM64 físico.
- 2026-12-30 — Main.java y NodoRed.java · Selector de modo Consumidor/Colaborador/Híbrido persistente, catálogo de 4 modelos descargables y «Aportar recursos a la red» sin contraseñas ni códigos: nodo P2P TCP en el puerto 47803 (saludo, recursos y tareas de texto) que se anuncia por UDP con autorización explícita. La IA se usa o se aloja sin iniciar ningún nodo; «Activar LAN» queda como opción de visibilidad. Prueba cruzada Java↔Rust de recursos y tareas pasa; falta teléfono físico.
- 2026-12-31 — Versión 0.2.0-beta.5 (código 7). Se reconstruye `target/Nexus-Android-LAN.apk` con los modos, el catálogo de 4 modelos y `NodoRed.java`; se publica como asset de la release `v0.2.0-beta.5`. Falta probar en teléfono físico.

## Pendientes
- [ ] Validar con dispositivo físico y anfitrión Windows.
- [ ] Probar en un teléfono físico el alojamiento local (`Host.java`), la descarga y verificación SHA-256 del GGUF, el chat nativo y la página móvil servida por el teléfono.
- [ ] Probar en un teléfono físico la pestaña LAN: recepción del anuncio del PC, lista de equipos, estado activo/inactivo y anuncio de visibilidad.
