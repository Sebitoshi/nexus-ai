//! Capa de aplicación: conecta la interfaz con el nodo P2P, los recursos y el motor de IA.

use std::net::SocketAddr;
use std::time::Duration;

use nexus_p2p::descubrimiento::{
    abrir_socket_difusion, iniciar_descubrimiento, DESTINO_DIFUSION, ESCUCHA_DESCUBRIMIENTO,
};
use nexus_p2p::{Anuncio, Descubrimiento, NodoP2p, ServidorNodo};
use nexus_platform::nombre_equipo;
use nexus_resources::puede_compartir;
use tokio::runtime::Runtime;

/// Dirección donde escucha el nodo en la LAN (todos los adaptadores, puerto fijo).
pub const DIRECCION_ESCUCHA: &str = "0.0.0.0:47800";

/// Cada cuánto se envía el anuncio de descubrimiento.
pub const INTERVALO_ANUNCIO: Duration = Duration::from_secs(2);

/// Segundos sin aviso después de los cuales un equipo encontrado pasa a "Inactivo".
pub const SEGUNDOS_ACTIVO: i64 = 6;

/// Estado de un equipo que avisó hace poco.
pub const ESTADO_ACTIVO: &str = "Activo";

/// Estado de un equipo que dejó de avisar.
pub const ESTADO_INACTIVO: &str = "Inactivo";

/// Mensaje de estado cuando el nodo está detenido.
pub const ESTADO_DETENIDO: &str = "Nodo detenido";

/// Inicio del mensaje de estado cuando el nodo está iniciado.
pub const ESTADO_INICIADO: &str = "Nodo iniciado: compartiendo recursos autorizados";

/// Nodo P2P en ejecución: runtime de Tokio, servidor y descubrimiento.
pub struct NodoEnEjecucion {
    runtime: Runtime,
    servidor: ServidorNodo,
    descubrimiento: Option<Descubrimiento>,
}

impl NodoEnEjecucion {
    /// Dirección local donde escucha el servidor.
    pub fn direccion(&self) -> SocketAddr {
        self.servidor.direccion()
    }

    /// Arranca el descubrimiento por difusión UDP en la LAN.
    ///
    /// Llama a `al_descubrir` por cada anuncio válido de otro nodo. Si ya había un
    /// descubrimiento activo, lo reemplaza.
    pub fn iniciar_descubrimiento<F>(&mut self, al_descubrir: F) -> Result<(), String>
    where
        F: FnMut(Anuncio, SocketAddr) + Send + 'static,
    {
        let escucha = escucha_descubrimiento();
        let destino = destino_difusion();
        let socket = self
            .runtime
            .block_on(abrir_socket_difusion(&escucha))
            .map_err(|error| format!("no se pudo abrir el descubrimiento en {escucha}: {error}"))?;
        let anuncio = anuncio_local(self.servidor.direccion().port());
        let descubrimiento = {
            let _entrada = self.runtime.enter();
            iniciar_descubrimiento(socket, anuncio, destino, INTERVALO_ANUNCIO, al_descubrir)
                .map_err(|error| format!("no se pudo iniciar el descubrimiento: {error}"))?
        };
        self.descubrimiento = Some(descubrimiento);
        Ok(())
    }

    /// Dirección UDP donde escucha el descubrimiento, si está activo.
    #[cfg(test)]
    pub fn direccion_descubrimiento(&self) -> Option<SocketAddr> {
        self.descubrimiento.as_ref().map(Descubrimiento::direccion)
    }

    /// Apaga el descubrimiento, el servidor y el runtime de Tokio.
    pub fn detener(self) {
        if let Some(descubrimiento) = self.descubrimiento {
            descubrimiento.detener();
        }
        self.servidor.detener();
        drop(self.runtime);
    }
}

/// Anuncio de este equipo para el descubrimiento, con el puerto TCP del nodo.
pub fn anuncio_local(puerto: u16) -> Anuncio {
    let (id, nombre) = identidad_nodo();
    Anuncio::nuevo(id, nombre, u32::from(puerto))
}

