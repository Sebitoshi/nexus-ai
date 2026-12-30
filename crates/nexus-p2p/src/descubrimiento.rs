//! Descubrimiento de nodos en la LAN mediante difusión UDP.
//!
//! Cada nodo envía su [`Anuncio`] (Protocol Buffers) a la dirección de difusión y
//! escucha los anuncios de los demás en el mismo puerto. Solo se usa la red local.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use prost::Message;
use tokio::net::UdpSocket;
use tokio::task::JoinHandle;

use crate::mensajes::{proto::v1, VERSION_PROTOCOLO};

/// Puerto UDP de descubrimiento.
pub const PUERTO_DESCUBRIMIENTO: u16 = 47801;

/// Dirección local donde se escuchan los anuncios.
pub const ESCUCHA_DESCUBRIMIENTO: &str = "0.0.0.0:47801";

/// Dirección de difusión por defecto en la LAN.
pub const DESTINO_DIFUSION: &str = "255.255.255.255:47801";

/// Tamaño máximo de un anuncio UDP.
pub const TAMANO_MAXIMO_ANUNCIO: usize = 1024;

/// Anuncio que cada nodo envía por la LAN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anuncio {
    pub version_protocolo: u32,
    pub id_nodo: String,
    pub nombre_equipo: String,
    pub puerto: u32,
}

impl Anuncio {
    /// Crea un anuncio con la versión actual del protocolo.
    pub fn nuevo(
        id_nodo: impl Into<String>,
        nombre_equipo: impl Into<String>,
        puerto: u32,
    ) -> Self {
        Self {
            version_protocolo: VERSION_PROTOCOLO,
            id_nodo: id_nodo.into(),
            nombre_equipo: nombre_equipo.into(),
            puerto,
        }
    }

    /// Codifica el anuncio con Protocol Buffers.
    pub fn codificar(&self) -> Vec<u8> {
        v1::Anuncio {
            version_protocolo: self.version_protocolo,
            id_nodo: self.id_nodo.clone(),
            nombre_equipo: self.nombre_equipo.clone(),
            puerto: self.puerto,
        }
        .encode_to_vec()
    }

    /// Lee un anuncio codificado. Devuelve `None` si los datos no son válidos.
    pub fn decodificar(datos: &[u8]) -> Option<Self> {
        let anuncio = v1::Anuncio::decode(datos).ok()?;
        Some(Self {
            version_protocolo: anuncio.version_protocolo,
            id_nodo: anuncio.id_nodo,
            nombre_equipo: anuncio.nombre_equipo,
            puerto: anuncio.puerto,
        })
    }
}

/// Abre un socket UDP en `direccion` y activa la difusión.
pub async fn abrir_socket_difusion(direccion: &str) -> io::Result<UdpSocket> {
    let socket = UdpSocket::bind(direccion).await?;
    socket.set_broadcast(true)?;
    Ok(socket)
}

/// Envía un anuncio a la dirección indicada (difusión o una dirección concreta).
pub async fn enviar_anuncio(anuncio: &Anuncio, destino: &str) -> io::Result<usize> {
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    socket.set_broadcast(true)?;
    socket.send_to(&anuncio.codificar(), destino).await
}

/// Tarea de descubrimiento: envía el anuncio propio cada `intervalo` a `destino` y
/// llama a `al_descubrir` por cada anuncio de otro nodo.
///
/// Ignora su propio id y los anuncios con otra versión de protocolo.
pub fn iniciar_descubrimiento<F>(
    socket: UdpSocket,
    anuncio_propio: Anuncio,
    destino: String,
    intervalo: Duration,
    mut al_descubrir: F,
) -> io::Result<Descubrimiento>
where
    F: FnMut(Anuncio, SocketAddr) + Send + 'static,
{
    let direccion = socket.local_addr()?;
    let modelo = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let compartido = modelo.clone();
    let tarea = tokio::spawn(async move {
        let mut temporizador = tokio::time::interval(intervalo);
        temporizador.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut buffer = [0u8; TAMANO_MAXIMO_ANUNCIO];
        loop {
            tokio::select! {
                _ = temporizador.tick() => {
                    let mut actual = anuncio_propio.clone();
                    if let Some(nombre) = compartido.lock().ok().filter(|s| !s.is_empty()) {
                        actual.nombre_equipo = format!("{} · IA {}", actual.nombre_equipo, nombre)
                            .chars().take(96).collect();
                    }
                    let datos = actual.codificar();
                    let _ = socket.send_to(&datos, &destino).await;
                }
                resultado = socket.recv_from(&mut buffer) => {
                    let (cantidad, origen) = match resultado {
                        Ok(par) => par,
                        // Un destino UDP que se desconecta puede devolver un ICMP tardío.
                        Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionRefused) => continue,
                        Err(_) => break,
                    };
                    let Some(anuncio) = Anuncio::decodificar(&buffer[..cantidad]) else {
                        continue;
                    };
                    if anuncio.version_protocolo != VERSION_PROTOCOLO {
                        continue;
                    }
                    if anuncio.id_nodo == anuncio_propio.id_nodo {
                        continue;
                    }
                    al_descubrir(anuncio, origen);
                }
            }
        }
    });
    Ok(Descubrimiento {
        direccion,
        tarea,
        modelo,
    })
}

