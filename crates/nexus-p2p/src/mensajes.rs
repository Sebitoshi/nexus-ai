//! Mensajes entre nodos definidos con Protocol Buffers y su envío por TCP.
//!
//! Cada mensaje viaja con un prefijo de longitud de 4 bytes en orden big-endian.

use std::io;

use prost::Message;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Tipos generados por `prost` a partir de `proto/nexus.proto`.
pub mod proto {
    /// Paquete `nexus.v1`.
    pub mod v1 {
        include!(concat!(env!("OUT_DIR"), "/nexus.v1.rs"));
    }
}

/// Versión del protocolo entre nodos.
pub const VERSION_PROTOCOLO: u32 = 1;

/// Tamaño máximo de un mensaje (1 MiB). Evita reservar memoria sin límite.
pub const TAMANO_MAXIMO: usize = 1024 * 1024;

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
}
