//! Límites configurables de recursos que el propietario permite compartir.
//!
//! Política conservadora (siempre se aplica, aunque el límite del usuario sea mayor):
//! - CPU: nunca más del 50 % de los núcleos lógicos.
//! - GPU: nunca más del 50 % (porcentaje de uso teórico; todavía no se ejecutan modelos).
//! - RAM: se reserva siempre al menos 1 GiB o el 25 % de la RAM total (lo mayor), y
//!   nunca se ofrece más de la mitad de la RAM disponible en ese momento.
//! - Almacenamiento: por unidad se reserva el 10 % o 1 GiB (lo mayor), y solo se ofrece
//!   hasta la mitad del espacio libre.
//! - Modelos locales: solo se ofrecen los primeros `max_modelos` detectados.

use std::fmt;

/// Límite de CPU por defecto: 25 % de los núcleos lógicos.
pub const LIMITE_CPU_POR_DEFECTO: u8 = 25;
/// Límite de GPU por defecto: 0 %.
pub const LIMITE_GPU_POR_DEFECTO: u8 = 0;
/// Memoria RAM por defecto que se permite compartir: 1024 MiB.
pub const MEMORIA_POR_DEFECTO_MB: u64 = 1024;
/// Almacenamiento por defecto: 0 MiB.
pub const ALMACENAMIENTO_POR_DEFECTO_MB: u64 = 0;
/// Modelos locales por defecto: 0.
pub const MODELOS_POR_DEFECTO: u32 = 0;

/// Tope conservador de CPU (porcentaje de núcleos lógicos).
pub const TOPE_CONSERVADOR_CPU: u8 = 50;
/// Tope conservador de GPU (porcentaje).
pub const TOPE_CONSERVADOR_GPU: u8 = 50;
/// Reserva mínima de RAM para el sistema.
pub const RESERVA_MINIMA_MEMORIA_BYTES: u64 = 1024 * 1024 * 1024;
/// Límite máximo aceptado de memoria (1 TiB en MiB).
pub const MAXIMO_MEMORIA_MB: u64 = 1024 * 1024;
/// Límite máximo aceptado de almacenamiento (64 TiB en MiB).
pub const MAXIMO_ALMACENAMIENTO_MB: u64 = 64 * 1024 * 1024;
/// Cantidad máxima de modelos que se pueden autorizar.
pub const MAXIMO_MODELOS_LIMITE: u32 = 256;

/// Límites independientes por tipo de recurso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitesRecursos {
    /// Porcentaje máximo de CPU (0 a 100). La política conservadora lo limita al 50 %.
    pub cpu_porcentaje: u8,
    /// Porcentaje máximo de GPU (0 a 100). La política conservadora lo limita al 50 %.
    pub gpu_porcentaje: u8,
    /// Memoria RAM máxima en MiB que se permite compartir.
    pub memoria_mb: u64,
    /// Almacenamiento máximo en MiB que se permite compartir.
    pub almacenamiento_mb: u64,
    /// Cantidad máxima de modelos locales que se pueden ofrecer.
    pub max_modelos: u32,
}

impl Default for LimitesRecursos {
    fn default() -> Self {
        Self {
            cpu_porcentaje: LIMITE_CPU_POR_DEFECTO,
            gpu_porcentaje: LIMITE_GPU_POR_DEFECTO,
            memoria_mb: MEMORIA_POR_DEFECTO_MB,
            almacenamiento_mb: ALMACENAMIENTO_POR_DEFECTO_MB,
            max_modelos: MODELOS_POR_DEFECTO,
        }
    }
}

impl LimitesRecursos {
    /// Crea unos límites y los valida.
    pub fn nuevo(
        cpu_porcentaje: u8,
        gpu_porcentaje: u8,
        memoria_mb: u64,
        almacenamiento_mb: u64,
        max_modelos: u32,
    ) -> Result<Self, String> {
        let limites = Self {
            cpu_porcentaje,
            gpu_porcentaje,
            memoria_mb,
            almacenamiento_mb,
            max_modelos,
        };
        limites.validar()?;
        Ok(limites)
    }

