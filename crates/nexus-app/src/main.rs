//! NEXUS AI — punto de entrada.
//! Red P2P descentralizada en LAN sin Internet para compartir recursos y ejecutar IA distribuida.

mod app;
#[cfg(test)]
mod pruebas_interfaz;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use app::{EquipoVisto, EquiposDescubiertos, NodoEnEjecucion, VistaRecursos};
use nexus_p2p::Anuncio;
use nexus_platform::hardware::ConfiguracionHardware;
use nexus_resources::{
    ahora_unix, AdministradorRecursos, AlmacenAutorizaciones, InstantaneaRecursos, LimitesRecursos,
};
use nexus_ui::{Equipo, MainWindow, MensajeChat};
use slint::{ComponentHandle, ModelRc, VecModel};

/// Cada cuánto se supervisa el hardware en segundo plano.
const INTERVALO_SUPERVISION: Duration = Duration::from_secs(5);

/// Estado compartido entre la interfaz, el nodo P2P y el hilo supervisor.
pub(crate) struct EstadoAplicacion {
    pub(crate) id_nodo: String,
    pub(crate) almacen: AlmacenAutorizaciones,
    pub(crate) admin: AdministradorRecursos,
    pub(crate) nodo: Option<NodoEnEjecucion>,
    pub(crate) equipos: EquiposDescubiertos,
    pub(crate) mensajes_chat: Vec<MensajeChat>,
}

fn candado<T>(valor: &Mutex<T>) -> MutexGuard<'_, T> {
    valor
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner())
}

/// Pasa la lista de equipos encontrados al modelo de la interfaz.
fn aplicar_equipos(window: &MainWindow, lista: &[EquipoVisto]) {
    let equipos: Vec<Equipo> = lista
        .iter()
        .map(|equipo| Equipo {
            nombre: equipo.nombre_equipo.clone().into(),
            id: equipo.id_nodo.clone().into(),
            direccion: equipo.direccion.clone().into(),
            estado: equipo.estado.into(),
        })
        .collect();
    window.set_equipos(ModelRc::new(VecModel::from(equipos)));
}

fn aplicar_mensajes_chat(window: &MainWindow, lista: &[MensajeChat]) {
    window.set_mensajes_chat(ModelRc::new(VecModel::from(lista.to_vec())));
}

fn respuesta_motor_pendiente(instantanea: Option<&InstantaneaRecursos>) -> String {
    let modelos = instantanea
        .and_then(|foto| foto.hardware.modelos.valor())
        .map(Vec::len)
        .unwrap_or(0);
    if modelos > 0 {
        format!(
            "El motor de IA local (llama.cpp) aún no está integrado en esta versión. Se detectaron {modelos} modelo(s) local(es), pero todavía no se pueden ejecutar. No se enviaron datos a Internet."
        )
    } else {
        String::from(
            "El motor de IA local (llama.cpp) aún no está integrado en esta versión y no hay modelos locales cargados. No se enviaron datos a Internet.",
        )
    }
}

fn aplicar_vista_recursos(window: &MainWindow, vista: &VistaRecursos) {
    window.set_estado_supervision(vista.estado_supervision.clone().into());
    window.set_supervision_activa(vista.estado_supervision == "Activa");
    window.set_cpu_texto(vista.cpu.clone().into());
    window.set_memoria_texto(vista.memoria.clone().into());
    window.set_gpu_texto(vista.gpu.clone().into());
    window.set_almacenamiento_texto(vista.almacenamiento.clone().into());
    window.set_modelos_texto(vista.modelos.clone().into());
    window.set_autorizados_texto(vista.autorizados.clone().into());
    window.set_disponibles_texto(vista.disponibles.clone().into());
    window.set_comprometidos_texto(vista.comprometidos.clone().into());
}

