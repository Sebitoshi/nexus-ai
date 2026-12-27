//! Pruebas automáticas de la lógica de la interfaz con el backend de pruebas de Slint.
//!
//! No abren ventana. Usan la misma ventana `MainWindow` y la misma conexión de
//! eventos que `main`, así que cubren iniciar, detener y la retirada de autorización.

use std::cell::Cell;

use i_slint_backend_testing::ElementHandle;

use crate::conectar_ventana;
use nexus_ui::{Equipo, MainWindow};
use slint::{ModelRc, VecModel};

const ETIQUETA_CASILLA: &str = "Autorizo compartir los recursos de este equipo";
const BOTON_INICIAR: &str = "Iniciar nodo";
const BOTON_DETENER: &str = "Detener nodo";
const BOTON_VER_EQUIPOS: &str = "Ver equipos";
const BOTON_VOLVER: &str = "Volver";
const TITULO_EQUIPOS: &str = "Equipos en la LAN";
const SIN_EQUIPOS: &str = "No se encontraron equipos";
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
    crate::app::usar_descubrimiento_de_prueba("127.0.0.1:0", "127.0.0.1:1");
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

fn hay_texto(window: &MainWindow, texto: &str) -> bool {
    ElementHandle::find_by_accessible_label(window, texto)
        .next()
        .is_some()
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

#[test]
fn la_pantalla_de_equipos_muestra_nombre_direccion_y_estado() {
    let window = ventana_de_prueba();
    window.set_equipos(ModelRc::new(VecModel::from(vec![Equipo {
        nombre: "PC-B".into(),
        id: "nexus-pc-b".into(),
        direccion: "192.168.1.20:47800".into(),
        estado: "Activo".into(),
    }])));
    window.set_ver_equipos(true);

    assert!(hay_texto(&window, TITULO_EQUIPOS));
    assert!(hay_texto(&window, "PC-B"));
    assert!(hay_texto(&window, "192.168.1.20:47800"));
    assert!(hay_texto(&window, "Activo"));
}

#[test]
fn ver_equipos_abre_la_pantalla_y_volver_la_cierra() {
    let window = ventana_de_prueba();

    elemento(&window, BOTON_VER_EQUIPOS).invoke_accessible_default_action();

    assert!(window.get_ver_equipos());
    assert!(hay_texto(&window, TITULO_EQUIPOS));
    assert!(hay_texto(&window, SIN_EQUIPOS));

    elemento(&window, BOTON_VOLVER).invoke_accessible_default_action();

    assert!(!window.get_ver_equipos());
    assert!(hay_texto(&window, ESTADO_DETENIDO));
    assert!(!hay_texto(&window, TITULO_EQUIPOS));
}
