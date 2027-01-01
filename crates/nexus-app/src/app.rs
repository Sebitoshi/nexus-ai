//! Capa de aplicación: conecta la interfaz con el nodo P2P, los recursos y el motor de IA.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

use nexus_p2p::descubrimiento::{
    abrir_socket_difusion, iniciar_descubrimiento, DESTINO_DIFUSION, ESCUCHA_DESCUBRIMIENTO,
};
use nexus_p2p::mensajes::VERSION_PROTOCOLO;
use nexus_p2p::v1;
use nexus_p2p::{Anuncio, Descubrimiento, NodoP2p, ServidorNodo};
use nexus_platform::hardware::ConfiguracionHardware;
use nexus_platform::nombre_equipo;
use nexus_resources::administrador::alcance_permitido;
use nexus_resources::{
    puede_compartir, AdministradorRecursos, AlmacenAutorizaciones, InstantaneaRecursos,
    LimitesRecursos, ModoParticipacion, RecursoOferta, TipoRecurso,
};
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
    nodo: NodoP2p,
}

impl NodoEnEjecucion {
    pub fn aplicar_acepta_tareas(&self, acepta: bool) {
        self.nodo.establecer_acepta_tareas(acepta);
    }

    pub fn anunciar_modelo(&self, nombre: &str) {
        if let Some(d) = &self.descubrimiento {
            d.modelo(nombre);
        }
    }

    /// Dirección local donde escucha el servidor.
    pub fn direccion(&self) -> SocketAddr {
        self.servidor.direccion()
    }

