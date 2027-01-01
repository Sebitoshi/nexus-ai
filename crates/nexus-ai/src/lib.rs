//! Motor de IA local para NEXUS AI.
//!
//! Primera versión: motor de texto que procesa tareas distribuidas sin dependencias
//! nativas. La inferencia real con llama.cpp queda pendiente; este módulo define la
//! abstracción (`MotorIA`) que permitirá sustituirlo sin cambiar el protocolo P2P.

use std::fmt;

/// Error del motor de IA.
#[derive(Debug)]
pub enum ErrorMotor {
    /// Tipo de tarea desconocido o no soportado.
    TareaNoSoportada(String),
    /// Carga inválida o vacía cuando se esperaba contenido.
    CargaInvalida(String),
}

impl fmt::Display for ErrorMotor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorMotor::TareaNoSoportada(tipo) => {
                write!(f, "tipo de tarea no soportado: {tipo}")
            }
            ErrorMotor::CargaInvalida(detalle) => write!(f, "carga inválida: {detalle}"),
        }
    }
}

impl std::error::Error for ErrorMotor {}

/// Abstracción del motor de IA local. Permite sustituir la implementación
/// (texto, llama.cpp, etc.) sin cambiar el código que ejecuta las tareas.
pub trait MotorIA {
    fn tokens(&self) -> Option<usize> {
        None
    }
    /// Tokens del último mensaje: `(entrada, salida)`. `None` si el motor no los cuenta.
    fn ultimos_tokens(&self) -> Option<(usize, usize)> {
        None
    }
    /// Ejecuta una tarea del tipo indicado sobre la carga y devuelve el resultado.
    fn ejecutar(&self, tipo: &str, carga: &[u8]) -> Result<Vec<u8>, ErrorMotor>;
}

/// Motor de texto local. Procesa cadenas UTF-8 y devuelve resultados en bytes.
/// No usa la red ni servicios externos.
#[derive(Debug, Default, Clone, Copy)]
pub struct MotorTexto;

impl MotorTexto {
    /// Crea el motor de texto.
    pub fn nuevo() -> Self {
        Self
    }
}

impl MotorIA for MotorTexto {
    fn ejecutar(&self, tipo: &str, carga: &[u8]) -> Result<Vec<u8>, ErrorMotor> {
        let texto = std::str::from_utf8(carga)
            .map_err(|_| ErrorMotor::CargaInvalida(String::from("la carga no es UTF-8 válido")))?;
        match tipo {
            "echo" => Ok(carga.to_vec()),
            "contar" => Ok(texto.chars().count().to_string().into_bytes()),
            "mayusculas" => Ok(texto.to_uppercase().into_bytes()),
            "minusculas" => Ok(texto.to_lowercase().into_bytes()),
            "invertir" => Ok(texto.chars().rev().collect::<String>().into_bytes()),
            "palabras" => Ok(texto.split_whitespace().count().to_string().into_bytes()),
            "resumir" => {
                // Resumen simple: primeras 8 palabras.
                let palabras: Vec<&str> = texto.split_whitespace().take(8).collect();
                if palabras.is_empty() {
                    return Err(ErrorMotor::CargaInvalida(String::from("texto vacío")));
                }
                Ok(palabras.join(" ").into_bytes())
            }
            otro => Err(ErrorMotor::TareaNoSoportada(String::from(otro))),
        }
    }
}

/// Ejecuta una tarea con el motor de texto por defecto.
pub fn ejecutar(tipo: &str, carga: &[u8]) -> Result<Vec<u8>, ErrorMotor> {
    MotorTexto.ejecutar(tipo, carga)
}

#[cfg(feature = "llama")]
use std::sync::OnceLock;

#[cfg(feature = "llama")]
static BACKEND_LLAMA: OnceLock<llama_cpp_2::llama_backend::LlamaBackend> = OnceLock::new();

#[cfg(feature = "llama")]
fn backend_llama() -> Result<&'static llama_cpp_2::llama_backend::LlamaBackend, ErrorMotor> {
    if let Some(b) = BACKEND_LLAMA.get() {
        return Ok(b);
    }
    let b = llama_cpp_2::llama_backend::LlamaBackend::init().map_err(|e| {
        ErrorMotor::CargaInvalida(format!("no se pudo iniciar el backend de llama.cpp: {e}"))
    })?;
    // Ignore the error if another thread initialized it first.
    let _ = BACKEND_LLAMA.set(b);
    BACKEND_LLAMA.get().ok_or_else(|| {
        ErrorMotor::CargaInvalida(String::from("backend de llama.cpp no disponible"))
    })
}

