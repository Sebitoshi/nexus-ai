//! Pruebas automáticas de la lógica de la interfaz con el backend de pruebas de Slint.
//!
//! No abren ventana. Usan la misma ventana `MainWindow` y la misma conexión de
//! eventos que `main`, así que cubren iniciar, detener y la retirada de autorización.

use std::cell::Cell;

use i_slint_backend_testing::ElementHandle;

use crate::conectar_ventana;
use nexus_resources::AlmacenAutorizaciones;
use nexus_ui::{Equipo, MainWindow};
use slint::{Model, ModelRc, VecModel};

const ETIQUETA_CASILLA: &str = "Autorizo compartir los recursos de este equipo";
const BOTON_INICIAR: &str = "Aportar recursos a la red";
const BOTON_DETENER: &str = "Dejar de aportar recursos";
const BOTON_CHAT: &str = "Chat";
const BOTON_ENVIAR: &str = "Enviar";
const BOTON_GUARDAR_LIMITES: &str = "Guardar límites";
const BOTON_VOLVER: &str = "Volver";
const TITULO_RECURSOS: &str = "Recursos del equipo";
const TITULO_EQUIPOS: &str = "Equipos en la LAN";
const SIN_EQUIPOS: &str = "No se encontraron equipos";
const SIN_MENSAJES: &str = "Sin mensajes todavía";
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

fn ventana_de_prueba_con_almacen(almacen: AlmacenAutorizaciones) -> MainWindow {
    iniciar_backend();
    crate::app::usar_direccion_de_prueba(DIRECCION_PRUEBA);
    crate::app::usar_descubrimiento_de_prueba("127.0.0.1:0", "127.0.0.1:1");
    let window = MainWindow::new().expect("no se pudo crear MainWindow");
    crate::conectar_ventana_con_almacen(&window, almacen);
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
}

#[test]
fn marcar_autorizacion_habilita_iniciar_y_detener_cambia_el_estado() {
    let window = ventana_de_prueba();

    window.set_modo_participacion(1);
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

    window.set_modo_participacion(1);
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

    window.set_modo_participacion(1);
    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    elemento(&window, BOTON_INICIAR).invoke_accessible_default_action();
    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    assert_eq!(window.get_estado(), ESTADO_DETENIDO);

    elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();
    elemento(&window, BOTON_INICIAR).invoke_accessible_default_action();

    assert!(estado_iniciado(&window), "estado: {}", window.get_estado());
}

#[test]
fn la_pantalla_principal_muestra_conectar_vscode() {
    let window = ventana_de_prueba();

    assert!(hay_texto(&window, "Conectar VS Code"));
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

    window.set_ver_equipos(true);

    assert!(window.get_ver_equipos());
    assert!(hay_texto(&window, TITULO_EQUIPOS));
    assert!(hay_texto(&window, SIN_EQUIPOS));

    elemento(&window, BOTON_VOLVER).invoke_accessible_default_action();

    assert!(!window.get_ver_equipos());
    assert!(hay_texto(&window, ESTADO_DETENIDO));
    assert!(!hay_texto(&window, TITULO_EQUIPOS));
}

#[test]
fn la_pantalla_de_recursos_muestra_hardware_autorizados_y_supervision() {
    let window = ventana_de_prueba();
    window.set_cpu_texto("Disponible · CPU de prueba · 8 lógicos, 4 físicos".into());
    window.set_memoria_texto("Disponible · 16.0 GiB totales".into());
    window.set_gpu_texto("No disponible".into());
    window.set_almacenamiento_texto("Disponible · 1 unidad(es)".into());
    window.set_modelos_texto("Sin modelos detectados en las carpetas configuradas".into());
    window.set_autorizados_texto("CPU (2 nucleos)".into());
    window.set_disponibles_texto("CPU (2 nucleos)".into());
    window.set_estado_supervision("Activa".into());
    window.set_ver_recursos(true);

    assert!(hay_texto(&window, TITULO_RECURSOS));
    assert!(hay_texto(&window, "CPU"));
    assert!(hay_texto(&window, "RAM"));
    assert!(hay_texto(&window, "GPU"));
    assert!(hay_texto(&window, "Almacenamiento"));
    assert!(hay_texto(&window, "Modelos locales"));
    assert!(hay_texto(&window, "Autorizados para compartir"));
    assert!(hay_texto(&window, "Disponibles"));
    assert!(hay_texto(&window, "Comprometidos"));
    assert!(hay_texto(&window, "Supervisión: Activa"));
    assert!(hay_texto(&window, "No disponible"));
    assert!(hay_texto(&window, "CPU (2 nucleos)"));
    assert!(hay_texto(
        &window,
        "Disponible · CPU de prueba · 8 lógicos, 4 físicos"
    ));
}