    /// Publica una foto nueva de recursos en el nodo en marcha (autorización, alcance
    /// y capacidades). El servidor la usa en la siguiente consulta.
    pub fn publicar_instantanea(&self, id_nodo: &str, instantanea: &InstantaneaRecursos) {
        aplicar_instantanea_a_nodo(&self.nodo, id_nodo, instantanea);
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

pub(crate) fn escucha_descubrimiento() -> String {
    #[cfg(test)]
    {
        if let Some((escucha, _)) = DESCUBRIMIENTO_DE_PRUEBA.with(|actual| actual.borrow().clone())
        {
            return escucha;
        }
    }
    String::from(ESCUCHA_DESCUBRIMIENTO)
}

pub(crate) fn destino_difusion() -> String {
    #[cfg(test)]
    {
        if let Some((_, destino)) = DESCUBRIMIENTO_DE_PRUEBA.with(|actual| actual.borrow().clone())
        {
            return destino;
        }
    }
    String::from(DESTINO_DIFUSION)
}

/// Nombre visible del equipo elegido por el propietario (se guarda en disco).
static NOMBRE_EQUIPO: OnceLock<RwLock<Option<String>>> = OnceLock::new();

fn nombre_equipo_personalizado() -> &'static RwLock<Option<String>> {
    NOMBRE_EQUIPO.get_or_init(|| RwLock::new(None))
}

fn archivo_nombre_equipo() -> PathBuf {
    nexus_resources::ruta_base_datos()
        .parent()
        .map(|p| p.join("nombre_equipo.txt"))
        .unwrap_or_else(|| PathBuf::from("nombre_equipo.txt"))
}

fn limpiar_nombre_equipo(texto: &str) -> String {
    texto
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(32)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Carga el nombre guardado por el propietario. Si no hay, usa el nombre del sistema.
pub fn cargar_nombre_equipo() {
    if let Ok(texto) = std::fs::read_to_string(archivo_nombre_equipo()) {
        let limpio = limpiar_nombre_equipo(&texto);
        if !limpio.is_empty() {
            if let Ok(mut guard) = nombre_equipo_personalizado().write() {
                *guard = Some(limpio);
            }
        }
    }
}

/// Nombre visible actual del equipo: el elegido por el propietario o el del sistema.
pub fn nombre_equipo_actual() -> String {
    nombre_equipo_personalizado()
        .read()
        .ok()
        .and_then(|guard| guard.clone())
        .unwrap_or_else(nombre_equipo)
}

/// Guarda el nombre visible del equipo. Devuelve el nombre limpio o un error si está vacío.
pub fn guardar_nombre_equipo(texto: &str) -> Result<String, String> {
    let limpio = limpiar_nombre_equipo(texto);
    if limpio.is_empty() {
        return Err(String::from("Escribe un nombre de 1 a 32 caracteres."));
    }
    if !cfg!(test) {
        let ruta = archivo_nombre_equipo();
        if let Some(dir) = ruta.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        std::fs::write(&ruta, &limpio)
            .map_err(|error| format!("No se pudo guardar el nombre: {error}"))?;
    }
    if let Ok(mut guard) = nombre_equipo_personalizado().write() {
        *guard = Some(limpio.clone());
    }
    Ok(limpio)
}

/// Identidad del nodo local: identificador y nombre real del equipo.
///
/// El identificador sale de `nombre_equipo()` de `nexus-platform`, en minúsculas
/// y con guiones, para no depender de Windows.
pub fn identidad_nodo() -> (String, String) {
    let nombre = nombre_equipo_actual();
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

/// Arranca el servidor P2P en la dirección indicada, sin foto de recursos todavía.
#[cfg(test)]
pub fn iniciar_nodo_en(autorizado: bool, direccion: &str) -> Result<NodoEnEjecucion, String> {
    iniciar_nodo_con_instantanea(autorizado, None, false, direccion)
}

/// Resumen de recursos listo para mostrar en la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VistaRecursos {
    pub estado_supervision: String,
    pub cpu: String,
    pub memoria: String,
    pub gpu: String,
    pub almacenamiento: String,
    pub modelos: String,
    pub autorizados: String,
    pub disponibles: String,
    pub comprometidos: String,
    pub cambios: String,
}

fn formatear_bytes(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    let valor = bytes as f64;
    if valor >= GIB {
        format!("{:.1} GiB", valor / GIB)
    } else if valor >= MIB {
        format!("{:.0} MiB", valor / MIB)
    } else {
        format!("{bytes} B")
    }
}

fn listar_recursos(recursos: &[RecursoOferta]) -> String {
    if recursos.is_empty() {
        return String::from("Ninguno");
    }
    recursos
        .iter()
        .map(|recurso| {
            let cantidad = if recurso.cantidad.fract() == 0.0 {
                format!("{:.0}", recurso.cantidad)
            } else {
                format!("{:.1}", recurso.cantidad)
            };
            format!("{} ({} {})", recurso.nombre, cantidad, recurso.unidad)
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Texto de cada línea de la pantalla "Recursos del equipo".
pub fn describir_recursos(instantanea: &InstantaneaRecursos) -> VistaRecursos {
    let hardware = &instantanea.hardware;
    let cpu = match &hardware.cpu {
        nexus_platform::hardware::Detectado::Disponible(cpu) => {
            let fisicos = match cpu.nucleos_fisicos {
                Some(fisicos) => format!("{fisicos} físicos"),
                None => String::from("físicos desconocidos"),
            };
            format!(
                "Disponible · {} · {} lógicos, {}",
                cpu.nombre, cpu.nucleos_logicos, fisicos
            )
        }
        estado => String::from(estado.estado().como_texto()),
    };
    let memoria = match &hardware.memoria {
        nexus_platform::hardware::Detectado::Disponible(memoria) => format!(
            "Disponible · {} totales · {} disponibles · {} en uso (RAM física)",
            formatear_bytes(memoria.total_bytes),
            formatear_bytes(memoria.disponible_bytes),
            formatear_bytes(memoria.usada_bytes)
        ),
        estado => String::from(estado.estado().como_texto()),
    };
    let gpu = match &hardware.gpu {
        nexus_platform::hardware::Detectado::Disponible(gpus) => {
            let texto = gpus
                .iter()
                .map(|gpu| {
                    let memoria = gpu
                        .memoria_bytes
                        .map(formatear_bytes)
                        .unwrap_or_else(|| String::from("memoria desconocida"));
                    match &gpu.fabricante {
                        Some(fabricante) if !fabricante.trim().is_empty() => {
                            format!("{} ({fabricante}, {memoria})", gpu.modelo)
                        }
                        _ => format!("{} ({memoria})", gpu.modelo),
                    }
                })
                .collect::<Vec<_>>()
                .join(" · ");
            format!("Disponible · {texto}")
        }
        estado => String::from(estado.estado().como_texto()),
    };
    let almacenamiento = match &hardware.almacenamiento {
        nexus_platform::hardware::Detectado::Disponible(unidades) => {
            let total: u64 = unidades.iter().map(|u| u.total_bytes).sum();
            let disponible: u64 = unidades.iter().map(|u| u.disponible_bytes).sum();
            format!(
                "Disponible · {} unidad(es) · {} libres de {}",
                unidades.len(),
                formatear_bytes(disponible),
                formatear_bytes(total)
            )
        }
        estado => String::from(estado.estado().como_texto()),
    };
    let modelos = match &hardware.modelos {
        nexus_platform::hardware::Detectado::Disponible(modelos) if modelos.is_empty() => {
            String::from("Sin modelos detectados en las carpetas configuradas")
        }
        nexus_platform::hardware::Detectado::Disponible(modelos) => {
            let nombres: Vec<String> = modelos
                .iter()
                .take(6)
                .map(|modelo| modelo.nombre.clone())
                .collect();
            let extra = if modelos.len() > 6 {
                format!(" y {} más", modelos.len() - 6)
            } else {
                String::new()
            };
            format!(
                "Disponible · {} modelo(s): {}{}",
                modelos.len(),
                nombres.join(", "),
                extra
            )
        }
        estado => String::from(estado.estado().como_texto()),
    };
    let cambios = if instantanea.cambios.is_empty() {
        String::from("Sin cambios recientes")
    } else {
        instantanea.cambios.join("; ")
    };
    VistaRecursos {
        estado_supervision: instantanea.estado_supervision.como_texto().to_string(),
        cpu,
        memoria,
        gpu,
        almacenamiento,
        modelos,
        autorizados: listar_recursos(&instantanea.autorizados),
        disponibles: listar_recursos(&instantanea.disponibles),
        comprometidos: if instantanea.comprometidos.is_empty() {
            String::from("Ninguno (todavía no se ejecutan tareas de IA)")
        } else {
            listar_recursos(&instantanea.comprometidos)
        },
        cambios,
    }
}

/// Recupera el consentimiento guardado: `true` solo si hay autorización activa.
pub fn recuperar_consentimiento(almacen: &AlmacenAutorizaciones) -> bool {
    matches!(almacen.activa(), Ok(Some(autorizacion)) if autorizacion.activa())
}

/// Recupera el modo de participación guardado (Consumidor por defecto).
pub fn recuperar_modo_participacion(almacen: &AlmacenAutorizaciones) -> ModoParticipacion {
    almacen
        .modo_participacion()
        .unwrap_or(ModoParticipacion::Consumidor)
}

/// Guarda el modo de participación en SQLite y devuelve el modo persistido.
pub fn guardar_modo_participacion(
    almacen: &mut AlmacenAutorizaciones,
    modo: ModoParticipacion,
) -> Result<ModoParticipacion, String> {
    almacen
        .guardar_modo_participacion(modo)
        .map_err(|error| error.to_string())?;
    Ok(modo)
}

/// Tiempo máximo de espera al enviar una tarea por TCP a otro nodo.
pub const TIMEOUT_TAREA: Duration = Duration::from_secs(5);

/// Resultado formateado de una tarea enviada, listo para la interfaz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoTareaVista {
    pub id_tarea: String,
    pub id_ejecutor: String,
    pub aceptada: bool,
    pub completada: bool,
    pub resultado: String,
    pub error: String,
}

/// Convierte la respuesta binaria de una tarea a texto legible según su tipo.
pub fn formatear_resultado_tarea(
    tipo: &str,
    respuesta: &v1::RespuestaTarea,
) -> ResultadoTareaVista {
    let resultado = if !respuesta.completada {
        String::new()
    } else if tipo == "contar" && respuesta.resultado.len() == 8 {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&respuesta.resultado);
        format!("{} byte(s)", u64::from_le_bytes(bytes))
    } else {
        match String::from_utf8(respuesta.resultado.clone()) {
            Ok(texto) => texto,
            Err(_) => format!("{} byte(s) binarios", respuesta.resultado.len()),
        }
    };
    ResultadoTareaVista {
        id_tarea: respuesta.id_tarea.clone(),
        id_ejecutor: respuesta.id_nodo_ejecutor.clone(),
        aceptada: respuesta.aceptada,
        completada: respuesta.completada,
        resultado,
        error: respuesta.error.clone(),
    }
}

/// Envía una tarea de prueba (`echo`, `contar` o `mayusculas`) a un nodo remoto por TCP.
pub fn enviar_tarea_remota(
    destino: &str,
    tipo: &str,
    entrada: &str,
    id_tarea: String,
) -> Result<ResultadoTareaVista, String> {
    let direccion: SocketAddr = destino
        .trim()
        .parse()
        .map_err(|_| String::from("Dirección inválida. Usa el formato IP:puerto"))?;
    let tipo = tipo.trim();
    if !matches!(tipo, "echo" | "contar" | "mayusculas") {
        return Err(format!("Tipo de tarea no soportado: {tipo}"));
    }
    let (id_local, nombre_local) = identidad_nodo();
    let cliente = NodoP2p::nuevo(id_local.clone(), nombre_local);
    let solicitud = v1::SolicitudTarea {
        id_tarea,
        id_nodo_origen: id_local,
        tipo: tipo.to_string(),
        carga: entrada.as_bytes().to_vec(),
        cpu_requerida: 1,
        memoria_requerida_mb: 64,
    };
    let runtime =
        Runtime::new().map_err(|error| format!("No se pudo crear el runtime: {error}"))?;
    let respuesta = runtime
        .block_on(async {
            tokio::time::timeout(TIMEOUT_TAREA, cliente.enviar_tarea(direccion, solicitud)).await
        })
        .map_err(|_| String::from("Tiempo de espera agotado al conectar con el equipo"))?
        .map_err(|error| format!("No se pudo enviar la tarea: {error}"))?;
    Ok(formatear_resultado_tarea(tipo, &respuesta))
}

/// Indica si el nodo debe aceptar ejecutar tareas para otros según el modo guardado.
pub fn acepta_tareas_segun_modo(almacen: &AlmacenAutorizaciones) -> bool {
    recuperar_modo_participacion(almacen).puede_ejecutar_tareas()
}

/// Otorga (o actualiza) el consentimiento explícito en SQLite con los límites y el
/// alcance calculados a partir de la última supervisión.
pub fn otorgar_consentimiento(
    almacen: &mut AlmacenAutorizaciones,
    admin: &mut AdministradorRecursos,
) -> Result<(), String> {
    let limites = admin.limites();
    admin.fijar_autorizacion(true);
    let alcance = admin
        .ultima()
        .map(|instantanea| alcance_permitido(&instantanea.autorizados))
        .unwrap_or_default();
    let hay_activa = matches!(almacen.activa(), Ok(Some(_)));
    if hay_activa {
        almacen
            .actualizar_limites(&limites)
            .map_err(|error| error.to_string())?;
        almacen
            .actualizar_alcance_activo(alcance)
            .map_err(|error| error.to_string())?;
    } else {
        almacen
            .otorgar_con_limites(alcance, &limites)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Retira el consentimiento de inmediato: borra la autorización activa en SQLite y
/// deja el administrador sin recursos autorizados.
pub fn revocar_consentimiento(
    almacen: &mut AlmacenAutorizaciones,
    admin: &mut AdministradorRecursos,
) -> Result<bool, String> {
    admin.fijar_autorizacion(false);
    almacen.retirar().map_err(|error| error.to_string())
}

/// Valida, guarda y aplica límites nuevos. Si hay autorización activa, actualiza su
/// alcance en SQLite. Devuelve `true` si hay autorización activa.
pub fn guardar_limites_consentimiento(
    almacen: &mut AlmacenAutorizaciones,
    admin: &mut AdministradorRecursos,
    limites: LimitesRecursos,
) -> Result<bool, String> {
    limites.validar()?;
    almacen
        .actualizar_limites(&limites)
        .map_err(|error| error.to_string())?;
    admin.fijar_limites(limites);
    if admin.autorizado() {
        if let Some(instantanea) = admin.ultima() {
            let alcance = alcance_permitido(&instantanea.autorizados);
            almacen
                .actualizar_alcance_activo(alcance)
                .map_err(|error| error.to_string())?;
        }
    }
    Ok(admin.autorizado())
}

/// Ejecuta una supervisión con detección real de hardware y actualiza el administrador.
pub fn supervisar_una_vez(
    admin: &mut AdministradorRecursos,
    config: &ConfiguracionHardware,
    ahora: i64,
) -> InstantaneaRecursos {
    let hardware = nexus_platform::detectar_hardware_con(config);
    admin.actualizar(hardware, ahora)
}

fn tipo_proto(tipo: TipoRecurso) -> v1::TipoRecurso {
    match tipo {
        TipoRecurso::Cpu => v1::TipoRecurso::Cpu,
        TipoRecurso::Gpu => v1::TipoRecurso::Gpu,
        TipoRecurso::Memoria => v1::TipoRecurso::Memoria,
        TipoRecurso::Disco => v1::TipoRecurso::Disco,
        TipoRecurso::Modelo => v1::TipoRecurso::Modelo,
    }
}

fn recortar(texto: &str, maximo: usize) -> String {
    texto.trim().chars().take(maximo).collect()
}

/// Convierte recursos a mensajes de Protocol Buffers.
pub fn recursos_proto(recursos: &[RecursoOferta]) -> Vec<v1::Recurso> {
    recursos
        .iter()
        .map(|recurso| v1::Recurso {
            tipo: tipo_proto(recurso.tipo) as i32,
            nombre: recortar(&recurso.nombre, 128),
            cantidad: recurso.cantidad,
            unidad: recortar(&recurso.unidad, 16),
        })
        .collect()
}

/// Construye el resumen de capacidades que se comparte con otros nodos.
/// No incluye rutas privadas ni nombres de archivos personales.
pub fn capacidades_proto(id_nodo: &str, instantanea: &InstantaneaRecursos) -> v1::CapacidadesNodo {
    let hardware = &instantanea.hardware;
    let cpu = hardware.cpu.valor();
    let memoria = hardware.memoria.valor();
    let almacenamiento = hardware.almacenamiento.valor();
    let gpus = hardware.gpu.valor();
    let modelos = hardware.modelos.valor();

    let almacenamiento_proto = almacenamiento.map(|unidades| v1::CapacidadAlmacenamiento {
        unidades: u32::try_from(unidades.len()).unwrap_or(u32::MAX),
        total_bytes: unidades
            .iter()
            .fold(0u64, |suma, unidad| suma.saturating_add(unidad.total_bytes)),
        disponible_bytes: unidades.iter().fold(0u64, |suma, unidad| {
            suma.saturating_add(unidad.disponible_bytes)
        }),
    });

    v1::CapacidadesNodo {
        id_nodo: id_nodo.to_string(),
        version_protocolo: VERSION_PROTOCOLO,
        estado: v1::EstadoNodo::Activo as i32,
        cpu_detectada: cpu.is_some(),
        cpu: cpu.map(|cpu| v1::CapacidadCpu {
            nombre: recortar(&cpu.nombre, 128),
            nucleos_fisicos: cpu.nucleos_fisicos.unwrap_or(0),
            nucleos_fisicos_conocidos: cpu.nucleos_fisicos.is_some(),
            nucleos_logicos: cpu.nucleos_logicos,
        }),
        memoria_detectada: memoria.is_some(),
        memoria: memoria.map(|memoria| v1::CapacidadMemoria {
            total_bytes: memoria.total_bytes,
            disponible_bytes: memoria.disponible_bytes,
            usada_bytes: memoria.usada_bytes,
        }),
        almacenamiento_detectado: almacenamiento_proto.is_some(),
        almacenamiento: almacenamiento_proto,
        gpu_detectada: gpus.is_some(),
        gpus: gpus
            .map(|lista| {
                lista
                    .iter()
                    .take(16)
                    .map(|gpu| v1::CapacidadGpu {
                        fabricante: gpu
                            .fabricante
                            .as_deref()
                            .map(|nombre| recortar(nombre, 128))
                            .unwrap_or_default(),
                        modelo: recortar(&gpu.modelo, 128),
                        memoria_bytes: gpu.memoria_bytes.unwrap_or(0),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        modelos_detectados: modelos.is_some(),
        modelos: modelos
            .map(|lista| {
                lista
                    .iter()
                    .take(256)
                    .map(|modelo| v1::CapacidadModelo {
                        nombre: recortar(&modelo.nombre, 128),
                        formato: recortar(&modelo.formato, 16),
                        tamano_bytes: modelo.tamano_bytes,
                    })
                    .collect()
            })
            .unwrap_or_default(),
        recursos_disponibles: recursos_proto(&instantanea.disponibles),
        recursos_autorizados: recursos_proto(&instantanea.autorizados),
    }
}

/// Aplica una foto de recursos a un nodo P2P: sin autorización borra todo lo compartido.
pub fn aplicar_instantanea_a_nodo(
    nodo: &NodoP2p,
    id_nodo: &str,
    instantanea: &InstantaneaRecursos,
) {
    if !puede_compartir(instantanea.autorizado) {
        nodo.actualizar_compartido(false, Vec::new(), Vec::new(), None);
        return;
    }
    nodo.actualizar_compartido(
        true,
        recursos_proto(&instantanea.autorizados),
        recursos_proto(&instantanea.disponibles),
        Some(capacidades_proto(id_nodo, instantanea)),
    );
}

/// Inicia el nodo con la última foto de recursos (si existe) para compartir capacidades.
/// Si no hay foto todavía, el nodo arranca autorizado con listas vacías y se actualiza
/// en cuanto llega la primera supervisión. `acepta_tareas` indica si el nodo ejecuta
/// tareas para otros (colaborador o híbrido).
pub fn iniciar_nodo_con(
    autorizado: bool,
    instantanea: Option<&InstantaneaRecursos>,
    acepta_tareas: bool,
) -> Result<NodoEnEjecucion, String> {
    iniciar_nodo_con_instantanea(autorizado, instantanea, acepta_tareas, &direccion_escucha())
}

/// Igual que [`iniciar_nodo_con`], escuchando en la dirección indicada.
pub fn iniciar_nodo_con_instantanea(
    autorizado: bool,
    instantanea: Option<&InstantaneaRecursos>,
    acepta_tareas: bool,
    direccion: &str,
) -> Result<NodoEnEjecucion, String> {
    if !puede_compartir(autorizado) {
        return Err(String::from(
            "No se puede iniciar: falta autorización del propietario",
        ));
    }
    let runtime =
        Runtime::new().map_err(|error| format!("No se pudo crear el runtime: {error}"))?;
    let (id_nodo, _) = identidad_nodo();
    let nodo = match instantanea {
        Some(instantanea) => {
            let (_, nombre) = identidad_nodo();
            let nodo = NodoP2p::nuevo(id_nodo.clone(), nombre);
            aplicar_instantanea_a_nodo(&nodo, &id_nodo, instantanea);
            nodo
        }
        None => crear_nodo(true),
    };
    nodo.establecer_acepta_tareas(acepta_tareas);
    let servidor = runtime
        .block_on(nodo.clone().escuchar(direccion))
        .map_err(|error| format!("No se pudo iniciar el nodo en {direccion}: {error}"))?;
    Ok(NodoEnEjecucion {
        runtime,
        servidor,
        descubrimiento: None,
        nodo,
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
    fn el_nombre_del_equipo_se_limpia_y_se_acota() {
        assert_eq!(limpiar_nombre_equipo("  Mi PC\n"), "Mi PC");
        assert!(limpiar_nombre_equipo("   ").is_empty());
        assert_eq!(limpiar_nombre_equipo(&"a".repeat(60)).chars().count(), 32);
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

    // --- Datos sintéticos SOLO para estas pruebas unitarias (no métricas reales) ---

    use nexus_platform::hardware::{
        CpuInfo, Detectado, Hardware, MemoriaInfo, ModeloLocal, UnidadInfo,
    };

    const MIB_PRUEBA: u64 = 1024 * 1024;

    fn hardware_sintetico() -> Hardware {
        Hardware {
            cpu: Detectado::Disponible(CpuInfo {
                nombre: "CPU de prueba".into(),
                nucleos_fisicos: Some(4),
                nucleos_logicos: 8,
            }),
            memoria: Detectado::Disponible(MemoriaInfo {
                total_bytes: 16 * 1024 * MIB_PRUEBA,
                disponible_bytes: 8 * 1024 * MIB_PRUEBA,
                usada_bytes: 8 * 1024 * MIB_PRUEBA,
            }),
            almacenamiento: Detectado::Disponible(vec![UnidadInfo {
                nombre: "C:".into(),
                punto_montaje: "C:\\".into(),
                sistema_archivos: Some("NTFS".into()),
                total_bytes: 500 * 1024 * MIB_PRUEBA,
                disponible_bytes: 200 * 1024 * MIB_PRUEBA,
                removible: false,
            }]),
            gpu: Detectado::NoDisponible,
            modelos: Detectado::Disponible(vec![ModeloLocal {
                nombre: "modelo-prueba.gguf".into(),
                formato: "gguf".into(),
                tamano_bytes: 10,
            }]),
        }
    }

    fn ruta_temporal_app(nombre: &str) -> std::path::PathBuf {
        static CONTADOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        std::env::temp_dir()
            .join(format!(
                "nexus-app-{nombre}-{}-{}",
                std::process::id(),
                CONTADOR.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            ))
            .join("nexus.db")
    }

    #[test]
    fn el_consentimiento_persiste_con_limites_y_alcance_segun_el_hardware() {
        let ruta = ruta_temporal_app("consentimiento");
        let limite = LimitesRecursos::nuevo(50, 20, 512, 256, 1).unwrap();
        {
            let mut almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            assert!(!recuperar_consentimiento(&almacen));
            let mut admin = AdministradorRecursos::nuevo(limite, false);
            // Foto calculada con hardware sintético de prueba.
            admin.actualizar(hardware_sintetico(), 1000);

            otorgar_consentimiento(&mut almacen, &mut admin).unwrap();

            assert!(recuperar_consentimiento(&almacen));
            assert_eq!(almacen.limites().unwrap(), limite);
            let alcance = almacen.recursos_permitidos().unwrap();
            assert!(alcance.iter().any(|r| r.tipo == TipoRecurso::Cpu));
            // El hardware sintético no tiene GPU: no se ofrece GPU.
            assert!(alcance.iter().all(|r| r.tipo != TipoRecurso::Gpu));
            assert!(alcance.iter().any(|r| r.tipo == TipoRecurso::Memoria));
            assert!(alcance.iter().any(|r| r.tipo == TipoRecurso::Modelo));
        }
        // Simula reiniciar la aplicación: se reabre la base del disco.
        {
            let almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            assert!(recuperar_consentimiento(&almacen));
            assert_eq!(
                almacen.limites().unwrap(),
                LimitesRecursos::nuevo(50, 20, 512, 256, 1).unwrap()
            );
        }
        limpiar_temporal_app(&ruta);
    }

    #[test]
    fn revocar_el_consentimiento_lo_quita_de_sqlite_y_del_administrador() {
        let ruta = ruta_temporal_app("revocar");
        let mut almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), false);
        admin.actualizar(hardware_sintetico(), 1000);
        otorgar_consentimiento(&mut almacen, &mut admin).unwrap();
        assert!(!admin.ultima().unwrap().autorizados.is_empty());

        assert!(revocar_consentimiento(&mut almacen, &mut admin).unwrap());

        assert!(!recuperar_consentimiento(&almacen));
        assert!(admin.ultima().unwrap().autorizados.is_empty());
        assert!(almacen.recursos_permitidos().unwrap().is_empty());
        let historial = almacen.historial().unwrap();
        assert_eq!(historial.len(), 1);
        assert!(!historial[0].activa());
        limpiar_temporal_app(&ruta);
    }

    #[test]
    fn guardar_limites_actualiza_la_autorizacion_activa_y_rechaza_invalidos() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), false);
        admin.actualizar(hardware_sintetico(), 1000);
        otorgar_consentimiento(&mut almacen, &mut admin).unwrap();

        let nuevos = LimitesRecursos::nuevo(50, 0, 0, 0, 0).unwrap();
        assert!(guardar_limites_consentimiento(&mut almacen, &mut admin, nuevos).unwrap());

        assert_eq!(almacen.limites().unwrap(), nuevos);
        // Sin RAM ni GPU ni modelos: el alcance activo solo tiene CPU.
        let alcance = almacen.recursos_permitidos().unwrap();
        assert_eq!(alcance.len(), 1);
        assert_eq!(alcance[0].tipo, TipoRecurso::Cpu);
        let activa = almacen.activa().unwrap().unwrap();
        assert_eq!(
            almacen.limites_de_autorizacion(activa.id).unwrap(),
            Some(nuevos)
        );

        let invalidos = LimitesRecursos {
            cpu_porcentaje: 200,
            ..nuevos
        };
        assert!(guardar_limites_consentimiento(&mut almacen, &mut admin, invalidos).is_err());
        assert_eq!(almacen.limites().unwrap(), nuevos);
    }

    #[test]
    fn el_nodo_iniciado_comparte_capacidades_y_las_actualiza_en_caliente() {
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), true);
        let instantanea = admin.actualizar(hardware_sintetico(), 1000);
        let nodo = iniciar_nodo_con_instantanea(true, Some(&instantanea), true, "127.0.0.1:0")
            .expect("no se pudo iniciar el nodo");
        let cliente = NodoP2p::nuevo("cliente-prueba", "PC-B");
        let runtime = Runtime::new().expect("runtime del cliente");

        let respuesta = runtime
            .block_on(cliente.conectar(nodo.direccion()))
            .expect("conexión correcta");

        assert!(respuesta.autorizado);
        assert_eq!(respuesta.id_nodo, identidad_nodo().0);
        assert_eq!(respuesta.recursos, respuesta.recursos_disponibles);
        let capacidades = respuesta.capacidades.expect("debía traer capacidades");
        assert_eq!(capacidades.id_nodo, identidad_nodo().0);
        assert_eq!(capacidades.version_protocolo, VERSION_PROTOCOLO);
        assert!(capacidades.cpu_detectada);
        assert_eq!(capacidades.cpu.unwrap().nucleos_logicos, 8);
        assert!(capacidades.memoria_detectada);
        assert!(!capacidades.gpu_detectada);
        assert!(capacidades.modelos_detectados);
        assert_eq!(capacidades.modelos.len(), 1);
        assert_eq!(capacidades.modelos[0].nombre, "modelo-prueba.gguf");

        // Retirar la autorización y publicar la foto nueva en el nodo en marcha.
        admin.fijar_autorizacion(false);
        let revocada = admin.recalcular(1005).expect("recalcular");
        nodo.publicar_instantanea(&identidad_nodo().0, &revocada);

        let despues = runtime
            .block_on(cliente.conectar(nodo.direccion()))
            .expect("conexión correcta");
        assert!(!despues.autorizado);
        assert!(despues.recursos.is_empty());
        assert!(despues.recursos_disponibles.is_empty());
        assert!(despues.capacidades.is_none());
        nodo.detener();
    }

    #[test]
    fn describir_recursos_muestra_estados_reales_y_limitaciones() {
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), true);
        let instantanea = admin.actualizar(hardware_sintetico(), 1000);

        let vista = describir_recursos(&instantanea);

        assert_eq!(vista.estado_supervision, "Activa");
        assert!(vista.cpu.contains("CPU de prueba"), "cpu: {}", vista.cpu);
        assert!(vista.cpu.contains("8 lógicos"), "cpu: {}", vista.cpu);
        assert!(vista.memoria.contains("GiB"), "ram: {}", vista.memoria);
        assert!(vista.memoria.contains("RAM física"));
        assert_eq!(vista.gpu, "No disponible");
        assert!(vista.almacenamiento.contains("1 unidad(es)"));
        assert!(vista.modelos.contains("modelo-prueba.gguf"));
        assert!(vista.autorizados.contains("CPU"));
        assert!(vista.disponibles.contains("RAM"));
        assert!(vista.comprometidos.contains("no se ejecutan tareas"));

        let vacia = AdministradorRecursos::nuevo(LimitesRecursos::default(), false)
            .actualizar(Hardware::vacio(), 1000);
        let vista_vacia = describir_recursos(&vacia);
        assert_eq!(vista_vacia.estado_supervision, "Con errores");
        assert_eq!(vista_vacia.cpu, "No disponible");
        assert_eq!(vista_vacia.gpu, "No disponible");
        assert_eq!(vista_vacia.autorizados, "Ninguno");
        assert_eq!(vista_vacia.disponibles, "Ninguno");
    }

    fn limpiar_temporal_app(ruta: &std::path::Path) {
        if let Some(carpeta) = ruta.parent() {
            let _ = std::fs::remove_dir_all(carpeta);
        }
    }
}