#[cfg(feature = "llama")]
/// Motor de IA basado en llama.cpp. Carga un modelo GGUF desde la ruta indicada
/// y genera texto a partir del prompt recibido como carga UTF-8.
pub struct MotorLlamaCpp {
    ruta_modelo: String,
    max_tokens: usize,
    generados: std::sync::atomic::AtomicUsize,
    entrada: std::sync::atomic::AtomicUsize,
}

#[cfg(feature = "llama")]
impl MotorLlamaCpp {
    /// Crea el motor con la ruta al archivo GGUF y un límite de tokens generados.
    pub fn nuevo(ruta_modelo: impl Into<String>, max_tokens: usize) -> Self {
        Self {
            ruta_modelo: ruta_modelo.into(),
            generados: Default::default(),
            entrada: Default::default(),
            max_tokens: if max_tokens == 0 { 128 } else { max_tokens },
        }
    }

    /// Crea el motor leyendo la ruta del modelo desde la variable de entorno
    /// `NEXUS_MODELO_LLAMA`. Devuelve error si no está definida.
    pub fn desde_entorno() -> Result<Self, ErrorMotor> {
        let ruta = std::env::var("NEXUS_MODELO_LLAMA").map_err(|_| {
            ErrorMotor::CargaInvalida(String::from(
                "variable de entorno NEXUS_MODELO_LLAMA no definida",
            ))
        })?;
        Ok(Self::nuevo(ruta, 128))
    }
}

#[cfg(feature = "llama")]
impl MotorIA for MotorLlamaCpp {
    fn tokens(&self) -> Option<usize> {
        Some(self.generados.load(std::sync::atomic::Ordering::Relaxed))
    }
    fn ultimos_tokens(&self) -> Option<(usize, usize)> {
        let entrada = self.entrada.load(std::sync::atomic::Ordering::Relaxed);
        if entrada == 0 {
            return None;
        }
        Some((
            entrada,
            self.generados.load(std::sync::atomic::Ordering::Relaxed),
        ))
    }
    fn ejecutar(&self, tipo: &str, carga: &[u8]) -> Result<Vec<u8>, ErrorMotor> {
        use llama_cpp_2::context::params::LlamaContextParams;
        use llama_cpp_2::llama_batch::LlamaBatch;
        use llama_cpp_2::model::params::LlamaModelParams;
        use llama_cpp_2::model::LlamaModel;
        use llama_cpp_2::sampling::LlamaSampler;

        let _ = tipo; // El tipo se ignora: la carga es el prompt.

        let prompt = std::str::from_utf8(carga)
            .map_err(|_| ErrorMotor::CargaInvalida(String::from("la carga no es UTF-8 válido")))?;
        if prompt.trim().is_empty() {
            return Err(ErrorMotor::CargaInvalida(String::from("prompt vacío")));
        }

        let backend = backend_llama()?;

        let model_params = LlamaModelParams::default();
        let model = LlamaModel::load_from_file(backend, &self.ruta_modelo, &model_params)
            .map_err(|e| ErrorMotor::CargaInvalida(format!("no se pudo cargar el modelo: {e}")))?;

        let vocab = model.vocab();
        let tokens = vocab.tokenize(prompt.as_bytes(), true, true);
        if tokens.is_empty() {
            return Err(ErrorMotor::CargaInvalida(String::from(
                "el prompt no produjo tokens",
            )));
        }

        // El contexto por defecto de llama.cpp es de 512 tokens (poco para el
        // agente de VS Code y para respuestas largas). Se ajusta al tamaño
        // necesario: entrada + tokens a generar, entre 2048 y 8192 tokens.
        const MIN_CTX: usize = 2048;
        const MAX_CTX: usize = 8192;
        const MARGEN: usize = 16;
        let tope = (model.n_ctx_train() as usize).clamp(512, MAX_CTX);
        let minimo = MIN_CTX.min(tope);
        let deseado = tokens
            .len()
            .saturating_add(self.max_tokens)
            .saturating_add(MARGEN + 16);
        let n_ctx = deseado
            .div_ceil(256)
            .saturating_mul(256)
            .clamp(minimo, tope);
        if tokens.len() + MARGEN > n_ctx {
            return Err(ErrorMotor::CargaInvalida(format!(
                "Mensaje demasiado largo para el contexto del modelo ({} tokens de entrada; máximo {n_ctx})",
                tokens.len()
            )));
        }
        let ctx_params = LlamaContextParams::default()
            .with_n_ctx(std::num::NonZeroU32::new(n_ctx as u32))
            .with_n_batch(n_ctx as u32);
        let mut ctx = model
            .new_context(backend, ctx_params)
            .map_err(|e| ErrorMotor::CargaInvalida(format!("no se pudo crear el contexto: {e}")))?;

        self.entrada
            .store(tokens.len(), std::sync::atomic::Ordering::Relaxed);
        self.generados
            .store(0, std::sync::atomic::Ordering::Relaxed);

        // Decodifica el prompt.
        let mut batch = LlamaBatch::get_one(&tokens)
            .map_err(|e| ErrorMotor::CargaInvalida(format!("error al crear el batch: {e}")))?;
        ctx.decode(&mut batch).map_err(|e| {
            ErrorMotor::CargaInvalida(format!("error al decodificar el prompt: {e}"))
        })?;

        let mut sampler = LlamaSampler::chain_simple([
            LlamaSampler::penalties(vocab.n_tokens(), 64, 1.15, 0.0, 0.0),
            LlamaSampler::top_k(40),
            LlamaSampler::top_p(0.9, 1),
            LlamaSampler::temp(0.65),
            LlamaSampler::dist(42),
        ]);
        let max_gen = self
            .max_tokens
            .min(n_ctx.saturating_sub(tokens.len() + MARGEN))
            .max(1);
        let mut output: Vec<u8> = Vec::new();
        let base = tokens.len() as i32;

        for i in 0..max_gen {
            let token = sampler.sample(&ctx, -1);
            if vocab.is_eog(token) {
                break;
            }
            let piece = vocab.token_to_piece(token, true, None);
            output.extend_from_slice(&piece);

            // Decodifica el token generado.
            let mut one = LlamaBatch::new(1, 1);
            one.add(token, base + i as i32, &[0], true)
                .map_err(|e| ErrorMotor::CargaInvalida(format!("error al añadir token: {e}")))?;
            ctx.decode(&mut one)
                .map_err(|e| ErrorMotor::CargaInvalida(format!("error al decodificar: {e}")))?;
            self.generados
                .store(i + 1, std::sync::atomic::Ordering::Relaxed);
        }

        Ok(output)
    }
}

