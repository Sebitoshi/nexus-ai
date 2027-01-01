//! Tipos de detección de hardware y detección de modelos locales.
//!
//! Regla: si un dato no se puede detectar, no se inventa. Se devuelve un estado
//! explícito: [`Detectado::NoSoportado`], [`Detectado::NoDisponible`] o
//! [`Detectado::Desconocido`].
//!
//! Este módulo no contiene código específico de Windows: los tipos son comunes y
//! cada implementación de [`crate::Plataforma`] llena el [`Hardware`] a su manera.

use std::path::{Path, PathBuf};

use crate::directorio_datos;

/// Resultado de una detección. Nunca inventa datos: si falla, indica por qué.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detectado<T> {
    /// El dato se detectó correctamente.
    Disponible(T),
    /// El sistema operativo no permite detectar este dato.
    NoSoportado,
    /// El dato existe en la API, pero no está disponible ahora (sin GPU, sin sensores, error).
    NoDisponible,
    /// El dato no se pudo determinar y no hay más información.
    Desconocido,
}

/// Estado resumido de una detección, sin el valor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDeteccion {
    Disponible,
    NoSoportado,
    NoDisponible,
    Desconocido,
}

impl EstadoDeteccion {
    /// Texto para mostrar al usuario.
    pub fn como_texto(self) -> &'static str {
        match self {
            EstadoDeteccion::Disponible => "Disponible",
            EstadoDeteccion::NoSoportado => "No soportado",
            EstadoDeteccion::NoDisponible => "No disponible",
            EstadoDeteccion::Desconocido => "Desconocido",
        }
    }
}

impl<T> Detectado<T> {
    /// Devuelve el valor solo si la detección fue correcta.
    pub fn valor(&self) -> Option<&T> {
        match self {
            Detectado::Disponible(valor) => Some(valor),
            _ => None,
        }
    }

    /// Devuelve `true` si hay un valor detectado.
    pub fn esta_disponible(&self) -> bool {
        matches!(self, Detectado::Disponible(_))
    }

    /// Estado de la detección.
    pub fn estado(&self) -> EstadoDeteccion {
        match self {
            Detectado::Disponible(_) => EstadoDeteccion::Disponible,
            Detectado::NoSoportado => EstadoDeteccion::NoSoportado,
            Detectado::NoDisponible => EstadoDeteccion::NoDisponible,
            Detectado::Desconocido => EstadoDeteccion::Desconocido,
        }
    }
}

/// Procesador detectado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuInfo {
    /// Nombre comercial del procesador.
    pub nombre: String,
    /// Núcleos físicos, si el sistema lo informa.
    pub nucleos_fisicos: Option<u32>,
    /// Núcleos lógicos (hilos).
    pub nucleos_logicos: u32,
}

/// Memoria RAM física detectada. No incluye memoria virtual ni archivo de paginación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoriaInfo {
    pub total_bytes: u64,
    pub disponible_bytes: u64,
    pub usada_bytes: u64,
}

/// Unidad de almacenamiento detectada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnidadInfo {
    pub nombre: String,
    pub punto_montaje: String,
    pub sistema_archivos: Option<String>,
    pub total_bytes: u64,
    pub disponible_bytes: u64,
    pub removible: bool,
}

/// GPU detectada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuInfo {
    pub fabricante: Option<String>,
    pub modelo: String,
    /// Memoria de la GPU, si la API la informa (en Windows suele estar limitada a 4 GiB).
    pub memoria_bytes: Option<u64>,
}

/// Modelo de IA local detectado. No incluye la ruta del archivo para no filtrar datos personales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeloLocal {
    /// Nombre del archivo del modelo (sin carpeta).
    pub nombre: String,
    /// Extensión reconocida en minúsculas (por ejemplo `gguf`).
    pub formato: String,
    pub tamano_bytes: u64,
}

