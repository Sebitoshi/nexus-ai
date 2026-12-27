//! Mensajes entre nodos definidos con Protocol Buffers y su envío por TCP.
//!
//! Cada mensaje viaja con un prefijo de longitud de 4 bytes en orden big-endian.

use std::io;

use prost::Message;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Tipos generados por `prost` a partir de `proto/nexus.proto`.
pub mod proto {
    /// Paquete `nexus.v1`.
    // El enum generado `Mensaje` incluye la respuesta con capacidades; el tamaño
    // no es un problema porque los mensajes se codifican y envían por TCP.
    #[allow(clippy::large_enum_variant)]
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/nexus.v1.rs"));
    }
}

/// Versión del protocolo entre nodos.
pub const VERSION_PROTOCOLO: u32 = 1;

/// Tamaño máximo de un mensaje (1 MiB). Evita reservar memoria sin límite.
pub const TAMANO_MAXIMO: usize = 1024 * 1024;

/// Tamaño máximo de un nombre enviado por la red.
pub const MAXIMO_NOMBRE: usize = 128;
/// Tamaño máximo de una unidad.
pub const MAXIMO_UNIDAD: usize = 16;
/// Cantidad máxima de GPUs en un mensaje de capacidades.
pub const MAXIMO_GPUS: usize = 16;
/// Cantidad máxima de modelos en un mensaje de capacidades.
pub const MAXIMO_MODELOS: usize = 256;
/// Cantidad máxima de recursos en cada lista.
pub const MAXIMO_RECURSOS: usize = 512;
/// Tamaño máximo del tipo de tarea.
pub const MAXIMO_TIPO_TAREA: usize = 64;
/// Tamaño máximo del texto de error de una tarea.
pub const MAXIMO_ERROR_TAREA: usize = 256;

/// Escribe un mensaje con prefijo de longitud.
pub async fn escribir_mensaje<W>(escritor: &mut W, mensaje: &proto::v1::Mensaje) -> io::Result<()>
where
    W: AsyncWrite + Unpin,
{
    let bytes = mensaje.encode_to_vec();
    if bytes.is_empty() || bytes.len() > TAMANO_MAXIMO {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "tamaño de mensaje inválido",
        ));
    }
    escritor
        .write_all(&(bytes.len() as u32).to_be_bytes())
        .await?;
    escritor.write_all(&bytes).await?;
    escritor.flush().await
}

/// Lee un mensaje con prefijo de longitud.
pub async fn leer_mensaje<R>(lector: &mut R) -> io::Result<proto::v1::Mensaje>
where
    R: AsyncRead + Unpin,
{
    let mut largo = [0u8; 4];
    lector.read_exact(&mut largo).await?;
    let tamanio = u32::from_be_bytes(largo) as usize;
    if tamanio == 0 || tamanio > TAMANO_MAXIMO {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "tamaño de mensaje inválido",
        ));
    }
    let mut datos = vec![0u8; tamanio];
    lector.read_exact(&mut datos).await?;
    proto::v1::Mensaje::decode(&datos[..])
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn invalido(detalle: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, detalle.to_string())
}

fn validar_texto(valor: &str, maximo: usize, campo: &str) -> io::Result<()> {
    if valor.len() > maximo || valor.chars().any(char::is_control) {
        return Err(invalido(&format!("{campo} inválido")));
    }
    Ok(())
}

fn validar_recurso(recurso: &proto::v1::Recurso) -> io::Result<()> {
    let tipo_valido = recurso.tipo == proto::v1::TipoRecurso::Cpu as i32
        || recurso.tipo == proto::v1::TipoRecurso::Gpu as i32
        || recurso.tipo == proto::v1::TipoRecurso::Memoria as i32
        || recurso.tipo == proto::v1::TipoRecurso::Disco as i32
        || recurso.tipo == proto::v1::TipoRecurso::Modelo as i32;
    if !tipo_valido {
        return Err(invalido("tipo de recurso desconocido"));
    }
    if recurso.nombre.trim().is_empty() {
        return Err(invalido("recurso sin nombre"));
    }
    validar_texto(&recurso.nombre, MAXIMO_NOMBRE, "nombre de recurso")?;
    if !recurso.cantidad.is_finite() || recurso.cantidad < 0.0 {
        return Err(invalido("cantidad de recurso inválida"));
    }
    validar_texto(&recurso.unidad, MAXIMO_UNIDAD, "unidad de recurso")?;
    Ok(())
}