#[test]
fn recursos_del_equipo_abre_la_pantalla_y_volver_la_cierra() {
    let window = ventana_de_prueba();

    window.set_ver_recursos(true);
    assert!(window.get_ver_recursos());
    assert!(hay_texto(&window, TITULO_RECURSOS));
    assert!(hay_texto(&window, "Supervisión: Detenida"));
    assert!(hay_texto(&window, "Sin datos de supervisión"));

    elemento(&window, BOTON_VOLVER).invoke_accessible_default_action();
    assert!(!window.get_ver_recursos());
    assert!(!hay_texto(&window, "Supervisión: Detenida"));
    assert!(hay_texto(&window, ESTADO_DETENIDO));
}

#[test]
fn guardar_limites_desde_la_interfaz_acota_y_avisa() {
    let window = ventana_de_prueba();
    window.set_ver_recursos(true);

    window.set_limite_cpu(40);
    window.set_limite_ram_mb(2048);
    elemento(&window, BOTON_GUARDAR_LIMITES).invoke_accessible_default_action();
    assert_eq!(window.get_mensaje_recursos(), "Límites guardados");
    assert_eq!(window.get_limite_cpu(), 40);
    assert_eq!(window.get_limite_ram_mb(), 2048);

    window.set_limite_cpu(500);
    window.set_limite_gpu(300);
    elemento(&window, BOTON_GUARDAR_LIMITES).invoke_accessible_default_action();
    assert_eq!(window.get_mensaje_recursos(), "Límites guardados");
    assert_eq!(window.get_limite_cpu(), 100);
    assert_eq!(window.get_limite_gpu(), 100);
}

#[test]
fn el_consentimiento_persiste_al_reabrir_y_se_revoca_al_quitar_la_casilla() {
    let carpeta = std::env::temp_dir().join(format!("nexus-ui-permiso-{}", std::process::id()));
    let ruta = carpeta.join("nexus.db");
    {
        let almacen = AlmacenAutorizaciones::abrir_en(&ruta).expect("abrir base");
        let window = ventana_de_prueba_con_almacen(almacen);
        assert_eq!(
            elemento(&window, ETIQUETA_CASILLA).accessible_checked(),
            Some(false)
        );

        elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();

        assert_eq!(
            elemento(&window, ETIQUETA_CASILLA).accessible_checked(),
            Some(true)
        );
        assert_eq!(window.get_mensaje_recursos(), "Autorización guardada");
    }
    {
        let almacen = AlmacenAutorizaciones::abrir_en(&ruta).expect("reabrir base");
        assert!(crate::app::recuperar_consentimiento(&almacen));
        let window = ventana_de_prueba_con_almacen(almacen);
        // Al iniciar, la casilla se marca sola con el permiso recuperado.
        assert_eq!(
            elemento(&window, ETIQUETA_CASILLA).accessible_checked(),
            Some(true)
        );

        elemento(&window, ETIQUETA_CASILLA).invoke_accessible_default_action();

        assert_eq!(
            elemento(&window, ETIQUETA_CASILLA).accessible_checked(),
            Some(false)
        );
        assert_eq!(
            window.get_mensaje_recursos(),
            "Autorización retirada: no se comparten recursos"
        );
    }
    {
        let almacen = AlmacenAutorizaciones::abrir_en(&ruta).expect("reabrir base");
        assert!(!crate::app::recuperar_consentimiento(&almacen));
        let historial = almacen.historial().expect("historial");
        assert_eq!(historial.len(), 1);
        assert!(!historial[0].activa());
    }
    let _ = std::fs::remove_dir_all(&carpeta);
}