/// Pasa la última foto de recursos a la interfaz, o los textos de "sin datos".
fn aplicar_recursos(window: &MainWindow, instantanea: Option<&InstantaneaRecursos>) {
    match instantanea {
        Some(instantanea) => aplicar_vista_recursos(window, &app::describir_recursos(instantanea)),
        None => {
            window.set_estado_supervision("Detenida".into());
            window.set_supervision_activa(false);
            window.set_cpu_texto("Sin datos de supervisión".into());
            window.set_memoria_texto("Sin datos de supervisión".into());
            window.set_gpu_texto("Sin datos de supervisión".into());
            window.set_almacenamiento_texto("Sin datos de supervisión".into());
            window.set_modelos_texto("Sin datos de supervisión".into());
            window.set_autorizados_texto("Ninguno".into());
            window.set_disponibles_texto("Sin datos de supervisión".into());
            window.set_comprometidos_texto("Ninguno (todavía no se ejecutan tareas de IA)".into());
        }
    }
}

fn aplicar_limites_ventana(window: &MainWindow, limites: &LimitesRecursos) {
    window.set_limite_cpu(i32::from(limites.cpu_porcentaje));
    window.set_limite_gpu(i32::from(limites.gpu_porcentaje));
    window.set_limite_ram_mb(i32::try_from(limites.memoria_mb).unwrap_or(i32::MAX));
    window
        .set_limite_almacenamiento_mb(i32::try_from(limites.almacenamiento_mb).unwrap_or(i32::MAX));
    window.set_limite_modelos(i32::try_from(limites.max_modelos).unwrap_or(i32::MAX));
}

fn limites_desde_ventana(window: &MainWindow) -> LimitesRecursos {
    fn a_u8(valor: i32) -> u8 {
        u8::try_from(valor.clamp(0, 100)).unwrap_or(0)
    }
    fn a_u64(valor: i32) -> u64 {
        u64::try_from(valor.max(0)).unwrap_or(0)
    }
    fn a_u32(valor: i32) -> u32 {
        u32::try_from(valor.max(0)).unwrap_or(0)
    }
    LimitesRecursos {
        cpu_porcentaje: a_u8(window.get_limite_cpu()),
        gpu_porcentaje: a_u8(window.get_limite_gpu()),
        memoria_mb: a_u64(window.get_limite_ram_mb()),
        almacenamiento_mb: a_u64(window.get_limite_almacenamiento_mb()),
        max_modelos: a_u32(window.get_limite_modelos()),
    }
    .acotar()
}