fn validar_recursos(recursos: &[proto::v1::Recurso]) -> io::Result<()> {
    if recursos.len() > MAXIMO_RECURSOS {
        return Err(invalido("demasiados recursos"));
    }
    for recurso in recursos {
        validar_recurso(recurso)?;
    }
    Ok(())
}

/// Valida las capacidades resumidas que envía otro nodo.
pub fn validar_capacidades(capacidades: &proto::v1::CapacidadesNodo) -> io::Result<()> {
    if capacidades.id_nodo.trim().is_empty() {
        return Err(invalido("capacidades sin id de nodo"));
    }
    validar_texto(&capacidades.id_nodo, MAXIMO_NOMBRE, "id de nodo")?;
    if capacidades.version_protocolo != VERSION_PROTOCOLO {
        return Err(invalido("versión de protocolo distinta en capacidades"));
    }
    let estado = capacidades.estado;
    if estado != proto::v1::EstadoNodo::Detenido as i32
        && estado != proto::v1::EstadoNodo::Activo as i32
    {
        return Err(invalido("estado de nodo inválido"));
    }
    if capacidades.cpu_detectada {
        let Some(cpu) = &capacidades.cpu else {
            return Err(invalido("CPU detectada sin datos"));
        };
        validar_texto(&cpu.nombre, MAXIMO_NOMBRE, "nombre de CPU")?;
        if cpu.nucleos_logicos == 0 && cpu.nucleos_fisicos == 0 {
            return Err(invalido("CPU sin núcleos"));
        }
        if cpu.nucleos_fisicos_conocidos && cpu.nucleos_fisicos > cpu.nucleos_logicos {
            return Err(invalido("núcleos físicos mayores que los lógicos"));
        }
    } else if capacidades.cpu.is_some() {
        return Err(invalido("datos de CPU sin marcar como detectada"));
    }
    if capacidades.memoria_detectada {
        let Some(memoria) = &capacidades.memoria else {
            return Err(invalido("memoria detectada sin datos"));
        };
        if memoria.disponible_bytes > memoria.total_bytes {
            return Err(invalido("memoria disponible mayor que la total"));
        }
        if memoria.usada_bytes > memoria.total_bytes {
            return Err(invalido("memoria usada mayor que la total"));
        }
    } else if capacidades.memoria.is_some() {
        return Err(invalido("datos de memoria sin marcar como detectados"));
    }
    if capacidades.almacenamiento_detectado {
        let Some(almacenamiento) = &capacidades.almacenamiento else {
            return Err(invalido("almacenamiento detectado sin datos"));
        };
        if almacenamiento.disponible_bytes > almacenamiento.total_bytes {
            return Err(invalido("almacenamiento disponible mayor que el total"));
        }
    } else if capacidades.almacenamiento.is_some() {
        return Err(invalido(
            "datos de almacenamiento sin marcar como detectados",
        ));
    }
    if capacidades.gpus.len() > MAXIMO_GPUS {
        return Err(invalido("demasiadas GPUs"));
    }
    if !capacidades.gpu_detectada && !capacidades.gpus.is_empty() {
        return Err(invalido("GPUs sin marcar como detectadas"));
    }
    for gpu in &capacidades.gpus {
        if gpu.modelo.trim().is_empty() {
            return Err(invalido("GPU sin modelo"));
        }
        validar_texto(&gpu.modelo, MAXIMO_NOMBRE, "modelo de GPU")?;
        if !gpu.fabricante.is_empty() {
            validar_texto(&gpu.fabricante, MAXIMO_NOMBRE, "fabricante de GPU")?;
        }
    }
    if capacidades.modelos.len() > MAXIMO_MODELOS {
        return Err(invalido("demasiados modelos"));
    }
    if !capacidades.modelos_detectados && !capacidades.modelos.is_empty() {
        return Err(invalido("modelos sin marcar como detectados"));
    }
    for modelo in &capacidades.modelos {
        if modelo.nombre.trim().is_empty() {
            return Err(invalido("modelo sin nombre"));
        }
        validar_texto(&modelo.nombre, MAXIMO_NOMBRE, "nombre de modelo")?;
        validar_texto(&modelo.formato, MAXIMO_UNIDAD, "formato de modelo")?;
        if modelo.nombre.contains(['/', '\\']) {
            return Err(invalido("el nombre del modelo parece una ruta"));
        }
    }
    validar_recursos(&capacidades.recursos_disponibles)?;
    validar_recursos(&capacidades.recursos_autorizados)?;
    Ok(())
}

