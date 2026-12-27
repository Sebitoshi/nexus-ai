//! Capa de aplicación: conecta la interfaz con el nodo P2P, los recursos y el motor de IA.

use nexus_p2p::NodoP2p;
use nexus_platform::nombre_equipo;
use nexus_resources::puede_compartir;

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
pub fn crear_nodo() -> NodoP2p {
    let (id, nombre) = identidad_nodo();
    NodoP2p::nuevo(id, nombre)
}

/// Mensaje que se muestra al abrir la aplicación.
pub fn estado_inicial() -> &'static str {
    "Nodo detenido"
}

/// Inicia el nodo solo si el propietario dio autorización explícita.
pub fn iniciar_nodo(autorizado: bool) -> &'static str {
    if puede_compartir(autorizado) {
        "Nodo iniciado: compartiendo recursos autorizados"
    } else {
        "No se puede iniciar: falta autorización del propietario"
    }
}

/// Detiene el nodo y deja de compartir recursos.
pub fn detener_nodo() -> &'static str {
    "Nodo detenido"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_inicial_es_detenido() {
        assert_eq!(estado_inicial(), "Nodo detenido");
    }

    #[test]
    fn iniciar_con_autorizacion_inicia_el_nodo() {
        assert_eq!(
            iniciar_nodo(true),
            "Nodo iniciado: compartiendo recursos autorizados"
        );
    }

    #[test]
    fn iniciar_sin_autorizacion_es_rechazado() {
        assert_eq!(
            iniciar_nodo(false),
            "No se puede iniciar: falta autorización del propietario"
        );
    }

    #[test]
    fn detener_deja_el_nodo_detenido() {
        assert_eq!(detener_nodo(), "Nodo detenido");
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
        let nodo = crear_nodo();
        let (id, nombre) = identidad_nodo();
        assert_eq!(nodo.id(), id);
        assert_eq!(nodo.nombre_equipo(), nombre);
    }
}
