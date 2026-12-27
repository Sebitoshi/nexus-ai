//! Recursos compartidos y autorización explícita del propietario.
//!
//! Principio fundamental: ningún dispositivo aporta recursos sin autorización
//! explícita de su propietario.

use std::path::PathBuf;

use nexus_platform::directorio_datos;

pub mod administrador;
pub mod almacen;
pub mod limites;

pub use administrador::{
    AdministradorRecursos, EstadoSupervision, InstantaneaRecursos, RecursoOferta,
};
pub use almacen::{
    ahora_unix, AlmacenAutorizaciones, Autorizacion, ErrorAlmacen, ModoParticipacion,
    RecursoPermitido, TipoRecurso,
};
pub use limites::LimitesRecursos;

/// Nombre del archivo de la base de datos SQLite.
pub const ARCHIVO_BASE_DATOS: &str = "nexus.db";

/// Devuelve `true` solo si el propietario dio permiso explícito para compartir recursos.
pub fn puede_compartir(permiso_explicito: bool) -> bool {
    permiso_explicito
}

/// Ruta de la base de datos dentro del directorio de datos del sistema actual.
///
/// La carpeta sale de `nexus-platform` (`directorio_datos()`), así que este paquete
/// no depende de Windows.
pub fn ruta_base_datos() -> PathBuf {
    directorio_datos().join(ARCHIVO_BASE_DATOS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn con_permiso_explicito_puede_compartir() {
        assert!(puede_compartir(true));
    }

    #[test]
    fn sin_permiso_explicito_no_puede_compartir() {
        assert!(!puede_compartir(false));
    }

    #[test]
    fn la_ruta_de_la_base_de_datos_usa_el_directorio_del_sistema() {
        let ruta = ruta_base_datos();

        assert_eq!(
            ruta.file_name().and_then(|nombre| nombre.to_str()),
            Some(ARCHIVO_BASE_DATOS)
        );
        assert_eq!(
            ruta.parent()
                .and_then(|carpeta| carpeta.file_name())
                .and_then(|nombre| nombre.to_str()),
            Some(nexus_platform::NOMBRE_APLICACION)
        );
    }
}