/// Resumen del hardware detectado en el equipo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hardware {
    pub cpu: Detectado<CpuInfo>,
    pub memoria: Detectado<MemoriaInfo>,
    pub almacenamiento: Detectado<Vec<UnidadInfo>>,
    pub gpu: Detectado<Vec<GpuInfo>>,
    pub modelos: Detectado<Vec<ModeloLocal>>,
}

/// Uso actual de los recursos del equipo para el panel de inicio.
/// Si un dato no se puede leer, queda en `None`; no se inventa.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MetricasEquipo {
    pub cpu_porciento: Option<f32>,
    pub gpu_porciento: Option<f32>,
    pub ram_porciento: Option<f32>,
    pub ventilador_rpm: Option<u32>,
}

impl Hardware {
    /// Hardware sin ningún dato detectado (para cuando la detección no está disponible).
    pub fn vacio() -> Self {
        Self {
            cpu: Detectado::NoDisponible,
            memoria: Detectado::NoDisponible,
            almacenamiento: Detectado::NoDisponible,
            gpu: Detectado::NoDisponible,
            modelos: Detectado::NoDisponible,
        }
    }
}

/// Extensiones de archivo de modelos reconocidas por defecto.
pub const EXTENSIONES_MODELOS: &[&str] = &["gguf", "ggml", "safetensors"];

/// Profundidad máxima de carpetas que se recorren al buscar modelos.
pub const PROFUNDIDAD_MAXIMA_MODELOS: usize = 2;

/// Cantidad máxima de modelos que se listan.
pub const MAXIMO_MODELOS: usize = 256;

/// Variable de entorno con rutas de modelos separadas por `;`.
pub const VARIABLE_RUTAS_MODELOS: &str = "NEXUS_RUTAS_MODELOS";

/// Rutas y formatos configurables para detectar modelos locales.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfiguracionHardware {
    pub rutas_modelos: Vec<PathBuf>,
    pub extensiones_modelos: Vec<String>,
}

impl Default for ConfiguracionHardware {
    fn default() -> Self {
        Self::por_defecto()
    }
}

impl ConfiguracionHardware {
    /// Configuración por defecto: variable `NEXUS_RUTAS_MODELOS` o, si no está,
    /// la carpeta `<directorio_datos>/modelos`. Formatos: `gguf`, `ggml`, `safetensors`.
    pub fn por_defecto() -> Self {
        let mut rutas = Vec::new();
        if let Ok(valor) = std::env::var(VARIABLE_RUTAS_MODELOS) {
            for parte in valor.split(';') {
                let parte = parte.trim();
                if !parte.is_empty() {
                    rutas.push(PathBuf::from(parte));
                }
            }
        }
        if rutas.is_empty() {
            rutas.push(directorio_datos().join("modelos"));
        }
        Self {
            rutas_modelos: rutas,
            extensiones_modelos: EXTENSIONES_MODELOS
                .iter()
                .map(|extension| String::from(*extension))
                .collect(),
        }
    }

    /// Configuración con rutas propias y los formatos por defecto. Útil en pruebas.
    pub fn con_rutas(rutas: Vec<PathBuf>) -> Self {
        Self {
            rutas_modelos: rutas,
            extensiones_modelos: EXTENSIONES_MODELOS
                .iter()
                .map(|extension| String::from(*extension))
                .collect(),
        }
    }
}

