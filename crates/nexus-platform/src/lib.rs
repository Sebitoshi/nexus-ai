//! Módulo de plataforma: abstracciones para el código específico de cada sistema operativo.
//!
//! Los módulos centrales (`nexus-app`, `nexus-p2p`, `nexus-ai`, `nexus-resources` y
//! `nexus-vscode`) usan estas abstracciones y no llevan código específico de Windows,
//! Linux ni Android.
//!
//! Hoy solo está implementado Windows. Linux y Android se agregarán más adelante
//! con su propia implementación de [`Plataforma`] y habrá que verificarlos.

mod desconocido;
pub struct OpcionesRed {
    pub remoto: Option<std::net::Ipv4Addr>,
    /// Clave de la sesión del anfitrión para conexión manual directa (vacía = emparejamiento).
    pub clave: String,
    /// Huella SHA-256 esperada del certificado del anfitrión (64 hex; vacía = descubrir).
    pub huella: String,
    /// En modo agente: no pedir emparejamiento si el equipo no autorizó antes.
    pub agente_auto: bool,
    pub modelo: Option<PathBuf>,
    pub cpu: usize,
    pub ram_mb: u64,
    pub web: bool,
    pub pares: String,
    pub pagina: &'static str,
}
pub mod hardware;
#[cfg(windows)]
mod windows;

use std::path::PathBuf;

pub use desconocido::Desconocido;
pub use hardware::{ConfiguracionHardware, Detectado, EstadoDeteccion, Hardware, MetricasEquipo};

/// Sistema operativo reconocido por el módulo de plataforma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sistema {
    /// Windows 10/11 de 64 bits (implementado y verificado).
    Windows,
    /// Linux (reservado; todavía sin implementación).
    Linux,
    /// Android (reservado; todavía sin implementación).
    Android,
    /// Sistema sin implementación, o ejecución en pruebas.
    Desconocido,
}

/// Datos del sistema operativo que necesitan los módulos centrales.
///
/// Todo código que dependa del sistema operativo va detrás de este trait.
pub trait Plataforma: Send + Sync {
    fn conectar_vscode(&self, _manifest: &str, _js: &str) -> Result<String, String> {
        Err("VS Code no disponible".into())
    }
    fn buscar_web(&self, _pregunta: &str) -> Option<Vec<u8>> {
        None
    }
    fn iniciar_red(&self, _opciones: OpcionesRed) -> std::io::Result<std::process::Child> {
        Err(std::io::Error::other("Plataforma sin servicio de red"))
    }
    /// Sistema operativo de esta implementación.
    fn sistema(&self) -> Sistema;

    /// Nombre del equipo. Sirve para identificar el nodo en la LAN.
    fn nombre_equipo(&self) -> String;

    /// Carpeta donde la aplicación guarda sus datos.
    fn directorio_datos(&self) -> PathBuf;

    fn descargar_gguf(
        &self,
        _url: &str,
        _destino: &std::path::Path,
        _progreso: &mut dyn FnMut(u64),
    ) -> std::io::Result<()> {
        Err(std::io::Error::other("Descarga no disponible"))
    }

    fn sha256(&self, _archivo: &std::path::Path) -> std::io::Result<String> {
        Err(std::io::Error::other("Verificación no disponible"))
    }

    /// Detecta el hardware y los modelos locales. No inventa datos: cada dato
    /// no detectado vuelve con un estado (`NoSoportado`, `NoDisponible` o `Desconocido`).
    fn detectar_hardware(&self, config: &ConfiguracionHardware) -> Hardware;

    /// Uso actual de CPU, GPU, RAM y ventilador. Los datos ausentes quedan en `None`.
    fn metricas_equipo(&self) -> MetricasEquipo {
        MetricasEquipo::default()
    }

    /// Abre un diálogo para elegir una carpeta de trabajo. Devuelve `None` si se cancela.
    fn elegir_carpeta(&self) -> Option<String> {
        None
    }
}

/// Nombre de la carpeta de datos de la aplicación.
pub const NOMBRE_APLICACION: &str = "nexus-ai";

/// Implementación de Windows, disponible cuando se compila para Windows.
#[cfg(windows)]
static PLATAFORMA_WINDOWS: windows::Windows = windows::Windows;

/// Implementación de reserva para sistemas sin soporte.
#[cfg(not(windows))]
static PLATAFORMA_DESCONOCIDA: Desconocido = Desconocido;

/// Devuelve la implementación del sistema operativo donde corre el programa.
pub fn plataforma_actual() -> &'static dyn Plataforma {
    #[cfg(windows)]
    {
        &PLATAFORMA_WINDOWS
    }
    #[cfg(not(windows))]
    {
        &PLATAFORMA_DESCONOCIDA
    }
}

/// Sistema operativo actual.
pub fn sistema_actual() -> Sistema {
    plataforma_actual().sistema()
}

/// Nombre del equipo actual.
pub fn nombre_equipo() -> String {
    plataforma_actual().nombre_equipo()
}

/// Carpeta de datos de la aplicación en el sistema actual.
pub fn directorio_datos() -> PathBuf {
    plataforma_actual().directorio_datos()
}

/// Detecta el hardware del equipo actual con la configuración por defecto.
pub fn detectar_hardware() -> Hardware {
    detectar_hardware_con(&ConfiguracionHardware::por_defecto())
}

/// Lee el uso actual del equipo (CPU, GPU, RAM y ventilador si existe sensor).
pub fn metricas_equipo() -> MetricasEquipo {
    plataforma_actual().metricas_equipo()
}

/// Detecta el hardware del equipo actual con rutas y formatos de modelos propios.
pub fn detectar_hardware_con(config: &ConfiguracionHardware) -> Hardware {
    plataforma_actual().detectar_hardware(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_plataforma_actual_informa_su_sistema() {
        #[cfg(windows)]
        assert_eq!(sistema_actual(), Sistema::Windows);
    }

    #[test]
    fn el_nombre_equipo_no_esta_vacio() {
        assert!(!nombre_equipo().trim().is_empty());
    }

    #[test]
    fn la_carpeta_de_datos_termina_con_el_nombre_de_la_app() {
        let ruta = directorio_datos();
        assert!(
            ruta.ends_with(NOMBRE_APLICACION),
            "ruta: {}",
            ruta.display()
        );
    }

    #[test]
    fn la_plataforma_de_reserva_funciona_como_base() {
        let plataforma = Desconocido;
        assert_eq!(plataforma.sistema(), Sistema::Desconocido);
        assert!(!plataforma.nombre_equipo().trim().is_empty());
        assert!(plataforma.directorio_datos().ends_with(NOMBRE_APLICACION));
    }

    #[test]
    fn la_plataforma_de_reserva_no_inventa_hardware() {
        let hardware = Desconocido.detectar_hardware(&ConfiguracionHardware::por_defecto());
        assert_eq!(hardware.cpu, hardware::Detectado::NoSoportado);
        assert_eq!(hardware.memoria, hardware::Detectado::NoSoportado);
        assert_eq!(hardware.gpu, hardware::Detectado::NoSoportado);
    }
}
