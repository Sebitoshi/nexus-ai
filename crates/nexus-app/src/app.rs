//! Capa de aplicación: conecta la interfaz con el nodo P2P, los recursos y el motor de IA.

use nexus_resources::puede_compartir;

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
}