/// Conecta la ventana con la base de datos indicada y la capa de aplicación.
/// La usan `main` y las pruebas de interfaz.
pub(crate) fn conectar_ventana_con_almacen(
    window: &MainWindow,
    almacen: AlmacenAutorizaciones,
) -> Arc<Mutex<EstadoAplicacion>> {
    window.set_estado(app::estado_inicial().into());
    window.set_nodo_activo(false);
    window.set_mensaje_recursos("".into());
    window.set_mensaje_error(false);
    let (id_nodo, nombre_equipo) = app::identidad_nodo();
    window.set_nombre_equipo(nombre_equipo.into());
    let limites = almacen.limites().unwrap_or_default();
    let autorizado = app::recuperar_consentimiento(&almacen);
    let admin = AdministradorRecursos::nuevo(limites, autorizado);
    let estado = Arc::new(Mutex::new(EstadoAplicacion {
        id_nodo,
        almacen,
        admin,
        nodo: None,
        equipos: EquiposDescubiertos::default(),
        mensajes_chat: Vec::new(),
    }));
    window.set_autorizado(autorizado);
    window.set_ia_disponible(false);
    window.set_estado_ia("Motor local pendiente".into());
    aplicar_mensajes_chat(window, &[]);
    aplicar_limites_ventana(window, &limites);
    aplicar_recursos(window, None);

    // Botón "Iniciar nodo".
    let weak = window.as_weak();
    let estado_iniciar = Arc::clone(&estado);
    window.on_iniciar(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let mut guard = candado(&estado_iniciar);
        if guard.nodo.is_some() {
            return; // El nodo ya está iniciado.
        }
        let instantanea = guard.admin.ultima().cloned();
        let acepta_tareas = app::acepta_tareas_segun_modo(&guard.almacen);
        match app::iniciar_nodo_con(window.get_autorizado(), instantanea.as_ref(), acepta_tareas) {
            Ok(mut en_ejecucion) => {
                let mut mensaje = app::mensaje_iniciado(en_ejecucion.direccion());
                guard.equipos.limpiar();
                aplicar_equipos(&window, &[]);

                let estado_cb = Arc::clone(&estado_iniciar);
                let weak_cb = window.as_weak();
                let al_descubrir = move |anuncio: Anuncio, origen: SocketAddr| {
                    let lista = {
                        let mut guard = candado(&estado_cb);
                        let ahora = ahora_unix();
                        guard.equipos.registrar(anuncio, origen, ahora);
                        guard.equipos.listar(ahora)
                    };
                    let weak = weak_cb.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(window) = weak.upgrade() {
                            aplicar_equipos(&window, &lista);
                        }
                    });
                };
                if let Err(error) = en_ejecucion.iniciar_descubrimiento(al_descubrir) {
                    mensaje = format!("{mensaje} (sin descubrimiento: {error})");
                }
                guard.nodo = Some(en_ejecucion);
                window.set_nodo_activo(true);
                window.set_estado(mensaje.into());
            }
            Err(mensaje) => {
                window.set_nodo_activo(false);
                window.set_estado(mensaje.into());
            }
        }
    });

    // Botón "Detener nodo" y retirada de la casilla.
    let weak = window.as_weak();
    let estado_detener = Arc::clone(&estado);
    window.on_detener(move || {
        let mut guard = candado(&estado_detener);
        let estado = &mut *guard;
        if let Some(nodo) = estado.nodo.take() {
            nodo.detener();
        }
        estado.equipos.limpiar();
        if let Some(window) = weak.upgrade() {
            aplicar_equipos(&window, &[]);
            window.set_nodo_activo(false);
            window.set_estado(app::detener_nodo().into());
        }
    });

    // Casilla de autorización: guardar o revocar el consentimiento en SQLite.
    let weak = window.as_weak();
    let estado_cambio = Arc::clone(&estado);
    window.on_cambio_autorizacion(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let mut guard = candado(&estado_cambio);
        let estado = &mut *guard;
        let resultado = if window.get_autorizado() {
            app::otorgar_consentimiento(&mut estado.almacen, &mut estado.admin)
        } else {
            app::revocar_consentimiento(&mut estado.almacen, &mut estado.admin).map(|_| ())
        };
        match resultado {
            Ok(()) => {
                if let Some(nodo) = &estado.nodo {
                    if let Some(instantanea) = estado.admin.ultima() {
                        nodo.publicar_instantanea(&estado.id_nodo, instantanea);
                    }
                }
                aplicar_recursos(&window, estado.admin.ultima());
                let mensaje = if window.get_autorizado() {
                    "Autorización guardada"
                } else {
                    "Autorización retirada: no se comparten recursos"
                };
                window.set_mensaje_error(false);
                window.set_mensaje_recursos(mensaje.into());
            }
            Err(error) => {
                window.set_mensaje_error(true);
                window
                    .set_mensaje_recursos(format!("No se pudo guardar el permiso: {error}").into());
            }
        }
    });

    // Botón "Ver equipos" y "Volver" de la pantalla de equipos.
    let weak = window.as_weak();
    let estado_vista = Arc::clone(&estado);
    window.on_cambiar_vista(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let mut abrir = !window.get_ver_equipos();
        if abrir {
            window.set_ver_recursos(false);
            window.set_ver_chat(false);
        }
        window.set_ver_equipos(abrir);
        if abrir {
            let guard = candado(&estado_vista);
            let lista = guard.equipos.listar(ahora_unix());
            aplicar_equipos(&window, &lista);
        }
        let _ = &mut abrir;
    });

    // Botón "Recursos del equipo" y "Volver" de la pantalla de recursos.
    let weak = window.as_weak();
    let estado_recursos = Arc::clone(&estado);
    window.on_cambiar_recursos(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let abrir = !window.get_ver_recursos();
        if abrir {
            window.set_ver_equipos(false);
            window.set_ver_chat(false);
            let guard = candado(&estado_recursos);
            aplicar_recursos(&window, guard.admin.ultima());
        }
        window.set_ver_recursos(abrir);
    });

    // Botón "Chat" y "Volver" de la pantalla de chat.
    let weak = window.as_weak();
    let estado_chat = Arc::clone(&estado);
    window.on_cambiar_chat(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let abrir = !window.get_ver_chat();
        if abrir {
            window.set_ver_equipos(false);
            window.set_ver_recursos(false);
            let guard = candado(&estado_chat);
            aplicar_mensajes_chat(&window, &guard.mensajes_chat);
        }
        window.set_ver_chat(abrir);
    });

    // Envío de un mensaje en el chat local.
    let weak = window.as_weak();
    let estado_enviar = Arc::clone(&estado);
    window.on_enviar_mensaje(move |texto| {
        let limpio = texto.trim();
        if limpio.is_empty() {
            return;
        }
        let Some(window) = weak.upgrade() else {
            return;
        };
        let mut guard = candado(&estado_enviar);
        guard.mensajes_chat.push(MensajeChat {
            autor: "Tú".into(),
            texto: limpio.into(),
            es_usuario: true,
            es_aviso: false,
        });
        let aviso = respuesta_motor_pendiente(guard.admin.ultima());
        guard.mensajes_chat.push(MensajeChat {
            autor: "NEXUS AI".into(),
            texto: aviso.into(),
            es_usuario: false,
            es_aviso: true,
        });
        aplicar_mensajes_chat(&window, &guard.mensajes_chat);
    });

    // Botón "Guardar límites".
    let weak = window.as_weak();
    let estado_guardar = Arc::clone(&estado);
    window.on_guardar_limites(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let limites = limites_desde_ventana(&window);
        let mut guard = candado(&estado_guardar);
        let estado = &mut *guard;
        match app::guardar_limites_consentimiento(&mut estado.almacen, &mut estado.admin, limites) {
            Ok(_) => {
                aplicar_limites_ventana(&window, &estado.admin.limites());
                if let Some(nodo) = &estado.nodo {
                    if let Some(instantanea) = estado.admin.ultima() {
                        nodo.publicar_instantanea(&estado.id_nodo, instantanea);
                    }
                }
                aplicar_recursos(&window, estado.admin.ultima());
                window.set_mensaje_error(false);
                window.set_mensaje_recursos("Límites guardados".into());
            }
            Err(error) => {
                window.set_mensaje_error(true);
                window.set_mensaje_recursos(
                    format!("No se pudieron guardar los límites: {error}").into(),
                );
            }
        }
    });

    estado
}

