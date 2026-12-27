//! NEXUS AI — punto de entrada.
//! Red P2P descentralizada en LAN sin Internet para compartir recursos y ejecutar IA distribuida.

mod ai;
mod app;
mod p2p;
mod resources;
mod ui;
mod vscode;

slint::include_modules!();

use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let window = MainWindow::new()?;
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

    window.run()
}
