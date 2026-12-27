//! Implementación de la plataforma para Windows 10/11 de 64 bits.

use std::path::PathBuf;

use crate::{Plataforma, Sistema, NOMBRE_APLICACION};

/// Plataforma en Windows. Es la única implementación verificada.
#[derive(Debug, Default)]
pub struct Windows;

impl Plataforma for Windows {
    fn sistema(&self) -> Sistema {
        Sistema::Windows
    }

    fn nombre_equipo(&self) -> String {
        std::env::var("COMPUTERNAME")
            .ok()
            .filter(|valor| !valor.trim().is_empty())
            .unwrap_or_else(|| String::from("equipo-desconocido"))
    }

    fn directorio_datos(&self) -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join(NOMBRE_APLICACION)
    }
}