#[test]
fn chat_abre_cierra_y_responde_con_estado_honesto_del_motor() {
    let window = ventana_de_prueba();

    elemento(&window, BOTON_CHAT).invoke_accessible_default_action();
    assert!(window.get_ver_chat());
    assert!(hay_texto(&window, SIN_MENSAJES));
    assert_eq!(
        elemento(&window, BOTON_ENVIAR).accessible_enabled(),
        Some(false)
    );

    window.set_borrador_chat("Hola NEXUS".into());
    assert!(!window.get_chat_encendido());
    assert!(hay_texto(&window, "Encender IA"));
    assert_eq!(
        elemento(&window, BOTON_ENVIAR).accessible_enabled(),
        Some(false)
    );
    window.invoke_enviar_mensaje("Hola NEXUS".into());
    assert_eq!(window.get_mensajes_chat().row_count(), 0);
    assert_eq!(window.get_borrador_chat(), "Hola NEXUS");
    assert!(!window.get_generando());

    // Simular un modelo habilitado aun en equipos de prueba sin GGUF.
    window.set_ia_local_encendida(true);
    assert!(window.get_chat_encendido());
    elemento(&window, "Apagar IA").invoke_accessible_default_action();
    assert!(!window.get_chat_encendido());
    window.set_ia_local_encendida(true);
    assert_eq!(
        elemento(&window, BOTON_ENVIAR).accessible_enabled(),
        Some(true)
    );
    elemento(&window, BOTON_ENVIAR).invoke_accessible_default_action();

    assert_eq!(window.get_borrador_chat(), "");
    assert!(hay_texto(&window, "Hola NEXUS"));
    assert!(hay_texto(&window, "Tú"));
    assert!(hay_texto(&window, "NEXUS AI"));
    assert!(!hay_texto(&window, SIN_MENSAJES));

    elemento(&window, BOTON_VOLVER).invoke_accessible_default_action();
    assert!(!window.get_ver_chat());
    assert!(hay_texto(&window, ESTADO_DETENIDO));
}

#[test]
fn consumidor_descubre_sin_autorizar_ni_abrir_servidor() {
    iniciar_backend();
    crate::app::usar_descubrimiento_de_prueba(DIRECCION_PRUEBA, "127.0.0.1:1");
    let window = MainWindow::new().unwrap();
    let estado = conectar_ventana(&window);
    assert!(!window.get_autorizado());
    window.invoke_cambiar_vista();
    let destino = crate::candado(&estado)
        .receptor
        .as_ref()
        .unwrap()
        .local_addr()
        .unwrap();
    let emisor = std::net::UdpSocket::bind(DIRECCION_PRUEBA).unwrap();
    let anuncio = nexus_p2p::Anuncio::nuevo("android-1", "Android · Qwen", 47803);
    emisor.send_to(&anuncio.codificar(), destino).unwrap();
    {
        let mut guard = crate::candado(&estado);
        crate::refrescar_lan(&window, &mut guard);
        assert!(guard.nodo.is_none());
        assert!(!guard.admin.autorizado());
        assert_eq!(guard.equipos.listar(crate::ahora_unix()).len(), 1);
    }
    assert!(hay_texto(&window, "Android · Qwen"));
    assert!(hay_texto(&window, "Usar IA"));
    // «Usar IA» sigue disponible aunque este PC tenga un servicio activo.
    window.set_servicio_activo(true);
    window.set_generando(false);
    window.set_descargando(false);
    assert_eq!(
        elemento(&window, "Usar IA").accessible_enabled(),
        Some(true)
    );
    window.set_servicio_activo(false);
    window.invoke_cambiar_vista();
    assert!(crate::candado(&estado).receptor.is_none());
    std::net::UdpSocket::bind(destino).unwrap();
}

#[test]
fn nombre_vacio_avisa_y_conserva_el_actual() {
    let window = ventana_de_prueba();
    let original = window.get_nombre_equipo();
    assert_eq!(window.get_borrador_nombre(), original);

    elemento(&window, "Editar nombre").invoke_accessible_default_action();
    assert!(window.get_editando_nombre());
    window.set_borrador_nombre("   ".into());
    elemento(&window, "Guardar").invoke_accessible_default_action();
    assert!(window.get_error_nombre());
    assert_eq!(window.get_nombre_equipo(), original);
    assert!(!window.get_aviso_nombre().is_empty());

    elemento(&window, "Cancelar").invoke_accessible_default_action();
    assert!(!window.get_editando_nombre());
    assert!(hay_texto(&window, &original));
}