/// Equipo encontrado en la LAN, listo para mostrar en la interfaz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipoVisto {
    pub id_nodo: String,
    pub nombre_equipo: String,
    pub direccion: String,
    pub estado: &'static str,
}

#[derive(Debug)]
struct Conocido {
    anuncio: Anuncio,
    direccion: SocketAddr,
    visto_en: i64,
}

/// Equipos encontrados por descubrimiento, con la hora de su último aviso.
#[derive(Debug, Default)]
pub struct EquiposDescubiertos {
    conocidos: Vec<Conocido>,
}

impl EquiposDescubiertos {
    /// Registra un anuncio recibido de `origen` en el momento `ahora` (segundos UTC).
    ///
    /// Si el equipo ya era conocido, actualiza sus datos y la hora del aviso.
    pub fn registrar(&mut self, anuncio: Anuncio, origen: SocketAddr, ahora: i64) {
        let direccion = direccion_de(&anuncio, origen);
        if let Some(conocido) = self
            .conocidos
            .iter_mut()
            .find(|conocido| conocido.anuncio.id_nodo == anuncio.id_nodo)
        {
            conocido.anuncio = anuncio;
            conocido.direccion = direccion;
            conocido.visto_en = ahora;
        } else {
            self.conocidos.push(Conocido {
                anuncio,
                direccion,
                visto_en: ahora,
            });
        }
    }

    /// Lista los equipos con su estado en el momento `ahora`, ordenados por nombre.
    pub fn listar(&self, ahora: i64) -> Vec<EquipoVisto> {
        let mut lista: Vec<EquipoVisto> = self
            .conocidos
            .iter()
            .map(|conocido| EquipoVisto {
                id_nodo: conocido.anuncio.id_nodo.clone(),
                nombre_equipo: conocido.anuncio.nombre_equipo.clone(),
                direccion: conocido.direccion.to_string(),
                estado: if ahora - conocido.visto_en <= SEGUNDOS_ACTIVO {
                    ESTADO_ACTIVO
                } else {
                    ESTADO_INACTIVO
                },
            })
            .collect();
        lista.sort_by(|a, b| {
            a.nombre_equipo
                .cmp(&b.nombre_equipo)
                .then_with(|| a.id_nodo.cmp(&b.id_nodo))
        });
        lista
    }

    /// Quita todos los equipos conocidos.
    pub fn limpiar(&mut self) {
        self.conocidos.clear();
    }
}

fn direccion_de(anuncio: &Anuncio, origen: SocketAddr) -> SocketAddr {
    let puerto = u16::try_from(anuncio.puerto).unwrap_or(0);
    let puerto = if puerto == 0 { origen.port() } else { puerto };
    SocketAddr::new(origen.ip(), puerto)
}

#[cfg(test)]
thread_local! {
    static DIRECCION_DE_PRUEBA: std::cell::RefCell<Option<String>> =
        const { std::cell::RefCell::new(None) };
    static DESCUBRIMIENTO_DE_PRUEBA: std::cell::RefCell<Option<(String, String)>> =
        const { std::cell::RefCell::new(None) };
}

/// En pruebas de interfaz, hace que el nodo escuche en otra dirección (por ejemplo `127.0.0.1:0`).
#[cfg(test)]
pub fn usar_direccion_de_prueba(direccion: &str) {
    DIRECCION_DE_PRUEBA.with(|actual| *actual.borrow_mut() = Some(direccion.to_string()));
}

/// En pruebas, fija la dirección UDP de escucha y el destino de los anuncios.
#[cfg(test)]
pub fn usar_descubrimiento_de_prueba(escucha: &str, destino: &str) {
    DESCUBRIMIENTO_DE_PRUEBA.with(|actual| {
        *actual.borrow_mut() = Some((escucha.to_string(), destino.to_string()));
    });
}

