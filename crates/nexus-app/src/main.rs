//! NEXUS AI — punto de entrada.
//! Red P2P descentralizada en LAN sin Internet para compartir recursos y ejecutar IA distribuida.

mod app;
#[cfg(test)]
mod pruebas_interfaz;

use std::cell::RefCell;
use std::rc::Rc;

use app::NodoEnEjecucion;
use nexus_ui::MainWindow;
use slint::ComponentHandle;

/// Conecta la ventana con la capa de aplicación.
/// La usan `main` y las pruebas de interfaz.
fn conectar_ventana(window: &MainWindow) {
    window.set_estado(app::estado_inicial().into());
    let nodo: Rc<RefCell<Option<NodoEnEjecucion>>> = Rc::new(RefCell::new(None));

    let weak = window.as_weak();
    let nodo_al_iniciar = Rc::clone(&nodo);
    window.on_iniciar(move || {
        if let Some(window) = weak.upgrade() {
            if nodo_al_iniciar.borrow().is_some() {
                return; // El nodo ya está iniciado.
            }
            match app::iniciar_nodo(window.get_autorizado()) {
                Ok(en_ejecucion) => {
                    let mensaje = app::mensaje_iniciado(en_ejecucion.direccion());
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
    window.on_detener(move || {
        let en_ejecucion = nodo.borrow_mut().take();
        if let Some(en_ejecucion) = en_ejecucion {
            en_ejecucion.detener();
        }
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