/// Conexión para pruebas: usa una base SQLite en memoria para no tocar los datos reales.
#[cfg(test)]
fn conectar_ventana(window: &MainWindow) -> Arc<Mutex<EstadoAplicacion>> {
    let almacen = AlmacenAutorizaciones::en_memoria().unwrap_or_else(|error| {
        panic!("no se pudo abrir SQLite en memoria: {error}");
    });
    conectar_ventana_con_almacen(window, almacen)
}

/// Hilo que detecta el hardware periódicamente sin bloquear la interfaz y actualiza
/// la pantalla de recursos y el nodo P2P en marcha.
fn iniciar_supervision(window: &MainWindow, estado: Arc<Mutex<EstadoAplicacion>>) {
    let weak = window.as_weak();
    std::thread::spawn(move || {
        let config = ConfiguracionHardware::por_defecto();
        loop {
            let instantanea = {
                let mut guard = candado(&estado);
                let estado = &mut *guard;
                let instantanea = app::supervisar_una_vez(&mut estado.admin, &config, ahora_unix());
                if let Some(nodo) = &estado.nodo {
                    nodo.publicar_instantanea(&estado.id_nodo, &instantanea);
                }
                instantanea
            };
            let vista = app::describir_recursos(&instantanea);
            let weak_cb = weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak_cb.upgrade() {
                    aplicar_vista_recursos(&window, &vista);
                }
            });
            std::thread::sleep(INTERVALO_SUPERVISION);
        }
    });
}

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    let (almacen, aviso) = match AlmacenAutorizaciones::abrir() {
        Ok(almacen) => (almacen, None),
        Err(error) => {
            let respaldo = AlmacenAutorizaciones::en_memoria().unwrap_or_else(|error_memoria| {
                panic!("no se pudo abrir SQLite ni en memoria: {error_memoria}")
            });
            (
                respaldo,
                Some(format!(
                    "Base de datos no disponible ({error}); el permiso no se guardará en disco"
                )),
            )
        }
    };
    let estado = conectar_ventana_con_almacen(&window, almacen);
    if let Some(aviso) = aviso {
        window.set_mensaje_error(true);
        window.set_mensaje_recursos(aviso.into());
    }
    iniciar_supervision(&window, estado);
    window.run()
}
