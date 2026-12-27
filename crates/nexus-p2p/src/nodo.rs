//! Nodo P2P de la primera versión: saludo y consulta de recursos por TCP en la LAN.
//!
//! Principio fundamental: el nodo solo informa recursos o capacidades si su propietario
//! dio autorización explícita. Sin autorización, responde `autorizado = false`, sin
//! recursos y sin capacidades.

use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};

use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use crate::mensajes::{
    escribir_mensaje, leer_mensaje, proto::v1, validar_respuesta, validar_respuesta_tarea,
    validar_solicitud_tarea, VERSION_PROTOCOLO,
};

/// Lo que el nodo comparte en cada momento. Se puede actualizar en caliente.
#[derive(Debug, Default)]
struct EstadoCompartido {
    autorizado: bool,
    recursos: Vec<v1::Recurso>,
    recursos_disponibles: Vec<v1::Recurso>,
    capacidades: Option<v1::CapacidadesNodo>,
}

/// Nodo P2P. No comparte recursos hasta que se autoriza (`autorizar` o
/// `actualizar_compartido` con `autorizado = true`).
#[derive(Debug, Clone)]
pub struct NodoP2p {
    id: String,
    nombre_equipo: String,
    estado: Arc<RwLock<EstadoCompartido>>,
    /// Si el nodo acepta ejecutar tareas para otros nodos (colaborador o híbrido).
    pub acepta_tareas: bool,
}

impl NodoP2p {
    /// Crea un nodo sin autorización para compartir recursos.
    pub fn nuevo(id: impl Into<String>, nombre_equipo: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            nombre_equipo: nombre_equipo.into(),
            estado: Arc::new(RwLock::new(EstadoCompartido::default())),
            acepta_tareas: false,
        }
    }

    /// Indica si el nodo acepta ejecutar tareas para otros nodos.
    pub fn con_aceptacion_tareas(self, acepta: bool) -> Self {
        let mut nodo = self;
        nodo.acepta_tareas = acepta;
        nodo
    }

    /// El propietario autoriza compartir los recursos indicados.
    pub fn autorizar(self, recursos: Vec<v1::Recurso>) -> Self {
        self.actualizar_compartido(true, recursos, Vec::new(), None);
        self
    }

    /// Adjunta las capacidades resumidas que se informarán a otros nodos cuando el
    /// nodo esté autorizado. No incluye rutas privadas.
    pub fn con_capacidades(
        self,
        capacidades: v1::CapacidadesNodo,
        recursos_disponibles: Vec<v1::Recurso>,
    ) -> Self {
        {
            let mut estado = escribir_estado(&self.estado);
            estado.capacidades = Some(capacidades);
            estado.recursos_disponibles = recursos_disponibles;
        }
        self
    }

    /// Actualiza en caliente lo que comparte el nodo (autorización, recursos y capacidades).
    ///
    /// Si `autorizado` es `false`, borra todo lo compartido de inmediato.
    pub fn actualizar_compartido(
        &self,
        autorizado: bool,
        recursos: Vec<v1::Recurso>,
        recursos_disponibles: Vec<v1::Recurso>,
        capacidades: Option<v1::CapacidadesNodo>,
    ) {
        let mut estado = escribir_estado(&self.estado);
        if autorizado {
            estado.autorizado = true;
            estado.recursos = recursos;
            estado.recursos_disponibles = recursos_disponibles;
            estado.capacidades = capacidades;
        } else {
            *estado = EstadoCompartido::default();
        }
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
        leer_estado(&self.estado).autorizado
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

    /// Se conecta a otro nodo, intercambia saludos y pide sus recursos y capacidades.
    ///
    /// Valida la respuesta recibida (tamaños, coherencia y versión).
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
            Some(v1::mensaje::Contenido::RespuestaRecursos(respuesta)) => {
                validar_respuesta(&respuesta)?;
                Ok(respuesta)
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "se esperaba una respuesta de recursos",
            )),
        }
    }

    /// Envía una tarea a otro nodo y espera su respuesta.
    pub async fn enviar_tarea(
        &self,
        direccion: SocketAddr,
        tarea: v1::SolicitudTarea,
    ) -> io::Result<v1::RespuestaTarea> {
        validar_solicitud_tarea(&tarea)?;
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

        let mensaje = v1::Mensaje {
            contenido: Some(v1::mensaje::Contenido::SolicitudTarea(tarea)),
        };
        escribir_mensaje(&mut flujo, &mensaje).await?;

        let recibido = leer_mensaje(&mut flujo).await?;
        match recibido.contenido {
            Some(v1::mensaje::Contenido::RespuestaTarea(respuesta)) => {
                validar_respuesta_tarea(&respuesta)?;
                Ok(respuesta)
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "se esperaba una respuesta de tarea",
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

fn leer_estado(
    estado: &RwLock<EstadoCompartido>,
) -> std::sync::RwLockReadGuard<'_, EstadoCompartido> {
    estado
        .read()
        .unwrap_or_else(|envenenado| envenenado.into_inner())
}

fn escribir_estado(
    estado: &RwLock<EstadoCompartido>,
) -> std::sync::RwLockWriteGuard<'_, EstadoCompartido> {
    estado
        .write()
        .unwrap_or_else(|envenenado| envenenado.into_inner())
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
            let respuesta = construir_respuesta(&nodo);
            let mensaje = v1::Mensaje {
                contenido: Some(v1::mensaje::Contenido::RespuestaRecursos(respuesta)),
            };
            escribir_mensaje(&mut flujo, &mensaje).await
        }
        Some(v1::mensaje::Contenido::SolicitudTarea(tarea)) => {
            validar_solicitud_tarea(&tarea)?;
            let respuesta = construir_respuesta_tarea(&nodo, tarea);
            let mensaje = v1::Mensaje {
                contenido: Some(v1::mensaje::Contenido::RespuestaTarea(respuesta)),
            };
            escribir_mensaje(&mut flujo, &mensaje).await
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "se esperaba una solicitud de recursos o de tarea",
        )),
    }
}