#[cfg(feature = "llama")]
impl MotorIA for &'_ MotorLlamaCpp {
    fn ejecutar(&self, tipo: &str, carga: &[u8]) -> Result<Vec<u8>, ErrorMotor> {
        (*self).ejecutar(tipo, carga)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echo_devuelve_la_carga() {
        let motor = MotorTexto::nuevo();
        let carga = b"hola";
        assert_eq!(motor.ejecutar("echo", carga).unwrap(), carga);
    }

    #[test]
    fn contar_caracteres() {
        let motor = MotorTexto::nuevo();
        let resultado = motor.ejecutar("contar", b"hola").unwrap();
        assert_eq!(String::from_utf8_lossy(&resultado), "4");
    }

    #[test]
    fn contar_palabras() {
        let motor = MotorTexto::nuevo();
        let resultado = motor.ejecutar("palabras", b"hola mundo nexus").unwrap();
        assert_eq!(String::from_utf8_lossy(&resultado), "3");
    }

    #[test]
    fn mayusculas_y_minusculas() {
        let motor = MotorTexto::nuevo();
        assert_eq!(
            String::from_utf8_lossy(&motor.ejecutar("mayusculas", b"hola").unwrap()),
            "HOLA"
        );
        assert_eq!(
            String::from_utf8_lossy(&motor.ejecutar("minusculas", b"HOLA").unwrap()),
            "hola"
        );
    }

    #[test]
    fn invertir_texto() {
        let motor = MotorTexto::nuevo();
        assert_eq!(
            String::from_utf8_lossy(&motor.ejecutar("invertir", b"abc").unwrap()),
            "cba"
        );
    }

    #[test]
    fn resumir_toma_primeras_palabras() {
        let motor = MotorTexto::nuevo();
        let resultado = motor
            .ejecutar(
                "resumir",
                b"uno dos tres cuatro cinco seis siete ocho nueve diez",
            )
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&resultado),
            "uno dos tres cuatro cinco seis siete ocho"
        );
    }

    #[test]
    fn tipo_desconocido_da_error() {
        let motor = MotorTexto::nuevo();
        assert!(motor.ejecutar("inexistente", b"x").is_err());
    }

    #[test]
    fn carga_no_utf8_da_error() {
        let motor = MotorTexto::nuevo();
        assert!(motor.ejecutar("contar", &[0xff, 0xfe]).is_err());
    }

    #[test]
    fn funcion_ejecutar_funciona() {
        assert_eq!(
            String::from_utf8_lossy(&ejecutar("echo", b"x").unwrap()),
            "x"
        );
    }
}
