//! NEXUS AI — punto de entrada.
//! Red P2P descentralizada en LAN sin Internet para compartir recursos y ejecutar IA distribuida.

mod app;
#[cfg(test)]
mod pruebas_interfaz;

use std::cell::RefCell;
use std::net::SocketAddr;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use app::{EquipoVisto, EquiposDescubiertos, NodoEnEjecucion};
use nexus_p2p::Anuncio;
use nexus_resources::ahora_unix;
use nexus_ui::{Equipo, MainWindow};
use slint::{ComponentHandle, ModelRc, VecModel};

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

fn candado(equipos: &Mutex<EquiposDescubiertos>) -> std::sync::MutexGuard<'_, EquiposDescubiertos> {
    equipos
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner())
}

/// Conecta la ventana con la capa de aplicación.
/// La usan `main` y las pruebas de interfaz.
fn conectar_ventana(window: &MainWindow) {
    window.set_estado(app::estado_inicial().into());
    let nodo: Rc<RefCell<Option<NodoEnEjecucion>>> = Rc::new(RefCell::new(None));
    let equipos: Arc<Mutex<EquiposDescubiertos>> =
        Arc::new(Mutex::new(EquiposDescubiertos::default()));

    let weak = window.as_weak();
    let nodo_al_iniciar = Rc::clone(&nodo);
    let equipos_al_iniciar = Arc::clone(&equipos);
    window.on_iniciar(move || {
        if let Some(window) = weak.upgrade() {
            if nodo_al_iniciar.borrow().is_some() {
                return; // El nodo ya está iniciado.
            }
            match app::iniciar_nodo(window.get_autorizado()) {
                Ok(mut en_ejecucion) => {
                    let mut mensaje = app::mensaje_iniciado(en_ejecucion.direccion());
                    candado(&equipos_al_iniciar).limpiar();
                    aplicar_equipos(&window, &[]);

                    let equipos_cb = Arc::clone(&equipos_al_iniciar);
                    let weak_cb = window.as_weak();
                    let al_descubrir = move |anuncio: Anuncio, origen: SocketAddr| {
                        let lista = {
                            let mut guard = candado(&equipos_cb);
                            let ahora = ahora_unix();
                            guard.registrar(anuncio, origen, ahora);
                            guard.listar(ahora)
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
                    *nodo_al_iniciar.borrow_mut() = Some(en_ejecucion);
                    window.set_estado(mensaje.into());
                }
                Err(mensaje) => {
                    window.set_estado(mensaje.into());
                }
            }
        }
    });

    let weak = window.as_weak();
    let nodo_al_detener = Rc::clone(&nodo);
    let equipos_al_detener = Arc::clone(&equipos);
    window.on_detener(move || {
        let en_ejecucion = nodo_al_detener.borrow_mut().take();
        if let Some(en_ejecucion) = en_ejecucion {
            en_ejecucion.detener();
        }
        candado(&equipos_al_detener).limpiar();
        if let Some(window) = weak.upgrade() {
            aplicar_equipos(&window, &[]);
            window.set_estado(app::detener_nodo().into());
        }
    });

    let weak = window.as_weak();
    let equipos_al_cambiar = Arc::clone(&equipos);
    window.on_cambiar_vista(move || {
        if let Some(window) = weak.upgrade() {
            window.set_ver_equipos(!window.get_ver_equipos());
            let lista = candado(&equipos_al_cambiar).listar(ahora_unix());
            aplicar_equipos(&window, &lista);
        }
    });
}

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    conectar_ventana(&window);
    window.run()
}
