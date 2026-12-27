//! NEXUS AI — punto de entrada.
//! Red P2P descentralizada en LAN sin Internet para compartir recursos y ejecutar IA distribuida.

mod app;
#[cfg(test)]
mod pruebas_interfaz;

use std::cell::RefCell;
use std::rc::Rc;

use nexus_p2p::NodoP2p;
use nexus_ui::MainWindow;
use slint::ComponentHandle;

/// Conecta la ventana con la capa de aplicación.
/// La usan `main` y las pruebas de interfaz.
fn conectar_ventana(window: &MainWindow) {
    window.set_estado(app::estado_inicial().into());
    let nodo: Rc<RefCell<Option<NodoP2p>>> = Rc::new(RefCell::new(None));

    let weak = window.as_weak();
    let nodo_al_iniciar = Rc::clone(&nodo);
    window.on_iniciar(move || {
        if let Some(window) = weak.upgrade() {
            let autorizado = window.get_autorizado();
            if autorizado {
                // El nodo toma su identidad del nombre del equipo (nexus-platform).
                *nodo_al_iniciar.borrow_mut() = Some(app::crear_nodo());
            }
            window.set_estado(app::iniciar_nodo(autorizado).into());
        }
    });

    let weak = window.as_weak();
    window.on_detener(move || {
        *nodo.borrow_mut() = None;
        if let Some(window) = weak.upgrade() {
            window.set_estado(app::detener_nodo().into());
        }
    });
}

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
    conectar_ventana(&window);
    window.run()
}
