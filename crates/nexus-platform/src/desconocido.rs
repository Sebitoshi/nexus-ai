//! Implementación de reserva para sistemas operativos sin soporte todavía.
//!
//! Linux y Android tendrán su propia implementación de [`Plataforma`] más adelante.

use std::path::PathBuf;

use crate::hardware::{ConfiguracionHardware, Detectado, Hardware};
use crate::{Plataforma, Sistema, NOMBRE_APLICACION};

/// Plataforma de reserva. Usa solo funciones estándar y variables de entorno.
#[derive(Debug, Default)]
pub struct Desconocido;

impl Plataforma for Desconocido {
    fn sistema(&self) -> Sistema {
        Sistema::Desconocido
    }

    fn nombre_equipo(&self) -> String {
        std::env::var("NEXUS_NOMBRE_EQUIPO")
            .ok()
            .filter(|valor| !valor.trim().is_empty())
            .unwrap_or_else(|| String::from("equipo-desconocido"))
    }

    fn directorio_datos(&self) -> PathBuf {
        std::env::var_os("NEXUS_DIRECTORIO_DATOS")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join(NOMBRE_APLICACION)
    }

    fn detectar_hardware(&self, _config: &ConfiguracionHardware) -> Hardware {
        Hardware {
            cpu: Detectado::NoSoportado,
            memoria: Detectado::NoSoportado,
            almacenamiento: Detectado::NoSoportado,
            gpu: Detectado::NoSoportado,
            modelos: Detectado::NoSoportado,
        }
    }
}
