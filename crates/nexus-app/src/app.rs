//! Capa de aplicación: conecta la interfaz con el nodo P2P, los recursos y el motor de IA.

use std::net::SocketAddr;

use nexus_p2p::{NodoP2p, ServidorNodo};
use nexus_platform::nombre_equipo;
use nexus_resources::puede_compartir;
use tokio::runtime::Runtime;

/// Dirección donde escucha el nodo en la LAN (todos los adaptadores, puerto fijo).
pub const DIRECCION_ESCUCHA: &str = "0.0.0.0:47800";

/// Mensaje de estado cuando el nodo está detenido.
pub const ESTADO_DETENIDO: &str = "Nodo detenido";

/// Inicio del mensaje de estado cuando el nodo está iniciado.
pub const ESTADO_INICIADO: &str = "Nodo iniciado: compartiendo recursos autorizados";

/// Nodo P2P en ejecución: runtime de Tokio y servidor escuchando.
pub struct NodoEnEjecucion {
    runtime: Runtime,
    servidor: ServidorNodo,
}

impl NodoEnEjecucion {
    /// Dirección local donde escucha el servidor.
    pub fn direccion(&self) -> SocketAddr {
        self.servidor.direccion()
    }

    /// Apaga el servidor y el runtime de Tokio.
    pub fn detener(self) {
        self.servidor.detener();
        drop(self.runtime);
    }
}

#[cfg(test)]
thread_local! {
    static DIRECCION_DE_PRUEBA: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
}

/// En pruebas de interfaz, hace que el nodo escuche en otra dirección (por ejemplo `127.0.0.1:0`).
#[cfg(test)]
pub fn usar_direccion_de_prueba(direccion: &str) {
    DIRECCION_DE_PRUEBA.with(|actual| *actual.borrow_mut() = Some(direccion.to_string()));
}

fn direccion_escucha() -> String {
    #[cfg(test)]
    {
        if let Some(direccion) = DIRECCION_DE_PRUEBA.with(|actual| actual.borrow().clone()) {
            return direccion;
        }
    }
    String::from(DIRECCION_ESCUCHA)
}

/// Identidad del nodo local: identificador y nombre real del equipo.
///
/// El identificador sale de `nombre_equipo()` de `nexus-platform`, en minúsculas
/// y con guiones, para no depender de Windows.
pub fn identidad_nodo() -> (String, String) {
    let nombre = nombre_equipo();
    let limpio: String = nombre
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let limpio = limpio.trim_matches('-');
    let id = if limpio.is_empty() {
        String::from("nexus-equipo")
    } else {
        format!("nexus-{limpio}")
    };
    (id, nombre)
}

/// Crea el nodo P2P de este equipo con su nombre real.
///
/// Solo queda autorizado a compartir recursos si `autorizado` es `true`.
pub fn crear_nodo(autorizado: bool) -> NodoP2p {
    let (id, nombre) = identidad_nodo();
    let nodo = NodoP2p::nuevo(id, nombre);
    if puede_compartir(autorizado) {
        // Todavía no se miden recursos reales; se autoriza el nodo con lista vacía.
        nodo.autorizar(Vec::new())
    } else {
        nodo
    }
}

/// Mensaje de estado para un nodo iniciado, con su dirección real.
pub fn mensaje_iniciado(direccion: SocketAddr) -> String {
    format!("{ESTADO_INICIADO} en {direccion}")
}

/// Mensaje que se muestra al abrir la aplicación.
pub fn estado_inicial() -> String {
    String::from(ESTADO_DETENIDO)
}

/// Arranca el servidor P2P en la LAN solo si el propietario dio autorización explícita.
pub fn iniciar_nodo(autorizado: bool) -> Result<NodoEnEjecucion, String> {
    iniciar_nodo_en(autorizado, &direccion_escucha())
}

