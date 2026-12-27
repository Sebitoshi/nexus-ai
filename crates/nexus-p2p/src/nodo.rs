//! Nodo P2P de la primera versión: saludo y consulta de recursos por TCP en la LAN.
//!
//! Principio fundamental: el nodo solo informa recursos si su propietario dio
//! autorización explícita. Sin autorización, responde `autorizado = false` y sin recursos.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;

use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use crate::mensajes::{escribir_mensaje, leer_mensaje, proto::v1, VERSION_PROTOCOLO};

/// Nodo P2P. No comparte recursos hasta que se llama a [`NodoP2p::autorizar`].
#[derive(Debug, Clone)]
pub struct NodoP2p {
    id: String,
    nombre_equipo: String,
    autorizado: bool,
    recursos: Vec<v1::Recurso>,
}

impl NodoP2p {
    /// Crea un nodo sin autorización para compartir recursos.
    pub fn nuevo(id: impl Into<String>, nombre_equipo: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            nombre_equipo: nombre_equipo.into(),
            autorizado: false,
            recursos: Vec::new(),
        }
    }

    /// El propietario autoriza compartir los recursos indicados.
    pub fn autorizar(mut self, recursos: Vec<v1::Recurso>) -> Self {
        self.autorizado = true;
        self.recursos = recursos;
        self
    }

    /// Identificador del nodo.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Nombre del equipo dueño del nodo.
    pub fn nombre_equipo(&self) -> &str {
        &self.nombre_equipo
    }

    /// Devuelve `true` solo si el propietario autorizó compartir recursos.
    pub fn autorizado(&self) -> bool {
        self.autorizado
    }

    /// Escucha conexiones en la dirección indicada y atiende a cada nodo.
    pub async fn escuchar(self, direccion: &str) -> io::Result<ServidorNodo> {
        let escucha = TcpListener::bind(direccion).await?;
        let direccion_local = escucha.local_addr()?;
        let nodo = Arc::new(self);
        let tarea = tokio::spawn(async move {
            while let Ok((flujo, _)) = escucha.accept().await {
                let nodo = Arc::clone(&nodo);
                tokio::spawn(async move {
                    let _ = atender_conexion(nodo, flujo).await;
                });
            }
        });
        Ok(ServidorNodo {
            direccion: direccion_local,
            tarea,
        })
    }

    /// Se conecta a otro nodo, intercambia saludos y pide sus recursos.
    pub async fn conectar(&self, direccion: SocketAddr) -> io::Result<v1::RespuestaRecursos> {
        let mut flujo = TcpStream::connect(direccion).await?;

        let saludo = v1::Mensaje {
            contenido: Some(v1::mensaje::Contenido::Saludo(self.saludo())),
        };
        escribir_mensaje(&mut flujo, &saludo).await?;

        let recibido = leer_mensaje(&mut flujo).await?;
        match recibido.contenido {
            Some(v1::mensaje::Contenido::Saludo(saludo_remoto)) => {
                if saludo_remoto.version_protocolo != VERSION_PROTOCOLO {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "versión de protocolo distinta",
                    ));
                }
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "se esperaba un saludo",
                ))
            }
        }

        let solicitud = v1::Mensaje {
            contenido: Some(v1::mensaje::Contenido::SolicitudRecursos(
                v1::SolicitudRecursos {
                    id_nodo: self.id.clone(),
                },
            )),
        };
        escribir_mensaje(&mut flujo, &solicitud).await?;

        let recibido = leer_mensaje(&mut flujo).await?;
        match recibido.contenido {
            Some(v1::mensaje::Contenido::RespuestaRecursos(respuesta)) => Ok(respuesta),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "se esperaba una respuesta de recursos",
            )),
        }
    }

    fn saludo(&self) -> v1::Saludo {
        v1::Saludo {
            version_protocolo: VERSION_PROTOCOLO,
            id_nodo: self.id.clone(),
            nombre_equipo: self.nombre_equipo.clone(),
        }
    }
}

async fn atender_conexion(nodo: Arc<NodoP2p>, mut flujo: TcpStream) -> io::Result<()> {
    let mensaje = leer_mensaje(&mut flujo).await?;
    match mensaje.contenido {
        Some(v1::mensaje::Contenido::Saludo(saludo)) => {
            if saludo.version_protocolo != VERSION_PROTOCOLO {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "versión de protocolo distinta",
                ));
            }
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "se esperaba un saludo",
            ))
        }
    }

    let saludo = v1::Mensaje {
        contenido: Some(v1::mensaje::Contenido::Saludo(nodo.saludo())),
    };
    escribir_mensaje(&mut flujo, &saludo).await?;

    let solicitud = leer_mensaje(&mut flujo).await?;
    match solicitud.contenido {
        Some(v1::mensaje::Contenido::SolicitudRecursos(_)) => {
            let recursos = if nodo.autorizado {
                nodo.recursos.clone()
            } else {
                Vec::new()
            };
            let respuesta = v1::Mensaje {
                contenido: Some(v1::mensaje::Contenido::RespuestaRecursos(
                    v1::RespuestaRecursos {
                        id_nodo: nodo.id.clone(),
                        autorizado: nodo.autorizado,
                        recursos,
                    },
                )),
            };
            escribir_mensaje(&mut flujo, &respuesta).await
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "se esperaba una solicitud de recursos",
        )),
    }
}

/// Servidor del nodo mientras escucha conexiones. Al soltarlo, se detiene.
#[derive(Debug)]
pub struct ServidorNodo {
    direccion: SocketAddr,
    tarea: JoinHandle<()>,
}

impl ServidorNodo {
    /// Dirección local donde escucha el nodo.
    pub fn direccion(&self) -> SocketAddr {
        self.direccion
    }

    /// Detiene el servidor.
    pub fn detener(self) {}
}

impl Drop for ServidorNodo {
    fn drop(&mut self) {
        self.tarea.abort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recurso_cpu() -> v1::Recurso {
        v1::Recurso {
            tipo: v1::TipoRecurso::Cpu as i32,
            nombre: "CPU".into(),
            cantidad: 8.0,
            unidad: "nucleos".into(),
        }
    }

    #[tokio::test]
    async fn nodo_sin_autorizacion_no_comparte_recursos() {
        let servidor = NodoP2p::nuevo("nodo-a", "PC-A")
            .escuchar("127.0.0.1:0")
            .await
            .unwrap();
        let cliente = NodoP2p::nuevo("nodo-b", "PC-B");

        let respuesta = cliente.conectar(servidor.direccion()).await.unwrap();

        assert_eq!(respuesta.id_nodo, "nodo-a");
        assert!(!respuesta.autorizado);
        assert!(respuesta.recursos.is_empty());
    }

    #[tokio::test]
    async fn nodo_autorizado_comparte_sus_recursos() {
        let servidor = NodoP2p::nuevo("nodo-a", "PC-A")
            .autorizar(vec![recurso_cpu()])
            .escuchar("127.0.0.1:0")
            .await
            .unwrap();
        let cliente = NodoP2p::nuevo("nodo-b", "PC-B");

        let respuesta = cliente.conectar(servidor.direccion()).await.unwrap();

        assert!(respuesta.autorizado);
        assert_eq!(respuesta.recursos.len(), 1);
        assert_eq!(respuesta.recursos[0].nombre, "CPU");
        servidor.detener();
    }
}