fn construir_respuesta_tarea(nodo: &NodoP2p, tarea: v1::SolicitudTarea) -> v1::RespuestaTarea {
    if !nodo.acepta_tareas || !nodo.autorizado() {
        return v1::RespuestaTarea {
            id_tarea: tarea.id_tarea,
            id_nodo_ejecutor: nodo.id.clone(),
            aceptada: false,
            completada: false,
            resultado: Vec::new(),
            error: String::from("el nodo no acepta tareas"),
        };
    }
    if tarea.tipo == "echo" {
        v1::RespuestaTarea {
            id_tarea: tarea.id_tarea,
            id_nodo_ejecutor: nodo.id.clone(),
            aceptada: true,
            completada: true,
            resultado: tarea.carga,
            error: String::new(),
        }
    } else if tarea.tipo == "contar" {
        let cantidad = tarea.carga.len() as u64;
        v1::RespuestaTarea {
            id_tarea: tarea.id_tarea,
            id_nodo_ejecutor: nodo.id.clone(),
            aceptada: true,
            completada: true,
            resultado: cantidad.to_le_bytes().to_vec(),
            error: String::new(),
        }
    } else if tarea.tipo == "mayusculas" {
        let resultado: Vec<u8> = tarea.carga.iter().map(|b| b.to_ascii_uppercase()).collect();
        v1::RespuestaTarea {
            id_tarea: tarea.id_tarea,
            id_nodo_ejecutor: nodo.id.clone(),
            aceptada: true,
            completada: true,
            resultado,
            error: String::new(),
        }
    } else {
        v1::RespuestaTarea {
            id_tarea: tarea.id_tarea,
            id_nodo_ejecutor: nodo.id.clone(),
            aceptada: true,
            completada: false,
            resultado: Vec::new(),
            error: String::from("tipo de tarea no soportado"),
        }
    }
}