#[test]
fn actualizaciones_muestra_version_estado_y_vuelve() {
    let window = ventana_de_prueba();
    window.invoke_cambiar_actualizaciones();
    assert!(window.get_ver_actualizaciones());
    assert!(hay_texto(&window, "Actualizaciones"));
    assert!(hay_texto(&window, "VERSIÓN INSTALADA"));
    assert!(!window.get_version_instalada().is_empty());
    assert!(hay_texto(&window, "Buscar actualización"));
    assert!(hay_texto(
        &window,
        "Sin comprobar. Pulsa «Buscar actualización»."
    ));

    elemento(&window, BOTON_VOLVER).invoke_accessible_default_action();
    assert!(!window.get_ver_actualizaciones());
    assert!(hay_texto(&window, ESTADO_DETENIDO));
}

#[test]
fn tema_y_mapa_sin_iniciar_nodo() {
    let w = ventana_de_prueba();
    elemento(&w, "Modo claro").invoke_accessible_default_action();
    elemento(&w, "Modo oscuro").invoke_accessible_default_action();
    w.set_ver_equipos(true);
    elemento(&w, "Solo lista").invoke_accessible_default_action();
    elemento(&w, "Mostrar mapa").invoke_accessible_default_action();
    assert!(!w.get_nodo_activo());
}

#[test]
fn las_metricas_del_inicio_se_muestran_en_la_ventana() {
    let w = ventana_de_prueba();
    crate::aplicar_metricas(
        &w,
        nexus_platform::MetricasEquipo {
            cpu_porciento: Some(37.0),
            gpu_porciento: None,
            ram_porciento: Some(52.6),
            ventilador_rpm: None,
        },
    );
    assert_eq!(w.get_uso_cpu_valor(), "37 %");
    assert_eq!(w.get_uso_cpu_porciento(), 37.0);
    assert_eq!(w.get_uso_gpu_valor(), "No disponible");
    assert_eq!(w.get_uso_gpu_porciento(), 0.0);
    assert_eq!(w.get_uso_ram_valor(), "53 %");
    assert_eq!(w.get_ventilador_valor(), "Sin sensor");
    assert!(!w.get_ventilador_con_sensor());
}

#[test]
fn chat_permite_mas_tokens_y_muestra_cambios_propuestos() {
    let w = ventana_de_prueba();
    assert_eq!(w.get_max_tokens_chat(), 1024);
    w.set_max_tokens_chat(4096);
    assert_eq!(w.get_max_tokens_chat(), 4096);
    w.set_cambios_pendientes(ModelRc::new(VecModel::from(vec![
        nexus_ui::CambioPropuesta {
            ruta: "web/index.html".into(),
            accion: "Crear".into(),
            antes: "".into(),
            despues: "<h1>Hola</h1>".into(),
        },
    ])));
    assert_eq!(w.get_cambios_pendientes().row_count(), 1);
    assert_eq!(
        w.get_cambios_pendientes().row_data(0).unwrap().ruta,
        "web/index.html"
    );
}

#[test]
fn conexion_manual_permite_editar_huella_y_clave() {
    let w = ventana_de_prueba();
    w.set_ver_equipos(true);
    elemento(&w, "Conexión manual · editar huella y clave").invoke_accessible_default_action();
    assert!(w.get_panel_conexion_manual());
    assert!(hay_texto(&w, "CONEXIÓN MANUAL"));
    w.set_manual_url("https://192.168.18.30:47802".into());
    w.set_manual_huella("AA".repeat(32).into());
    w.set_manual_clave("TaKnFBnigZVmCw2QIESjaFBC".into());
    assert_eq!(w.get_manual_url(), "https://192.168.18.30:47802");
    assert_eq!(w.get_manual_clave(), "TaKnFBnigZVmCw2QIESjaFBC");
}