/// Igual que [`iniciar_nodo`], pero escuchando en la dirección indicada.
pub fn iniciar_nodo_en(autorizado: bool, direccion: &str) -> Result<NodoEnEjecucion, String> {
    if !puede_compartir(autorizado) {
        return Err(String::from(
            "No se puede iniciar: falta autorización del propietario",
        ));
    }

    let runtime =
        Runtime::new().map_err(|error| format!("No se pudo crear el runtime: {error}"))?;
    let nodo = crear_nodo(true);
    let servidor = runtime
        .block_on(nodo.escuchar(direccion))
        .map_err(|error| format!("No se pudo iniciar el nodo en {direccion}: {error}"))?;

    Ok(NodoEnEjecucion { runtime, servidor })
}

/// Mensaje de estado cuando el nodo está detenido.
pub fn detener_nodo() -> String {
    String::from(ESTADO_DETENIDO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_inicial_es_detenido() {
        assert_eq!(estado_inicial(), ESTADO_DETENIDO);
    }

    #[test]
    fn iniciar_sin_autorizacion_es_rechazado_sin_abrir_puerto() {
        let resultado = iniciar_nodo_en(false, "127.0.0.1:0");
        match resultado {
            Ok(_) => panic!("No debía iniciar el nodo sin autorización"),
            Err(mensaje) => assert_eq!(
                mensaje,
                "No se puede iniciar: falta autorización del propietario"
            ),
        }
    }

    #[test]
    fn iniciar_con_autorizacion_abre_el_servidor() {
        let nodo = iniciar_nodo_en(true, "127.0.0.1:0").expect("no se pudo iniciar el nodo");

        assert!(nodo.direccion().ip().is_loopback());
        assert_ne!(nodo.direccion().port(), 0);
        assert!(mensaje_iniciado(nodo.direccion()).starts_with(ESTADO_INICIADO));

        nodo.detener();
    }

    #[test]
    fn detener_libera_el_puerto() {
        let nodo = iniciar_nodo_en(true, "127.0.0.1:0").expect("no se pudo iniciar el nodo");
        let direccion = nodo.direccion().to_string();

        nodo.detener();

        let otro = iniciar_nodo_en(true, &direccion).expect("el puerto quedó libre");
        assert_eq!(otro.direccion().to_string(), direccion);
        otro.detener();
    }

    #[test]
    fn detener_deja_el_estado_detenido() {
        assert_eq!(detener_nodo(), ESTADO_DETENIDO);
    }

    #[test]
    fn la_identidad_usa_el_nombre_del_equipo() {
        let (id, nombre) = identidad_nodo();
        assert_eq!(nombre, nexus_platform::nombre_equipo());
        assert!(id.starts_with("nexus-"));
        assert!(!id.contains(' '));
    }

    #[test]
    fn el_nodo_se_crea_con_la_identidad_local() {
        let nodo = crear_nodo(true);
        let (id, nombre) = identidad_nodo();
        assert_eq!(nodo.id(), id);
        assert_eq!(nodo.nombre_equipo(), nombre);
    }

    #[test]
    fn crear_nodo_solo_autoriza_con_permiso() {
        assert!(crear_nodo(true).autorizado());
        assert!(!crear_nodo(false).autorizado());
    }

    #[test]
    fn el_servidor_iniciado_responde_autorizado_a_otro_nodo() {
        let nodo = iniciar_nodo_en(true, "127.0.0.1:0").expect("no se pudo iniciar el nodo");
        let direccion = nodo.direccion();
        let cliente = NodoP2p::nuevo("cliente-prueba", "PC-B");
        let runtime = Runtime::new().expect("no se pudo crear el runtime del cliente");

        let respuesta = runtime
            .block_on(cliente.conectar(direccion))
            .expect("no se pudo conectar al nodo");

        assert_eq!(respuesta.id_nodo, identidad_nodo().0);
        assert!(respuesta.autorizado);
        nodo.detener();
    }
}
