//! Recursos compartidos y autorización explícita del propietario.
//!
//! Principio fundamental: ningún dispositivo aporta recursos sin autorización
//! explícita de su propietario.

/// Devuelve `true` solo si el propietario dio permiso explícito para compartir recursos.
pub fn puede_compartir(permiso_explicito: bool) -> bool {
    permiso_explicito
}

#[cfg(test)]
mod tests {
    use super::puede_compartir;

    #[test]
    fn con_permiso_explicito_puede_compartir() {
        assert!(puede_compartir(true));
    }

    #[test]
    fn sin_permiso_explicito_no_puede_compartir() {
        assert!(!puede_compartir(false));
    }
}
