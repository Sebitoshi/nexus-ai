//! Pruebas automáticas de la lógica de la interfaz con el backend de pruebas de Slint.
//!
//! No abren ventana. Usan la misma ventana `MainWindow` y la misma conexión de
//! eventos que `main`, así que cubren iniciar, detener y la retirada de autorización.

use std::cell::Cell;

use i_slint_backend_testing::ElementHandle;

use crate::conectar_ventana;
use nexus_ui::MainWindow;

const ETIQUETA_CASILLA: &str = "Autorizo compartir los recursos de este equipo";
const BOTON_INICIAR: &str = "Iniciar nodo";
const BOTON_DETENER: &str = "Detener nodo";
const ESTADO_DETENIDO: &str = "Nodo detenido";
const ESTADO_INICIADO: &str = "Nodo iniciado: compartiendo recursos autorizados";
const DIRECCION_PRUEBA: &str = "127.0.0.1:0";

thread_local! {
    static BACKEND_INICIADO: Cell<bool> = const { Cell::new(false) };
}

/// El backend de pruebas se inicializa una vez por hilo de prueba.
fn iniciar_backend() {
    BACKEND_INICIADO.with(|iniciado| {
        if !iniciado.get() {
            i_slint_backend_testing::init_no_event_loop();
            iniciado.set(true);
        }
    });
}

fn ventana_de_prueba() -> MainWindow {
    iniciar_backend();
    // El nodo escucha en loopback con puerto libre para no usar la red real ni un puerto fijo.
    crate::app::usar_direccion_de_prueba(DIRECCION_PRUEBA);
    let window = MainWindow::new().expect("no se pudo crear MainWindow");
    conectar_ventana(&window);
    window
}

fn estado_iniciado(window: &MainWindow) -> bool {
    window.get_estado().starts_with(ESTADO_INICIADO)
}

fn elemento(window: &MainWindow, etiqueta: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(window, etiqueta)
        .next()
        .unwrap_or_else(|| panic!("No se encontró el elemento '{etiqueta}'"))
}

#[test]
fn estado_inicial_casilla_sin_marcar_e_iniciar_bloqueado() {
    let window = ventana_de_prueba();

    assert_eq!(window.get_estado(), ESTADO_DETENIDO);
    assert_eq!(
        elemento(&window, ETIQUETA_CASILLA).accessible_checked(),
        Some(false)
    );
    assert_eq!(
        elemento(&window, BOTON_INICIAR).accessible_enabled(),
        Some(false)
    );
    assert_eq!(
        elemento(&window, BOTON_DETENER).accessible_enabled(),
        Some(true)
    );
}

#[test]
fn marcar_autorizacion_habilita_iniciar_y_detener_cambia_el_estado() {
    let window = ventana_de_prueba();

    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    assert_eq!(
        elemento(&window, ETIQUETA_CASILLA).accessible_checked(),
        Some(true)
    );
    assert_eq!(
        elemento(&window, BOTON_INICIAR).accessible_enabled(),
        Some(true)
    );

    elemento(&window, BOTON_INICIAR).invoke_accessible_default_action();
    assert!(estado_iniciado(&window), "estado: {}", window.get_estado());

    elemento(&window, BOTON_DETENER).invoke_accessible_default_action();
    assert_eq!(window.get_estado(), ESTADO_DETENIDO);
}

#[test]
fn quitar_autorizacion_con_el_nodo_iniciado_lo_detiene() {
    let window = ventana_de_prueba();

    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    elemento(&window, BOTON_INICIAR).invoke_accessible_default_action();
    assert!(estado_iniciado(&window), "estado: {}", window.get_estado());

    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();

    assert_eq!(window.get_estado(), ESTADO_DETENIDO);
    assert_eq!(
        elemento(&window, ETIQUETA_CASILLA).accessible_checked(),
        Some(false)
    );
    assert_eq!(
        elemento(&window, BOTON_INICIAR).accessible_enabled(),
        Some(false)
    );
}

#[test]
fn volver_a_marcar_la_autorizacion_permite_iniciar_otra_vez() {
    let window = ventana_de_prueba();

    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    elemento(&window, BOTON_INICIAR).invoke_accessible_default_action();
    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    assert_eq!(window.get_estado(), ESTADO_DETENIDO);

    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    elemento(&window, BOTON_INICIAR).invoke_accessible_default_action();

    assert!(estado_iniciado(&window), "estado: {}", window.get_estado());
}