/// Valida la respuesta de recursos recibida de otro nodo. Limita tamaños, revisa
/// coherencia (sin autorización no hay recursos ni capacidades) y rechaza datos inválidos.
pub fn validar_respuesta(respuesta: &proto::v1::RespuestaRecursos) -> io::Result<()> {
    if respuesta.id_nodo.trim().is_empty() {
        return Err(invalido("respuesta sin id de nodo"));
    }
    validar_texto(&respuesta.id_nodo, MAXIMO_NOMBRE, "id de nodo")?;
    validar_recursos(&respuesta.recursos)?;
    validar_recursos(&respuesta.recursos_disponibles)?;
    if !respuesta.autorizado {
        if !respuesta.recursos.is_empty() || !respuesta.recursos_disponibles.is_empty() {
            return Err(invalido("nodo sin autorización informó recursos"));
        }
        if respuesta.capacidades.is_some() {
            return Err(invalido("nodo sin autorización informó capacidades"));
        }
    }
    if let Some(capacidades) = &respuesta.capacidades {
        validar_capacidades(capacidades)?;
        if capacidades.id_nodo != respuesta.id_nodo {
            return Err(invalido("el id de las capacidades no coincide"));
        }
    }
    Ok(())
}

/// Valida una solicitud de tarea recibida de otro nodo.
pub fn validar_solicitud_tarea(tarea: &proto::v1::SolicitudTarea) -> io::Result<()> {
    if tarea.id_tarea.trim().is_empty() {
        return Err(invalido("solicitud de tarea sin id"));
    }
    validar_texto(&tarea.id_tarea, MAXIMO_NOMBRE, "id de tarea")?;
    if tarea.id_nodo_origen.trim().is_empty() {
        return Err(invalido("solicitud de tarea sin nodo de origen"));
    }
    validar_texto(&tarea.id_nodo_origen, MAXIMO_NOMBRE, "id de nodo de origen")?;
    if tarea.tipo.trim().is_empty() {
        return Err(invalido("solicitud de tarea sin tipo"));
    }
    validar_texto(&tarea.tipo, MAXIMO_TIPO_TAREA, "tipo de tarea")?;
    if tarea.carga.len() > TAMANO_MAXIMO {
        return Err(invalido("carga de tarea demasiado grande"));
    }
    Ok(())
}