fn direccion_escucha() -> String {
    #[cfg(test)]
    {
        if let Some(direccion) = DIRECCION_DE_PRUEBA.with(|actual| actual.borrow().clone()) {
            return direccion;
        }
    }
    String::from(DIRECCION_ESCUCHA)
}

fn escucha_descubrimiento() -> String {
    #[cfg(test)]
    {
        if let Some((escucha, _)) = DESCUBRIMIENTO_DE_PRUEBA.with(|actual| actual.borrow().clone())
        {
            return escucha;
        }
    }
    String::from(ESCUCHA_DESCUBRIMIENTO)
}

fn destino_difusion() -> String {
    #[cfg(test)]
    {
        if let Some((_, destino)) = DESCUBRIMIENTO_DE_PRUEBA.with(|actual| actual.borrow().clone())
        {
            return destino;
        }
    }
    String::from(DESTINO_DIFUSION)
}

/// Identidad del nodo local: identificador y nombre real del equipo.
///
/// El identificador sale de `nombre_equipo()` de `nexus-platform`, en minúsculas
/// y con guiones, para no depender de Windows.
pub fn identidad_nodo() -> (String, String) {
    let nombre = nombre_equipo();
    let limpio: String = nombre
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let limpio = limpio.trim_matches('-');
    let id = if limpio.is_empty() {
        String::from("nexus-equipo")
    } else {
        format!("nexus-{limpio}")
    };
    (id, nombre)
}

/// Crea el nodo P2P de este equipo con su nombre real.
///
/// Solo queda autorizado a compartir recursos si `autorizado` es `true`.
pub fn crear_nodo(autorizado: bool) -> NodoP2p {
    let (id, nombre) = identidad_nodo();
    let nodo = NodoP2p::nuevo(id, nombre);
    if puede_compartir(autorizado) {
        // Todavía no se miden recursos reales; se autoriza el nodo con lista vacía.
        nodo.autorizar(Vec::new())
    } else {
        nodo
    }
}

/// Mensaje de estado para un nodo iniciado, con su dirección real.
pub fn mensaje_iniciado(direccion: SocketAddr) -> String {
    format!("{ESTADO_INICIADO} en {direccion}")
}

/// Mensaje que se muestra al abrir la aplicación.
pub fn estado_inicial() -> String {
    String::from(ESTADO_DETENIDO)
}

/// Arranca el servidor P2P en la LAN solo si el propietario dio autorización explícita.
pub fn iniciar_nodo(autorizado: bool) -> Result<NodoEnEjecucion, String> {
    iniciar_nodo_en(autorizado, &direccion_escucha())
}

/// Igual que [`iniciar_nodo`], pero escuchando en la dirección indicada.
pub fn iniciar_nodo_en(autorizado: bool, direccion: &str) -> Result<NodoEnEjecucion, String> {
    if !puede_compartir(autorizado) {
        return Err(String::from(
            "No se puede iniciar: falta autorización del propietario",
        ));
    }

    let runtime =
        Runtime::new().map_err(|error| format!("No se pudo crear el runtime: {error}"))?;
    let nodo = crear_nodo(true);
    let servidor = runtime
        .block_on(nodo.escuchar(direccion))
        .map_err(|error| format!("No se pudo iniciar el nodo en {direccion}: {error}"))?;

    Ok(NodoEnEjecucion {
        runtime,
        servidor,
        descubrimiento: None,
    })
}