    /// Revisa que todos los límites estén en rango.
    pub fn validar(&self) -> Result<(), String> {
        if self.cpu_porcentaje > 100 {
            return Err(format!(
                "El límite de CPU debe estar entre 0 y 100 % (valor: {})",
                self.cpu_porcentaje
            ));
        }
        if self.gpu_porcentaje > 100 {
            return Err(format!(
                "El límite de GPU debe estar entre 0 y 100 % (valor: {})",
                self.gpu_porcentaje
            ));
        }
        if self.memoria_mb > MAXIMO_MEMORIA_MB {
            return Err(format!(
                "El límite de memoria es demasiado grande (máximo {MAXIMO_MEMORIA_MB} MiB)"
            ));
        }
        if self.almacenamiento_mb > MAXIMO_ALMACENAMIENTO_MB {
            return Err(format!(
                "El límite de almacenamiento es demasiado grande (máximo {MAXIMO_ALMACENAMIENTO_MB} MiB)"
            ));
        }
        if self.max_modelos > MAXIMO_MODELOS_LIMITE {
            return Err(format!(
                "El límite de modelos es demasiado grande (máximo {MAXIMO_MODELOS_LIMITE})"
            ));
        }
        Ok(())
    }

    /// Devuelve unos límites válidos: recorta los valores fuera de rango.
    pub fn acotar(&self) -> Self {
        Self {
            cpu_porcentaje: self.cpu_porcentaje.min(100),
            gpu_porcentaje: self.gpu_porcentaje.min(100),
            memoria_mb: self.memoria_mb.min(MAXIMO_MEMORIA_MB),
            almacenamiento_mb: self.almacenamiento_mb.min(MAXIMO_ALMACENAMIENTO_MB),
            max_modelos: self.max_modelos.min(MAXIMO_MODELOS_LIMITE),
        }
    }
}

impl fmt::Display for LimitesRecursos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "CPU {} %, GPU {} %, RAM {} MiB, almacenamiento {} MiB, modelos {}",
            self.cpu_porcentaje,
            self.gpu_porcentaje,
            self.memoria_mb,
            self.almacenamiento_mb,
            self.max_modelos
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_limites_por_defecto_son_conservadores_y_validos() {
        let limites = LimitesRecursos::default();
        assert!(limites.validar().is_ok());
        assert_eq!(limites.cpu_porcentaje, LIMITE_CPU_POR_DEFECTO);
        assert_eq!(limites.gpu_porcentaje, 0);
        assert_eq!(limites.max_modelos, 0);
    }

    #[test]
    fn rechaza_limites_fuera_de_rango() {
        assert!(LimitesRecursos::nuevo(101, 0, 0, 0, 0).is_err());
        assert!(LimitesRecursos::nuevo(0, 101, 0, 0, 0).is_err());
        assert!(LimitesRecursos::nuevo(0, 0, MAXIMO_MEMORIA_MB + 1, 0, 0).is_err());
        assert!(LimitesRecursos::nuevo(0, 0, 0, MAXIMO_ALMACENAMIENTO_MB + 1, 0).is_err());
        assert!(LimitesRecursos::nuevo(0, 0, 0, 0, MAXIMO_MODELOS_LIMITE + 1).is_err());
        assert!(LimitesRecursos::nuevo(100, 100, MAXIMO_MEMORIA_MB, 0, 256).is_ok());
    }

    #[test]
    fn acotar_recorta_valores_invalidos() {
        let raros = LimitesRecursos {
            cpu_porcentaje: 250,
            gpu_porcentaje: 250,
            memoria_mb: u64::MAX,
            almacenamiento_mb: u64::MAX,
            max_modelos: u32::MAX,
        };
        let acotados = raros.acotar();
        assert!(acotados.validar().is_ok());
        assert_eq!(acotados.cpu_porcentaje, 100);
        assert_eq!(acotados.max_modelos, MAXIMO_MODELOS_LIMITE);
    }
}