/// Busca archivos de modelos en las carpetas configuradas.
///
/// - Si ninguna carpeta configurada existe: `NoDisponible`.
/// - Si alguna existe: `Disponible` con la lista (puede estar vacía).
/// - No recorre más de [`PROFUNDIDAD_MAXIMA_MODELOS`] niveles ni lista más de [`MAXIMO_MODELOS`].
pub fn detectar_modelos(config: &ConfiguracionHardware) -> Detectado<Vec<ModeloLocal>> {
    let existentes: Vec<&PathBuf> = config
        .rutas_modelos
        .iter()
        .filter(|ruta| ruta.is_dir())
        .collect();
    if existentes.is_empty() {
        return Detectado::NoDisponible;
    }

    let mut modelos = Vec::new();
    for raiz in existentes {
        let mut pendientes: Vec<(PathBuf, usize)> = vec![(raiz.clone(), 0)];
        while let Some((carpeta, profundidad)) = pendientes.pop() {
            let Ok(entradas) = std::fs::read_dir(&carpeta) else {
                continue;
            };
            for entrada in entradas.flatten() {
                if modelos.len() >= MAXIMO_MODELOS {
                    break;
                }
                let ruta = entrada.path();
                if ruta.is_dir() {
                    if profundidad < PROFUNDIDAD_MAXIMA_MODELOS {
                        pendientes.push((ruta, profundidad + 1));
                    }
                    continue;
                }
                if let Some(modelo) = modelo_de_archivo(&ruta, &config.extensiones_modelos) {
                    modelos.push(modelo);
                }
            }
        }
    }
    modelos.sort_by(|a, b| {
        a.nombre
            .to_lowercase()
            .cmp(&b.nombre.to_lowercase())
            .then_with(|| a.tamano_bytes.cmp(&b.tamano_bytes))
    });
    Detectado::Disponible(modelos)
}

fn modelo_de_archivo(ruta: &Path, extensiones: &[String]) -> Option<ModeloLocal> {
    let extension = ruta.extension()?.to_str()?.to_ascii_lowercase();
    if !extensiones
        .iter()
        .any(|permitida| permitida.eq_ignore_ascii_case(&extension))
    {
        return None;
    }
    let nombre = ruta.file_name()?.to_str()?.to_string();
    let tamano_bytes = std::fs::metadata(ruta).map(|m| m.len()).unwrap_or(0);
    Some(ModeloLocal {
        nombre,
        formato: extension,
        tamano_bytes,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    fn carpeta_de_prueba() -> PathBuf {
        static CONTADOR: AtomicU32 = AtomicU32::new(0);
        std::env::temp_dir().join(format!(
            "nexus-platform-modelos-{}-{}",
            std::process::id(),
            CONTADOR.fetch_add(1, Ordering::SeqCst)
        ))
    }

    #[test]
    fn sin_carpetas_de_modelos_devuelve_no_disponible() {
        let config = ConfiguracionHardware::con_rutas(vec![PathBuf::from(
            "C:/ruta/que/no/existe/nexus-prueba",
        )]);
        assert_eq!(detectar_modelos(&config), Detectado::NoDisponible);
    }

    #[test]
    fn detecta_modelos_por_extension_en_carpetas_configuradas() {
        let raiz = carpeta_de_prueba();
        let sub = raiz.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(raiz.join("llama-3.gguf"), b"datos").unwrap();
        std::fs::write(sub.join("Modelo.SafeTensors"), b"12345").unwrap();
        std::fs::write(raiz.join("notas.txt"), b"no es modelo").unwrap();
        std::fs::write(raiz.join("poco-ggml"), b"sin extension").unwrap();

        let detectado = detectar_modelos(&ConfiguracionHardware::con_rutas(vec![raiz.clone()]));

        let modelos = detectado.valor().expect("debía detectar modelos");
        assert_eq!(modelos.len(), 2);
        assert_eq!(modelos[0].nombre, "llama-3.gguf");
        assert_eq!(modelos[0].formato, "gguf");
        assert_eq!(modelos[0].tamano_bytes, 5);
        assert_eq!(modelos[1].nombre, "Modelo.SafeTensors");
        assert_eq!(modelos[1].formato, "safetensors");
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn el_estado_de_deteccion_no_esta_disponible_sin_valor() {
        let sin: Detectado<u32> = Detectado::NoSoportado;
        assert_eq!(sin.valor(), None);
        assert!(!sin.esta_disponible());
        assert_eq!(sin.estado(), EstadoDeteccion::NoSoportado);
        assert_eq!(Detectado::<u32>::Disponible(7).valor(), Some(&7));
        assert_eq!(
            Detectado::<u32>::Desconocido.estado().como_texto(),
            "Desconocido"
        );
    }
}