fn construir_respuesta(nodo: &NodoP2p) -> v1::RespuestaRecursos {
    let estado = leer_estado(&nodo.estado);
    if !estado.autorizado {
        return v1::RespuestaRecursos {
            id_nodo: nodo.id.clone(),
            autorizado: false,
            recursos: Vec::new(),
            recursos_disponibles: Vec::new(),
            capacidades: None,
        };
    }
    let capacidades = estado.capacidades.clone().map(|mut capacidades| {
        capacidades.id_nodo = nodo.id.clone();
        capacidades.version_protocolo = VERSION_PROTOCOLO;
        capacidades.recursos_disponibles = estado.recursos_disponibles.clone();
        capacidades.recursos_autorizados = estado.recursos.clone();
        capacidades
    });
    v1::RespuestaRecursos {
        id_nodo: nodo.id.clone(),
        autorizado: true,
        recursos: estado.recursos.clone(),
        recursos_disponibles: estado.recursos_disponibles.clone(),
        capacidades,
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
    use tokio::net::TcpListener;

    use super::*;

    fn recurso_cpu() -> v1::Recurso {
        v1::Recurso {
            tipo: v1::TipoRecurso::Cpu as i32,
            nombre: "CPU".into(),
            cantidad: 2.0,
            unidad: "nucleos".into(),
        }
    }

    fn recursos_de_prueba() -> (Vec<v1::Recurso>, Vec<v1::Recurso>, v1::CapacidadesNodo) {
        let autorizados = vec![recurso_cpu()];
        let disponibles = vec![
            recurso_cpu(),
            v1::Recurso {
                tipo: v1::TipoRecurso::Memoria as i32,
                nombre: "RAM".into(),
                cantidad: 1024.0,
                unidad: "MiB".into(),
            },
        ];
        let capacidades = v1::CapacidadesNodo {
            id_nodo: "otro".into(),
            version_protocolo: VERSION_PROTOCOLO,
            estado: v1::EstadoNodo::Activo as i32,
            cpu_detectada: true,
            cpu: Some(v1::CapacidadCpu {
                nombre: "CPU de prueba".into(),
                nucleos_fisicos: 4,
                nucleos_fisicos_conocidos: true,
                nucleos_logicos: 8,
            }),
            memoria_detectada: true,
            memoria: Some(v1::CapacidadMemoria {
                total_bytes: 16_000,
                disponible_bytes: 8_000,
                usada_bytes: 8_000,
            }),
            almacenamiento_detectado: false,
            gpu_detectada: false,
            modelos_detectados: false,
            recursos_disponibles: Vec::new(),
            recursos_autorizados: Vec::new(),
            ..Default::default()
        };
        (autorizados, disponibles, capacidades)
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
        assert!(respuesta.recursos_disponibles.is_empty());
        assert!(respuesta.capacidades.is_none());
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

    #[tokio::test]
    async fn nodo_autorizado_envia_capacidades_resumidas() {
        let (autorizados, disponibles, capacidades) = recursos_de_prueba();
        let servidor = NodoP2p::nuevo("nodo-a", "PC-A")
            .autorizar(autorizados.clone())
            .con_capacidades(capacidades.clone(), disponibles.clone())
            .escuchar("127.0.0.1:0")
            .await
            .unwrap();
        let cliente = NodoP2p::nuevo("nodo-b", "PC-B");

        let respuesta = cliente.conectar(servidor.direccion()).await.unwrap();

        assert!(respuesta.autorizado);
        assert_eq!(respuesta.recursos, autorizados);
        assert_eq!(respuesta.recursos_disponibles, disponibles);
        let caps = respuesta.capacidades.expect("debía traer capacidades");
        assert_eq!(caps.id_nodo, "nodo-a");
        assert_eq!(caps.version_protocolo, VERSION_PROTOCOLO);
        assert_eq!(caps.estado, v1::EstadoNodo::Activo as i32);
        assert!(caps.cpu_detectada);
        assert_eq!(caps.cpu.unwrap().nucleos_logicos, 8);
        assert_eq!(caps.memoria.unwrap().disponible_bytes, 8_000);
        assert!(!caps.gpu_detectada);
        assert_eq!(caps.recursos_disponibles, disponibles);
        assert_eq!(caps.recursos_autorizados, autorizados);
        servidor.detener();
    }

    #[tokio::test]
    async fn actualizar_compartido_cambia_lo_que_se_informa() {
        let (autorizados, disponibles, capacidades) = recursos_de_prueba();
        let servidor = NodoP2p::nuevo("nodo-a", "PC-A")
            .autorizar(autorizados)
            .con_capacidades(capacidades, disponibles)
            .escuchar("127.0.0.1:0")
            .await
            .unwrap();
        let direccion = servidor.direccion();
        let cliente = NodoP2p::nuevo("nodo-b", "PC-B");

        let primera = cliente.conectar(direccion).await.unwrap();
        assert!(primera.autorizado);
        assert!(primera.capacidades.is_some());

        // Retirar la autorización en caliente: la siguiente consulta ya no ve nada.
        let en_memoria = NodoP2p::nuevo("nodo-a", "PC-A");
        en_memoria.actualizar_compartido(false, Vec::new(), Vec::new(), None);
        assert!(!en_memoria.autorizado());

        // El servidor real comparte el mismo estado que su manejador original.
        let manejador = NodoP2p::nuevo("nodo-a", "PC-A");
        let servidor2 = manejador
            .clone()
            .autorizar(vec![recurso_cpu()])
            .escuchar("127.0.0.1:0")
            .await
            .unwrap();
        let antes = cliente.conectar(servidor2.direccion()).await.unwrap();
        assert!(antes.autorizado);
        manejador.actualizar_compartido(false, Vec::new(), Vec::new(), None);
        let despues = cliente.conectar(servidor2.direccion()).await.unwrap();
        assert!(!despues.autorizado);
        assert!(despues.recursos.is_empty());
        assert!(despues.capacidades.is_none());
        servidor.detener();
        servidor2.detener();
    }

    #[tokio::test]
    async fn conectar_rechaza_respuesta_invalida() {
        let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let direccion = escucha.local_addr().unwrap();
        let tarea = tokio::spawn(async move {
            let (mut flujo, _) = escucha.accept().await.unwrap();
            let _ = leer_mensaje(&mut flujo).await.unwrap();
            let saludo = v1::Mensaje {
                contenido: Some(v1::mensaje::Contenido::Saludo(v1::Saludo {
                    version_protocolo: VERSION_PROTOCOLO,
                    id_nodo: "nodo-a".into(),
                    nombre_equipo: "PC-A".into(),
                })),
            };
            escribir_mensaje(&mut flujo, &saludo).await.unwrap();
            let _ = leer_mensaje(&mut flujo).await.unwrap();
            // Respuesta inválida: dice no estar autorizado pero manda recursos.
            let mala = v1::Mensaje {
                contenido: Some(v1::mensaje::Contenido::RespuestaRecursos(
                    v1::RespuestaRecursos {
                        id_nodo: "nodo-a".into(),
                        autorizado: false,
                        recursos: vec![recurso_cpu()],
                        recursos_disponibles: Vec::new(),
                        capacidades: None,
                    },
                )),
            };
            escribir_mensaje(&mut flujo, &mala).await.unwrap();
        });

        let cliente = NodoP2p::nuevo("nodo-b", "PC-B");
        let error = cliente.conectar(direccion).await.unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        tarea.await.unwrap();
    }

    #[tokio::test]
    async fn nodo_colaborador_ejecuta_tarea_echo() {
        let servidor = NodoP2p::nuevo("nodo-a", "PC-A")
            .autorizar(Vec::new())
            .con_aceptacion_tareas(true)
            .escuchar("127.0.0.1:0")
            .await
            .unwrap();
        let cliente = NodoP2p::nuevo("nodo-b", "PC-B");
        let tarea = v1::SolicitudTarea {
            id_tarea: "tarea-1".into(),
            id_nodo_origen: cliente.id().to_string(),
            tipo: "echo".into(),
            carga: vec![7, 8, 9],
            cpu_requerida: 1,
            memoria_requerida_mb: 64,
        };
        let respuesta = cliente
            .enviar_tarea(servidor.direccion(), tarea)
            .await
            .unwrap();
        assert_eq!(respuesta.id_tarea, "tarea-1");
        assert!(respuesta.aceptada);
        assert!(respuesta.completada);
        assert_eq!(respuesta.resultado, vec![7, 8, 9]);
        assert!(respuesta.error.is_empty());
        servidor.detener();
    }

    #[tokio::test]
    async fn nodo_consumidor_no_acepta_tareas() {
        let servidor = NodoP2p::nuevo("nodo-a", "PC-A")
            .autorizar(Vec::new())
            .escuchar("127.0.0.1:0")
            .await
            .unwrap();
        let cliente = NodoP2p::nuevo("nodo-b", "PC-B");
        let tarea = v1::SolicitudTarea {
            id_tarea: "tarea-2".into(),
            id_nodo_origen: cliente.id().to_string(),
            tipo: "echo".into(),
            carga: vec![1],
            cpu_requerida: 1,
            memoria_requerida_mb: 64,
        };
        let respuesta = cliente
            .enviar_tarea(servidor.direccion(), tarea)
            .await
            .unwrap();
        assert!(!respuesta.aceptada);
        assert!(!respuesta.completada);
        assert_eq!(respuesta.error, "el nodo no acepta tareas");
        servidor.detener();
    }
}
