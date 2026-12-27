//! Capa de aplicación: conecta la interfaz con el nodo P2P, los recursos y el motor de IA.

use crate::resources::puede_compartir;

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