/// Mensaje de estado cuando el nodo está detenido.
pub fn detener_nodo() -> String {
    String::from(ESTADO_DETENIDO)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    use super::*;

    fn anuncio(id: &str, nombre: &str, puerto: u32) -> Anuncio {
        Anuncio::nuevo(id, nombre, puerto)
    }

    fn origen() -> SocketAddr {
        "192.168.1.20:50000".parse().expect("dirección válida")
    }

    #[test]
    fn estado_inicial_es_detenido() {
        assert_eq!(estado_inicial(), ESTADO_DETENIDO);
    }

    #[test]
    fn iniciar_sin_autorizacion_es_rechazado_sin_abrir_puerto() {
        let resultado = iniciar_nodo_en(false, "127.0.0.1:0");
        match resultado {
            Ok(_) => panic!("No debía iniciar el nodo sin autorización"),
            Err(mensaje) => assert_eq!(
                mensaje,
                "No se puede iniciar: falta autorización del propietario"
            ),
        }
    }

    #[test]
    fn iniciar_con_autorizacion_abre_el_servidor() {
        let nodo = iniciar_nodo_en(true, "127.0.0.1:0").expect("no se pudo iniciar el nodo");

        assert!(nodo.direccion().ip().is_loopback());
        assert_ne!(nodo.direccion().port(), 0);
        assert!(mensaje_iniciado(nodo.direccion()).starts_with(ESTADO_INICIADO));

        nodo.detener();
    }

    #[test]
    fn detener_libera_el_puerto() {
        let nodo = iniciar_nodo_en(true, "127.0.0.1:0").expect("no se pudo iniciar el nodo");
        let direccion = nodo.direccion().to_string();

        nodo.detener();

        let otro = iniciar_nodo_en(true, &direccion).expect("el puerto quedó libre");
        assert_eq!(otro.direccion().to_string(), direccion);
        otro.detener();
    }

    #[test]
    fn detener_deja_el_estado_detenido() {
        assert_eq!(detener_nodo(), ESTADO_DETENIDO);
    }

    #[test]
    fn la_identidad_usa_el_nombre_del_equipo() {
        let (id, nombre) = identidad_nodo();
        assert_eq!(nombre, nexus_platform::nombre_equipo());
        assert!(id.starts_with("nexus-"));
        assert!(!id.contains(' '));
    }

    #[test]
    fn el_nodo_se_crea_con_la_identidad_local() {
        let nodo = crear_nodo(true);
        let (id, nombre) = identidad_nodo();
        assert_eq!(nodo.id(), id);
        assert_eq!(nodo.nombre_equipo(), nombre);
    }

    #[test]
    fn crear_nodo_solo_autoriza_con_permiso() {
        assert!(crear_nodo(true).autorizado());
        assert!(!crear_nodo(false).autorizado());
    }

    #[test]
    fn el_servidor_iniciado_responde_autorizado_a_otro_nodo() {
        let nodo = iniciar_nodo_en(true, "127.0.0.1:0").expect("no se pudo iniciar el nodo");
        let direccion = nodo.direccion();
        let cliente = NodoP2p::nuevo("cliente-prueba", "PC-B");
        let runtime = Runtime::new().expect("no se pudo crear el runtime del cliente");

        let respuesta = runtime
            .block_on(cliente.conectar(direccion))
            .expect("no se pudo conectar al nodo");

        assert_eq!(respuesta.id_nodo, identidad_nodo().0);
        assert!(respuesta.autorizado);
        nodo.detener();
    }

    #[test]
    fn registrar_un_equipo_lo_muestra_activo_con_su_direccion() {
        let mut equipos = EquiposDescubiertos::default();

        equipos.registrar(anuncio("nexus-pc-b", "PC-B", 47800), origen(), 1000);

        let lista = equipos.listar(1000);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].id_nodo, "nexus-pc-b");
        assert_eq!(lista[0].nombre_equipo, "PC-B");
        assert_eq!(lista[0].direccion, "192.168.1.20:47800");
        assert_eq!(lista[0].estado, ESTADO_ACTIVO);
    }

    #[test]
    fn un_equipo_sin_avisos_pasa_a_inactivo() {
        let mut equipos = EquiposDescubiertos::default();
        equipos.registrar(anuncio("nexus-pc-b", "PC-B", 47800), origen(), 1000);

        let en_el_limite = equipos.listar(1000 + SEGUNDOS_ACTIVO);
        let pasados = equipos.listar(1000 + SEGUNDOS_ACTIVO + 1);

        assert_eq!(en_el_limite[0].estado, ESTADO_ACTIVO);
        assert_eq!(pasados[0].estado, ESTADO_INACTIVO);
    }

    #[test]
    fn un_aviso_nuevo_actualiza_el_equipo_sin_duplicarlo() {
        let mut equipos = EquiposDescubiertos::default();
        equipos.registrar(anuncio("nexus-pc-b", "PC-B", 47800), origen(), 1000);

        let otro_origen: SocketAddr = "192.168.1.21:60000".parse().expect("dirección válida");
        equipos.registrar(anuncio("nexus-pc-b", "PC-B", 47800), otro_origen, 1020);
        equipos.registrar(
            anuncio("nexus-pc-b", "PC-B-nuevo", 47900),
            otro_origen,
            1030,
        );

        let lista = equipos.listar(1030);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].nombre_equipo, "PC-B-nuevo");
        assert_eq!(lista[0].direccion, "192.168.1.21:47900");
        assert_eq!(lista[0].estado, ESTADO_ACTIVO);
    }

    #[test]
    fn listar_ordena_los_equipos_por_nombre() {
        let mut equipos = EquiposDescubiertos::default();
        equipos.registrar(anuncio("nexus-pc-c", "PC-C", 47800), origen(), 1000);
        equipos.registrar(anuncio("nexus-pc-a", "PC-A", 47800), origen(), 1000);

        let nombres: Vec<String> = equipos
            .listar(1000)
            .into_iter()
            .map(|equipo| equipo.nombre_equipo)
            .collect();

        assert_eq!(nombres, vec![String::from("PC-A"), String::from("PC-C")]);
    }

    #[test]
    fn limpiar_quita_los_equipos() {
        let mut equipos = EquiposDescubiertos::default();
        equipos.registrar(anuncio("nexus-pc-b", "PC-B", 47800), origen(), 1000);

        equipos.limpiar();

        assert!(equipos.listar(1000).is_empty());
    }

    #[test]
    fn el_nodo_iniciado_recibe_anuncios_de_otros_equipos() {
        usar_descubrimiento_de_prueba("127.0.0.1:0", "127.0.0.1:1");
        let mut nodo = iniciar_nodo_en(true, "127.0.0.1:0").expect("no se pudo iniciar el nodo");
        let recibidos: Arc<Mutex<Vec<(Anuncio, SocketAddr)>>> = Arc::new(Mutex::new(Vec::new()));
        let recibidos_cb = Arc::clone(&recibidos);

        nodo.iniciar_descubrimiento(move |anuncio, origen| {
            recibidos_cb
                .lock()
                .expect("candado sano")
                .push((anuncio, origen));
        })
        .expect("no se pudo iniciar el descubrimiento");

        let direccion_udp = nodo
            .direccion_descubrimiento()
            .expect("el descubrimiento debía estar activo");
        assert!(direccion_udp.ip().is_loopback());

        // Simula a otro equipo de la LAN que envía su anuncio.
        let remitente = std::net::UdpSocket::bind("127.0.0.1:0").expect("socket UDP local");
        let anuncio_remoto = anuncio("nexus-pc-b", "PC-B", 47800);
        remitente
            .send_to(&anuncio_remoto.codificar(), direccion_udp)
            .expect("envío UDP");

        let limite = Instant::now() + Duration::from_secs(2);
        let recibido = loop {
            if let Some(par) = recibidos.lock().expect("candado sano").first().cloned() {
                break par;
            }
            assert!(Instant::now() < limite, "no llegó el anuncio a tiempo");
            std::thread::sleep(Duration::from_millis(10));
        };

        assert_eq!(recibido.0, anuncio_remoto);
        assert_eq!(recibido.1, remitente.local_addr().expect("dirección local"));
        nodo.detener();
    }
}
