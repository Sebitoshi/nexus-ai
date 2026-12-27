//! NEXUS AI — punto de entrada.
//! Red P2P descentralizada en LAN sin Internet para compartir recursos y ejecutar IA distribuida.

mod app;
#[cfg(test)]
mod pruebas_interfaz;

use nexus_ui::MainWindow;
use slint::ComponentHandle;

/// Conecta la ventana con la capa de aplicación.
/// La usan `main` y las pruebas de interfaz.
fn conectar_ventana(window: &MainWindow) {
    window.set_estado(app::estado_inicial().into());

    let weak = window.as_weak();
    window.on_iniciar(move || {
        if let Some(window) = weak.upgrade() {
            let mensaje = app::iniciar_nodo(window.get_autorizado());
            window.set_estado(mensaje.into());
        }
    });

    let weak = window.as_weak();
    window.on_detener(move || {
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
