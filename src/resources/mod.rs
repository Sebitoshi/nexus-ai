//! Recursos compartidos y autorización explícita del propietario.
//!
//! Principio fundamental: ningún dispositivo aporta recursos sin autorización
//! explícita de su propietario.

/// Devuelve `true` solo si el propietario dio permiso explícito para compartir recursos.
pub fn puede_compartir(permiso_explicito: bool) -> bool {
    permiso_explicito
}