/// Valida una respuesta de tarea recibida de otro nodo.
pub fn validar_respuesta_tarea(respuesta: &proto::v1::RespuestaTarea) -> io::Result<()> {
    if respuesta.id_tarea.trim().is_empty() {
        return Err(invalido("respuesta de tarea sin id"));
    }
    validar_texto(&respuesta.id_tarea, MAXIMO_NOMBRE, "id de tarea")?;
    if respuesta.id_nodo_ejecutor.trim().is_empty() {
        return Err(invalido("respuesta de tarea sin ejecutor"));
    }
    validar_texto(&respuesta.id_nodo_ejecutor, MAXIMO_NOMBRE, "id de ejecutor")?;
    if respuesta.resultado.len() > TAMANO_MAXIMO {
        return Err(invalido("resultado de tarea demasiado grande"));
    }
    if respuesta.error.len() > MAXIMO_ERROR_TAREA {
        return Err(invalido("error de tarea demasiado largo"));
    }
    if !respuesta.aceptada && respuesta.completada {
        return Err(invalido("tarea no aceptada pero marcada como completada"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mensaje_ida_y_vuelta_con_protobuf() {
        let original = proto::v1::Mensaje {
            contenido: Some(proto::v1::mensaje::Contenido::Latido(proto::v1::Latido {
                id_nodo: "nodo-a".into(),
                marca_tiempo_ms: 1234,
            })),
        };
        let mut buffer: Vec<u8> = Vec::new();
        escribir_mensaje(&mut buffer, &original).await.unwrap();
        let recibido = leer_mensaje(&mut buffer.as_slice()).await.unwrap();
        assert_eq!(recibido, original);
    }

    fn recurso_cpu() -> proto::v1::Recurso {
        proto::v1::Recurso {
            tipo: proto::v1::TipoRecurso::Cpu as i32,
            nombre: "CPU".into(),
            cantidad: 2.0,
            unidad: "nucleos".into(),
        }
    }

    fn respuesta_valida() -> proto::v1::RespuestaRecursos {
        proto::v1::RespuestaRecursos {
            id_nodo: "nodo-a".into(),
            autorizado: true,
            recursos: vec![recurso_cpu()],
            recursos_disponibles: vec![recurso_cpu()],
            capacidades: Some(proto::v1::CapacidadesNodo {
                id_nodo: "nodo-a".into(),
                version_protocolo: VERSION_PROTOCOLO,
                estado: proto::v1::EstadoNodo::Activo as i32,
                cpu_detectada: true,
                cpu: Some(proto::v1::CapacidadCpu {
                    nombre: "CPU de prueba".into(),
                    nucleos_fisicos: 4,
                    nucleos_fisicos_conocidos: true,
                    nucleos_logicos: 8,
                }),
                memoria_detectada: true,
                memoria: Some(proto::v1::CapacidadMemoria {
                    total_bytes: 16_000,
                    disponible_bytes: 8_000,
                    usada_bytes: 8_000,
                }),
                almacenamiento_detectado: false,
                gpu_detectada: false,
                modelos_detectados: false,
                recursos_disponibles: vec![recurso_cpu()],
                recursos_autorizados: vec![recurso_cpu()],
                ..Default::default()
            }),
        }
    }

    #[test]
    fn acepta_respuesta_valida() {
        assert!(validar_respuesta(&respuesta_valida()).is_ok());
    }

    #[test]
    fn rechaza_respuesta_con_recursos_sin_autorizacion() {
        let mut respuesta = respuesta_valida();
        respuesta.autorizado = false;
        assert_eq!(
            validar_respuesta(&respuesta).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        respuesta.recursos.clear();
        respuesta.recursos_disponibles.clear();
        assert!(
            validar_respuesta(&respuesta).is_err(),
            "capacidades sin permiso"
        );
        respuesta.capacidades = None;
        assert!(validar_respuesta(&respuesta).is_ok());
    }

    #[test]
    fn rechaza_cantidades_y_nombres_invalidos() {
        let mut respuesta = respuesta_valida();
        respuesta.recursos[0].cantidad = f64::NAN;
        assert!(validar_respuesta(&respuesta).is_err());
        respuesta.recursos[0].cantidad = -1.0;
        assert!(validar_respuesta(&respuesta).is_err());
        respuesta.recursos[0].cantidad = 1.0;
        respuesta.recursos[0].nombre = "x".repeat(MAXIMO_NOMBRE + 1);
        assert!(validar_respuesta(&respuesta).is_err());
        respuesta.recursos[0].nombre = "CPU\n".into();
        assert!(validar_respuesta(&respuesta).is_err());
        respuesta.recursos[0].nombre = String::new();
        assert!(validar_respuesta(&respuesta).is_err());
        respuesta.recursos[0].tipo = 99;
        assert!(validar_respuesta(&respuesta).is_err());
    }

    #[test]
    fn rechaza_capacidades_incompletas_o_incoherentes() {
        let base = respuesta_valida();

        let mut version = base.clone();
        version.capacidades.as_mut().unwrap().version_protocolo = 99;
        assert!(validar_respuesta(&version).is_err());

        let mut otro_id = base.clone();
        otro_id.capacidades.as_mut().unwrap().id_nodo = "nodo-b".into();
        assert!(validar_respuesta(&otro_id).is_err());

        let mut estado = base.clone();
        estado.capacidades.as_mut().unwrap().estado = 0;
        assert!(validar_respuesta(&estado).is_err());

        let mut cpu_sin_datos = base.clone();
        cpu_sin_datos.capacidades.as_mut().unwrap().cpu = None;
        assert!(validar_respuesta(&cpu_sin_datos).is_err());

        let mut memoria_imposible = base.clone();
        memoria_imposible
            .capacidades
            .as_mut()
            .unwrap()
            .memoria
            .as_mut()
            .unwrap()
            .disponible_bytes = 99_999;
        assert!(validar_respuesta(&memoria_imposible).is_err());

        let mut ruta_modelo = base.clone();
        let caps = ruta_modelo.capacidades.as_mut().unwrap();
        caps.modelos_detectados = true;
        caps.modelos.push(proto::v1::CapacidadModelo {
            nombre: "C:\\usuarios\\privado\\modelo.gguf".into(),
            formato: "gguf".into(),
            tamano_bytes: 10,
        });
        assert!(validar_respuesta(&ruta_modelo).is_err());

        let mut demasiadas_gpus = base.clone();
        let caps = demasiadas_gpus.capacidades.as_mut().unwrap();
        caps.gpu_detectada = true;
        caps.gpus = vec![
            proto::v1::CapacidadGpu {
                fabricante: String::new(),
                modelo: "GPU".into(),
                memoria_bytes: 0,
            };
            MAXIMO_GPUS + 1
        ];
        assert!(validar_respuesta(&demasiadas_gpus).is_err());

        let mut demasiados_recursos = base;
        demasiados_recursos.recursos_disponibles = vec![recurso_cpu(); MAXIMO_RECURSOS + 1];
        assert!(validar_respuesta(&demasiados_recursos).is_err());
    }

    #[test]
    fn rechaza_ids_invalidos_o_vacios() {
        let mut sin_id = respuesta_valida();
        sin_id.id_nodo = "   ".into();
        assert!(validar_respuesta(&sin_id).is_err());

        let mut largo = respuesta_valida();
        largo.id_nodo = "n".repeat(MAXIMO_NOMBRE + 1);
        assert!(validar_respuesta(&largo).is_err());
    }

    #[test]
    fn acepta_solicitud_tarea_valida() {
        let tarea = proto::v1::SolicitudTarea {
            id_tarea: "tarea-1".into(),
            id_nodo_origen: "nodo-a".into(),
            tipo: "echo".into(),
            carga: vec![1, 2, 3],
            cpu_requerida: 1,
            memoria_requerida_mb: 64,
        };
        assert!(validar_solicitud_tarea(&tarea).is_ok());
    }

    #[test]
    fn rechaza_solicitud_tarea_invalida() {
        let mut tarea = proto::v1::SolicitudTarea {
            id_tarea: "tarea-1".into(),
            id_nodo_origen: "nodo-a".into(),
            tipo: "echo".into(),
            carga: Vec::new(),
            cpu_requerida: 0,
            memoria_requerida_mb: 0,
        };
        tarea.id_tarea = String::new();
        assert!(validar_solicitud_tarea(&tarea).is_err());
        tarea.id_tarea = "tarea-1".into();
        tarea.tipo = String::new();
        assert!(validar_solicitud_tarea(&tarea).is_err());
        tarea.tipo = "t".repeat(MAXIMO_TIPO_TAREA + 1);
        assert!(validar_solicitud_tarea(&tarea).is_err());
    }

    #[test]
    fn acepta_respuesta_tarea_valida() {
        let respuesta = proto::v1::RespuestaTarea {
            id_tarea: "tarea-1".into(),
            id_nodo_ejecutor: "nodo-b".into(),
            aceptada: true,
            completada: true,
            resultado: vec![1, 2, 3],
            error: String::new(),
        };
        assert!(validar_respuesta_tarea(&respuesta).is_ok());
    }

    #[test]
    fn rechaza_respuesta_tarea_incoherente() {
        let respuesta = proto::v1::RespuestaTarea {
            id_tarea: "tarea-1".into(),
            id_nodo_ejecutor: "nodo-b".into(),
            aceptada: false,
            completada: true,
            resultado: Vec::new(),
            error: String::new(),
        };
        assert!(validar_respuesta_tarea(&respuesta).is_err());
    }
}