/// Descubrimiento activo. Al soltarlo, se detiene.
#[derive(Debug)]
pub struct Descubrimiento {
    modelo: std::sync::Arc<std::sync::Mutex<String>>,
    direccion: SocketAddr,
    tarea: JoinHandle<()>,
}

impl Descubrimiento {
    /// Solo se anuncia el nombre mientras el servicio está disponible.
    pub fn modelo(&self, nombre: &str) {
        if let Ok(mut modelo) = self.modelo.lock() {
            *modelo = nombre.to_owned();
        }
    }

    /// Dirección UDP local donde escucha.
    pub fn direccion(&self) -> SocketAddr {
        self.direccion
    }

    /// Detiene la tarea de descubrimiento.
    pub fn detener(self) {}
}

impl Drop for Descubrimiento {
    fn drop(&mut self) {
        self.tarea.abort();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::sync::mpsc;
    use tokio::time::timeout;

    use super::*;

    #[test]
    fn anuncio_ida_y_vuelta_con_protobuf() {
        let original = Anuncio::nuevo("nexus-pc-a", "PC-A", 47800);

        let datos = original.codificar();

        assert_eq!(Anuncio::decodificar(&datos), Some(original));
        assert_eq!(Anuncio::decodificar(&[255, 255, 255]), None);
    }

    #[test]
    fn anuncio_del_cliente_android_se_decodifica() {
        // Mismos bytes que arma `presence` en android/Lan.java: versión 1,
        // id "android-<uuid>", nombre "Android xxxx" y puerto 47803.
        let id = "android-12345678-1234-1234-1234-123456789abc";
        let nombre = "Android 1234";
        let mut datos = vec![0x08, 0x01, 0x12, id.len() as u8];
        datos.extend_from_slice(id.as_bytes());
        datos.push(0x1a);
        datos.push(nombre.len() as u8);
        datos.extend_from_slice(nombre.as_bytes());
        datos.extend_from_slice(&[0x20, 0xbb, 0xf5, 0x02]);

        let anuncio = Anuncio::decodificar(&datos).expect("anuncio de Android válido");

        assert_eq!(anuncio.version_protocolo, 1);
        assert_eq!(anuncio.id_nodo, id);
        assert_eq!(anuncio.nombre_equipo, nombre);
        assert_eq!(anuncio.puerto, 47803);
    }

    #[tokio::test]
    async fn dos_nodos_se_descubren_por_udp() {
        let socket_a = abrir_socket_difusion("127.0.0.1:0").await.unwrap();
        let socket_b = abrir_socket_difusion("127.0.0.1:0").await.unwrap();
        let addr_a = socket_a.local_addr().unwrap();
        let addr_b = socket_b.local_addr().unwrap();

        let (emisor, mut receptor) = mpsc::unbounded_channel();
        let _desc_a = iniciar_descubrimiento(
            socket_a,
            Anuncio::nuevo("nodo-a", "PC-A", 47800),
            addr_b.to_string(),
            Duration::from_millis(50),
            move |anuncio, origen| {
                let _ = emisor.send((anuncio, origen));
            },
        )
        .unwrap();
        let _desc_b = iniciar_descubrimiento(
            socket_b,
            Anuncio::nuevo("nodo-b", "PC-B", 47802),
            addr_a.to_string(),
            Duration::from_millis(50),
            |_, _| {},
        )
        .unwrap();

        let (anuncio, origen) = timeout(Duration::from_secs(2), receptor.recv())
            .await
            .expect("tiempo agotado esperando el anuncio")
            .expect("el canal se cerró");

        assert_eq!(anuncio.id_nodo, "nodo-b");
        assert_eq!(anuncio.nombre_equipo, "PC-B");
        assert_eq!(anuncio.puerto, 47802);
        assert_eq!(origen, addr_b);
    }

    #[tokio::test]
    async fn enviar_anuncio_llega_a_un_socket_udp() {
        let escucha = abrir_socket_difusion("127.0.0.1:0").await.unwrap();
        let destino = escucha.local_addr().unwrap();
        let anuncio = Anuncio::nuevo("nodo-a", "PC-A", 47800);

        enviar_anuncio(&anuncio, &destino.to_string())
            .await
            .unwrap();

        let mut buffer = [0u8; TAMANO_MAXIMO_ANUNCIO];
        let (cantidad, _) = timeout(Duration::from_secs(2), escucha.recv_from(&mut buffer))
            .await
            .expect("tiempo agotado")
            .unwrap();
        assert_eq!(Anuncio::decodificar(&buffer[..cantidad]), Some(anuncio));
    }
}