#[test]
fn apartado_agentes_muestra_dispositivos_y_tareas() {
    use slint::ComponentHandle;
    let w = ventana_de_prueba();
    w.window().set_size(slint::LogicalSize::new(1060., 800.));
    w.set_ver_agentes(true);
    w.set_agentes_conectados(ModelRc::new(VecModel::from(vec![
        nexus_ui::AgenteVisto {
            id: "local".into(),
            nombre: "Este PC".into(),
            detalle: "Modelo local".into(),
            estado: "Listo".into(),
            tarea: "Responde el chat local".into(),
            tipo: "Local".into(),
        },
        nexus_ui::AgenteVisto {
            id: "192.168.18.151".into(),
            nombre: "Sebitas".into(),
            detalle: "IA remota".into(),
            estado: "Disponible".into(),
            tarea: "Sin tareas todavía".into(),
            tipo: "IA remota".into(),
        },
    ])));
    w.set_tareas_agentes(ModelRc::new(VecModel::from(vec![nexus_ui::TareaVista {
        agente: "Sebitas".into(),
        descripcion: "Coordina y responde · Hola".into(),
        estado: "Completada".into(),
    }])));
    assert!(hay_texto(&w, "Dispositivos conectados"));
    assert!(hay_texto(&w, "TAREAS REPARTIDAS"));
    assert!(hay_texto(&w, "Sebitas"));
    w.set_agentes_conectados(ModelRc::new(VecModel::from(vec![nexus_ui::AgenteVisto {
        id: "192.168.18.151".into(),
        nombre: "Sebitas".into(),
        detalle: "IA remota".into(),
        estado: "Sin conexión".into(),
        tarea: "El agente cerró la conexión.".into(),
        tipo: "IA remota".into(),
    }])));
    assert!(hay_texto(&w, "Sin conexión"));
    assert!(hay_texto(&w, "Abrir LAN"));
    assert!(!hay_texto(&w, "Revisar permiso"));
    w.set_ver_agentes(false);
    assert!(hay_texto(&w, "Agentes conectados"));
}

#[test]
fn solicitud_visible_fuera_del_chat_y_en_chat() {
    let w = ventana_de_prueba();
    w.set_solicitud_ip("192.168.1.23".into());
    w.set_solicitud("AB12345678".into());
    for chat in [false, true] {
        w.set_ver_chat(chat);
        assert!(hay_texto(&w, "Aceptar"));
        assert!(hay_texto(&w, "Rechazar"));
        assert!(hay_texto(&w, "Solicitud de conexión · 192.168.1.23"));
    }
    w.set_solicitud("".into());
    assert!(!hay_texto(&w, "Rechazar"));
}

#[test]
fn acceso_lan_visible_sin_desplegar_conexion_manual() {
    let w = ventana_de_prueba();
    w.set_ver_equipos(true);
    w.set_remoto(true);
    w.set_aviso_manual("Esperando permiso · ABC123".into());
    assert!(hay_texto(&w, "Esperando permiso · ABC123"));
    assert!(hay_texto(&w, "Cancelar solicitud"));
    assert!(!w.get_ver_chat());
    w.set_remoto(false);
    w.set_aviso_manual("El anfitrión rechazó la solicitud.".into());
    assert!(hay_texto(&w, "El anfitrión rechazó la solicitud."));
    assert!(!hay_texto(&w, "Cancelar solicitud"));
}

#[test]
fn chat_apagado_no_reparte_tareas_ni_usa_una_conexion_pendiente() {
    iniciar_backend();
    let w = MainWindow::new().unwrap();
    let estado = conectar_ventana(&w);
    crate::candado(&estado)
        .agentes
        .push(crate::agentes::AgenteConfig {
            nombre: "Prueba".into(),
            host: "127.0.0.1".into(),
            huella: String::new(),
            clave: String::new(),
        });
    w.invoke_enviar_mensaje("hola".into());
    assert!(crate::candado(&estado).tareas_agentes.is_empty());
    w.set_servicio_activo(true);
    assert!(!w.get_chat_encendido());
    w.set_remoto(true);
    w.invoke_enviar_mensaje("hola".into());
    assert!(crate::candado(&estado).mensajes_chat.is_empty());
    w.set_listo_lan(true);
    assert!(w.get_chat_encendido());
    crate::cerrar_red(&mut crate::candado(&estado), &w);
    assert!(!w.get_chat_encendido());
}
