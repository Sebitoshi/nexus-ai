//! Almacén SQLite de la autorización del propietario y de los recursos permitidos.
//!
//! La base vive en `directorio_datos()` de `nexus-platform` (vía [`crate::ruta_base_datos`]).
//! Cada autorización guarda su fecha, su alcance (los recursos permitidos) y,
//! si se retira, la fecha de retirada. El historial no se borra.

use std::fmt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};

use crate::limites::LimitesRecursos;
use crate::ruta_base_datos;

/// Modo de participación del nodo en la red.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoParticipacion {
    /// Solo consume tareas: envía tareas a otros nodos, no ejecuta para otros.
    Consumidor,
    /// Solo colabora: ejecuta tareas para otros nodos, no envía las propias.
    Colaborador,
    /// Híbrido: puede enviar y ejecutar tareas.
    Hibrido,
}

impl ModoParticipacion {
    fn como_texto(self) -> &'static str {
        match self {
            ModoParticipacion::Consumidor => "consumidor",
            ModoParticipacion::Colaborador => "colaborador",
            ModoParticipacion::Hibrido => "hibrido",
        }
    }

    fn desde_texto(texto: &str) -> Option<Self> {
        match texto {
            "consumidor" => Some(ModoParticipacion::Consumidor),
            "colaborador" => Some(ModoParticipacion::Colaborador),
            "hibrido" => Some(ModoParticipacion::Hibrido),
            _ => None,
        }
    }

    /// Devuelve `true` si el nodo puede enviar tareas.
    pub fn puede_enviar_tareas(self) -> bool {
        matches!(
            self,
            ModoParticipacion::Consumidor | ModoParticipacion::Hibrido
        )
    }

    /// Devuelve `true` si el nodo puede ejecutar tareas para otros.
    pub fn puede_ejecutar_tareas(self) -> bool {
        matches!(
            self,
            ModoParticipacion::Colaborador | ModoParticipacion::Hibrido
        )
    }
}

/// Tipo de recurso que el propietario puede autorizar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoRecurso {
    Cpu,
    Gpu,
    Memoria,
    Disco,
    Modelo,
}

impl TipoRecurso {
    fn como_texto(self) -> &'static str {
        match self {
            TipoRecurso::Cpu => "cpu",
            TipoRecurso::Gpu => "gpu",
            TipoRecurso::Memoria => "memoria",
            TipoRecurso::Disco => "disco",
            TipoRecurso::Modelo => "modelo",
        }
    }

    fn desde_texto(texto: &str) -> Option<Self> {
        match texto {
            "cpu" => Some(TipoRecurso::Cpu),
            "gpu" => Some(TipoRecurso::Gpu),
            "memoria" => Some(TipoRecurso::Memoria),
            "disco" => Some(TipoRecurso::Disco),
            "modelo" => Some(TipoRecurso::Modelo),
            _ => None,
        }
    }
}

/// Recurso permitido por el propietario. Forma parte del alcance de la autorización.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecursoPermitido {
    pub tipo: TipoRecurso,
    pub nombre: String,
}

/// Autorización del propietario con su fecha, su alcance y su retirada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Autorizacion {
    /// Número de la autorización en la base de datos.
    pub id: i64,
    /// Fecha en que se otorgó (segundos desde 1970-01-01, UTC).
    pub otorgada_en: i64,
    /// Fecha en que se retiró, o `None` si sigue activa.
    pub retirada_en: Option<i64>,
    /// Recursos que el propietario permitió compartir.
    pub recursos: Vec<RecursoPermitido>,
}

impl Autorizacion {
    /// Devuelve `true` solo si la autorización no fue retirada.
    pub fn activa(&self) -> bool {
        self.retirada_en.is_none()
    }
}

/// Errores del almacén de autorizaciones.
#[derive(Debug)]
pub enum ErrorAlmacen {
    /// Error de archivo al crear la carpeta o abrir la base.
    Io(std::io::Error),
    /// Error de SQLite.
    Base(rusqlite::Error),
    /// Dato guardado que no se puede interpretar.
    Dato(String),
}

impl fmt::Display for ErrorAlmacen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorAlmacen::Io(error) => write!(f, "error de archivo: {error}"),
            ErrorAlmacen::Base(error) => write!(f, "error de base de datos: {error}"),
            ErrorAlmacen::Dato(detalle) => {
                write!(f, "dato inválido en la base de datos: {detalle}")
            }
        }
    }
}

impl std::error::Error for ErrorAlmacen {}

impl From<std::io::Error> for ErrorAlmacen {
    fn from(error: std::io::Error) -> Self {
        ErrorAlmacen::Io(error)
    }
}

impl From<rusqlite::Error> for ErrorAlmacen {
    fn from(error: rusqlite::Error) -> Self {
        ErrorAlmacen::Base(error)
    }
}

/// Alias de resultado del almacén.
pub type Resultado<T> = Result<T, ErrorAlmacen>;

/// Momento actual en segundos desde 1970-01-01 (UTC).
pub fn ahora_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duracion| duracion.as_secs() as i64)
        .unwrap_or(0)
}

/// Base de datos de autorizaciones del propietario.
pub struct AlmacenAutorizaciones {
    conexion: Connection,
}

impl AlmacenAutorizaciones {
    /// Abre o crea la base en `ruta_base_datos()`, que usa `directorio_datos()` de `nexus-platform`.
    pub fn abrir() -> Resultado<Self> {
        Self::abrir_en(&ruta_base_datos())
    }

    /// Abre o crea la base en la ruta indicada. Crea la carpeta si no existe.
    pub fn abrir_en(ruta: &Path) -> Resultado<Self> {
        if let Some(carpeta) = ruta.parent() {
            std::fs::create_dir_all(carpeta)?;
        }
        let conexion = Connection::open(ruta)?;
        Self::desde_conexion(conexion)
    }

    /// Base en memoria, para pruebas.
    pub fn en_memoria() -> Resultado<Self> {
        let conexion = Connection::open_in_memory()?;
        Self::desde_conexion(conexion)
    }

    fn desde_conexion(conexion: Connection) -> Resultado<Self> {
        conexion.execute_batch(
            "CREATE TABLE IF NOT EXISTS autorizaciones (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                otorgada_en INTEGER NOT NULL,
                retirada_en INTEGER
            );
            CREATE TABLE IF NOT EXISTS recursos_permitidos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                autorizacion_id INTEGER NOT NULL
                    REFERENCES autorizaciones(id) ON DELETE CASCADE,
                tipo TEXT NOT NULL,
                nombre TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS limites_recursos (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                cpu_porcentaje INTEGER NOT NULL,
                gpu_porcentaje INTEGER NOT NULL,
                memoria_mb INTEGER NOT NULL,
                almacenamiento_mb INTEGER NOT NULL,
                max_modelos INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS limites_autorizacion (
                autorizacion_id INTEGER PRIMARY KEY
                    REFERENCES autorizaciones(id) ON DELETE CASCADE,
                cpu_porcentaje INTEGER NOT NULL,
                gpu_porcentaje INTEGER NOT NULL,
                memoria_mb INTEGER NOT NULL,
                almacenamiento_mb INTEGER NOT NULL,
                max_modelos INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS modo_participacion (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                modo TEXT NOT NULL
            );",
        )?;
        Ok(Self { conexion })
    }

    /// Guarda una autorización nueva con la fecha actual y el alcance indicado.
    pub fn otorgar(&mut self, recursos: Vec<RecursoPermitido>) -> Resultado<Autorizacion> {
        self.otorgar_en(recursos, ahora_unix())
    }

    /// Igual que [`Self::otorgar`], con la fecha indicada (segundos desde 1970, UTC).
    pub fn otorgar_en(
        &mut self,
        recursos: Vec<RecursoPermitido>,
        otorgada_en: i64,
    ) -> Resultado<Autorizacion> {
        let limites = self.limites()?;
        let transaccion = self.conexion.transaction()?;
        transaccion.execute(
            "INSERT INTO autorizaciones (otorgada_en, retirada_en) VALUES (?1, NULL)",
            params![otorgada_en],
        )?;
        let id = transaccion.last_insert_rowid();
        for recurso in &recursos {
            transaccion.execute(
                "INSERT INTO recursos_permitidos (autorizacion_id, tipo, nombre)
                 VALUES (?1, ?2, ?3)",
                params![id, recurso.tipo.como_texto(), recurso.nombre],
            )?;
        }
        transaccion.execute(
            "INSERT INTO limites_autorizacion (autorizacion_id, cpu_porcentaje, gpu_porcentaje,
                memoria_mb, almacenamiento_mb, max_modelos)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                i64::from(limites.cpu_porcentaje),
                i64::from(limites.gpu_porcentaje),
                limite_a_i64(limites.memoria_mb)?,
                limite_a_i64(limites.almacenamiento_mb)?,
                i64::from(limites.max_modelos)
            ],
        )?;
        transaccion.commit()?;
        Ok(Autorizacion {
            id,
            otorgada_en,
            retirada_en: None,
            recursos,
        })
    }

    /// Autorización activa (no retirada), si existe la más reciente.
    pub fn activa(&self) -> Resultado<Option<Autorizacion>> {
        let fila = self
            .conexion
            .query_row(
                "SELECT id, otorgada_en, retirada_en FROM autorizaciones
                 WHERE retirada_en IS NULL ORDER BY id DESC LIMIT 1",
                [],
                |fila| {
                    Ok((
                        fila.get::<_, i64>(0)?,
                        fila.get::<_, i64>(1)?,
                        fila.get::<_, Option<i64>>(2)?,
                    ))
                },
            )
            .optional()?;
        match fila {
            Some((id, otorgada_en, retirada_en)) => {
                let recursos = self.recursos_de(id)?;
                Ok(Some(Autorizacion {
                    id,
                    otorgada_en,
                    retirada_en,
                    recursos,
                }))
            }
            None => Ok(None),
        }
    }

    /// Alcance de la autorización activa. Lista vacía si no hay autorización activa.
    pub fn recursos_permitidos(&self) -> Resultado<Vec<RecursoPermitido>> {
        Ok(self
            .activa()?
            .map(|autorizacion| autorizacion.recursos)
            .unwrap_or_default())
    }

    /// Retira la autorización activa con la fecha actual. Devuelve `true` si retiró alguna.
    pub fn retirar(&mut self) -> Resultado<bool> {
        self.retirar_en(ahora_unix())
    }

    /// Retira la autorización activa con la fecha indicada. Devuelve `true` si retiró alguna.
    pub fn retirar_en(&mut self, retirada_en: i64) -> Resultado<bool> {
        let cambiadas = self.conexion.execute(
            "UPDATE autorizaciones SET retirada_en = ?1 WHERE retirada_en IS NULL",
            params![retirada_en],
        )?;
        Ok(cambiadas > 0)
    }

    /// Todas las autorizaciones, activas y retiradas, de la más reciente a la más vieja.
    pub fn historial(&self) -> Resultado<Vec<Autorizacion>> {
        let filas: Vec<(i64, i64, Option<i64>)> = {
            let mut sentencia = self.conexion.prepare(
                "SELECT id, otorgada_en, retirada_en FROM autorizaciones ORDER BY id DESC",
            )?;
            let resultado = sentencia.query_map([], |fila| {
                Ok((
                    fila.get::<_, i64>(0)?,
                    fila.get::<_, i64>(1)?,
                    fila.get::<_, Option<i64>>(2)?,
                ))
            })?;
            resultado.collect::<Result<Vec<_>, _>>()?
        };
        let mut autorizaciones = Vec::with_capacity(filas.len());
        for (id, otorgada_en, retirada_en) in filas {
            let recursos = self.recursos_de(id)?;
            autorizaciones.push(Autorizacion {
                id,
                otorgada_en,
                retirada_en,
                recursos,
            });
        }
        Ok(autorizaciones)
    }

    /// Guarda los límites configurados por el propietario.
    pub fn guardar_limites(&mut self, limites: &LimitesRecursos) -> Resultado<()> {
        limites.validar().map_err(ErrorAlmacen::Dato)?;
        self.escribir_limites(limites)
    }

    /// Límites guardados. Si nunca se guardaron, devuelve los límites conservadores por defecto.
    pub fn limites(&self) -> Resultado<LimitesRecursos> {
        let fila = self
            .conexion
            .query_row(
                "SELECT cpu_porcentaje, gpu_porcentaje, memoria_mb, almacenamiento_mb, max_modelos
                 FROM limites_recursos WHERE id = 1",
                [],
                |fila| {
                    Ok((
                        fila.get::<_, i64>(0)?,
                        fila.get::<_, i64>(1)?,
                        fila.get::<_, i64>(2)?,
                        fila.get::<_, i64>(3)?,
                        fila.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;
        match fila {
            Some((cpu, gpu, memoria, almacenamiento, modelos)) => {
                limites_desde_fila(cpu, gpu, memoria, almacenamiento, modelos)
            }
            None => Ok(LimitesRecursos::default()),
        }
    }

    /// Guarda los límites y, si hay autorización activa, actualiza su instantánea de límites.
    /// Devuelve `true` si había una autorización activa.
    pub fn actualizar_limites(&mut self, limites: &LimitesRecursos) -> Resultado<bool> {
        limites.validar().map_err(ErrorAlmacen::Dato)?;
        self.escribir_limites(limites)?;
        let Some(id) = self.id_autorizacion_activa()? else {
            return Ok(false);
        };
        self.escribir_limites_autorizacion(id, limites)?;
        Ok(true)
    }

    /// Límites guardados con una autorización concreta (instantánea histórica).
    pub fn limites_de_autorizacion(
        &self,
        autorizacion_id: i64,
    ) -> Resultado<Option<LimitesRecursos>> {
        let fila = self
            .conexion
            .query_row(
                "SELECT cpu_porcentaje, gpu_porcentaje, memoria_mb, almacenamiento_mb, max_modelos
                 FROM limites_autorizacion WHERE autorizacion_id = ?1",
                params![autorizacion_id],
                |fila| {
                    Ok((
                        fila.get::<_, i64>(0)?,
                        fila.get::<_, i64>(1)?,
                        fila.get::<_, i64>(2)?,
                        fila.get::<_, i64>(3)?,
                        fila.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;
        match fila {
            Some((cpu, gpu, memoria, almacenamiento, modelos)) => Ok(Some(limites_desde_fila(
                cpu,
                gpu,
                memoria,
                almacenamiento,
                modelos,
            )?)),
            None => Ok(None),
        }
    }

    /// Reemplaza el alcance (recursos permitidos) de la autorización activa.
    /// Devuelve `true` si había una autorización activa.
    pub fn actualizar_alcance_activo(
        &mut self,
        recursos: Vec<RecursoPermitido>,
    ) -> Resultado<bool> {
        let Some(id) = self.id_autorizacion_activa()? else {
            return Ok(false);
        };
        let transaccion = self.conexion.transaction()?;
        transaccion.execute(
            "DELETE FROM recursos_permitidos WHERE autorizacion_id = ?1",
            params![id],
        )?;
        for recurso in &recursos {
            transaccion.execute(
                "INSERT INTO recursos_permitidos (autorizacion_id, tipo, nombre)
                 VALUES (?1, ?2, ?3)",
                params![id, recurso.tipo.como_texto(), recurso.nombre],
            )?;
        }
        transaccion.commit()?;
        Ok(true)
    }

    /// Otorga una autorización con límites propios y los guarda como límites actuales.
    pub fn otorgar_con_limites(
        &mut self,
        recursos: Vec<RecursoPermitido>,
        limites: &LimitesRecursos,
    ) -> Resultado<Autorizacion> {
        self.guardar_limites(limites)?;
        self.otorgar(recursos)
    }

    /// Guarda el modo de participación del nodo (una sola fila, id = 1).
    pub fn guardar_modo_participacion(&mut self, modo: ModoParticipacion) -> Resultado<()> {
        self.conexion.execute(
            "INSERT INTO modo_participacion (id, modo) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET modo = excluded.modo",
            params![modo.como_texto()],
        )?;
        Ok(())
    }

    /// Modo de participación guardado. Si nunca se guardó, devuelve Consumidor.
    pub fn modo_participacion(&self) -> Resultado<ModoParticipacion> {
        let texto: Option<String> = self
            .conexion
            .query_row(
                "SELECT modo FROM modo_participacion WHERE id = 1",
                [],
                |fila| fila.get(0),
            )
            .optional()?;
        match texto {
            Some(texto) => ModoParticipacion::desde_texto(&texto).ok_or_else(|| {
                ErrorAlmacen::Dato(format!("modo de participación inválido: {texto}"))
            }),
            None => Ok(ModoParticipacion::Consumidor),
        }
    }

    fn id_autorizacion_activa(&self) -> Resultado<Option<i64>> {
        Ok(self
            .conexion
            .query_row(
                "SELECT id FROM autorizaciones WHERE retirada_en IS NULL
                 ORDER BY id DESC LIMIT 1",
                [],
                |fila| fila.get::<_, i64>(0),
            )
            .optional()?)
    }

    fn escribir_limites(&self, limites: &LimitesRecursos) -> Resultado<()> {
        self.conexion.execute(
            "INSERT INTO limites_recursos (id, cpu_porcentaje, gpu_porcentaje,
                memoria_mb, almacenamiento_mb, max_modelos)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                cpu_porcentaje = excluded.cpu_porcentaje,
                gpu_porcentaje = excluded.gpu_porcentaje,
                memoria_mb = excluded.memoria_mb,
                almacenamiento_mb = excluded.almacenamiento_mb,
                max_modelos = excluded.max_modelos",
            params![
                i64::from(limites.cpu_porcentaje),
                i64::from(limites.gpu_porcentaje),
                limite_a_i64(limites.memoria_mb)?,
                limite_a_i64(limites.almacenamiento_mb)?,
                i64::from(limites.max_modelos)
            ],
        )?;
        Ok(())
    }

    fn escribir_limites_autorizacion(
        &self,
        autorizacion_id: i64,
        limites: &LimitesRecursos,
    ) -> Resultado<()> {
        self.conexion.execute(
            "INSERT INTO limites_autorizacion (autorizacion_id, cpu_porcentaje, gpu_porcentaje,
                memoria_mb, almacenamiento_mb, max_modelos)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(autorizacion_id) DO UPDATE SET
                cpu_porcentaje = excluded.cpu_porcentaje,
                gpu_porcentaje = excluded.gpu_porcentaje,
                memoria_mb = excluded.memoria_mb,
                almacenamiento_mb = excluded.almacenamiento_mb,
                max_modelos = excluded.max_modelos",
            params![
                autorizacion_id,
                i64::from(limites.cpu_porcentaje),
                i64::from(limites.gpu_porcentaje),
                limite_a_i64(limites.memoria_mb)?,
                limite_a_i64(limites.almacenamiento_mb)?,
                i64::from(limites.max_modelos)
            ],
        )?;
        Ok(())
    }

    fn recursos_de(&self, autorizacion_id: i64) -> Resultado<Vec<RecursoPermitido>> {
        let mut sentencia = self.conexion.prepare(
            "SELECT tipo, nombre FROM recursos_permitidos
             WHERE autorizacion_id = ?1 ORDER BY id",
        )?;
        let filas = sentencia.query_map(params![autorizacion_id], |fila| {
            Ok((fila.get::<_, String>(0)?, fila.get::<_, String>(1)?))
        })?;
        let mut recursos = Vec::new();
        for fila in filas {
            let (tipo, nombre) = fila?;
            let tipo = TipoRecurso::desde_texto(&tipo).ok_or_else(|| {
                ErrorAlmacen::Dato(format!("tipo de recurso desconocido: {tipo}"))
            })?;
            recursos.push(RecursoPermitido { tipo, nombre });
        }
        Ok(recursos)
    }
}

fn limites_desde_fila(
    cpu: i64,
    gpu: i64,
    memoria: i64,
    almacenamiento: i64,
    modelos: i64,
) -> Resultado<LimitesRecursos> {
    let cpu = u8::try_from(cpu)
        .map_err(|_| ErrorAlmacen::Dato(format!("límite de CPU inválido: {cpu}")))?;
    let gpu = u8::try_from(gpu)
        .map_err(|_| ErrorAlmacen::Dato(format!("límite de GPU inválido: {gpu}")))?;
    let memoria_mb = u64::try_from(memoria)
        .map_err(|_| ErrorAlmacen::Dato(format!("límite de memoria inválido: {memoria}")))?;
    let almacenamiento_mb = u64::try_from(almacenamiento).map_err(|_| {
        ErrorAlmacen::Dato(format!(
            "límite de almacenamiento inválido: {almacenamiento}"
        ))
    })?;
    let max_modelos = u32::try_from(modelos)
        .map_err(|_| ErrorAlmacen::Dato(format!("límite de modelos inválido: {modelos}")))?;
    let limites = LimitesRecursos {
        cpu_porcentaje: cpu,
        gpu_porcentaje: gpu,
        memoria_mb,
        almacenamiento_mb,
        max_modelos,
    };
    limites.validar().map_err(ErrorAlmacen::Dato)?;
    Ok(limites)
}

fn limite_a_i64(valor: u64) -> Resultado<i64> {
    i64::try_from(valor)
        .map_err(|_| ErrorAlmacen::Dato(format!("límite demasiado grande: {valor}")))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    fn recurso(tipo: TipoRecurso, nombre: &str) -> RecursoPermitido {
        RecursoPermitido {
            tipo,
            nombre: nombre.to_string(),
        }
    }

    #[test]
    fn otorgar_guarda_fecha_y_alcance() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        let recursos = vec![
            recurso(TipoRecurso::Cpu, "CPU"),
            recurso(TipoRecurso::Gpu, "GPU"),
        ];

        let otorgada = almacen.otorgar_en(recursos.clone(), 1000).unwrap();

        assert_eq!(otorgada.id, 1);
        assert_eq!(otorgada.otorgada_en, 1000);
        assert_eq!(otorgada.retirada_en, None);
        assert!(otorgada.activa());
        assert_eq!(almacen.recursos_permitidos().unwrap(), recursos);
        assert_eq!(almacen.activa().unwrap(), Some(otorgada));
    }

    #[test]
    fn otorgar_usa_la_fecha_actual() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        let antes = ahora_unix();

        let otorgada = almacen
            .otorgar(vec![recurso(TipoRecurso::Cpu, "CPU")])
            .unwrap();

        assert!(otorgada.otorgada_en >= antes);
    }

    #[test]
    fn retirar_la_autorizacion_la_desactiva_y_guarda_la_fecha() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        almacen
            .otorgar_en(vec![recurso(TipoRecurso::Cpu, "CPU")], 1000)
            .unwrap();

        assert!(almacen.retirar_en(2000).unwrap());

        assert!(almacen.activa().unwrap().is_none());
        assert!(almacen.recursos_permitidos().unwrap().is_empty());
        let historial = almacen.historial().unwrap();
        assert_eq!(historial.len(), 1);
        assert_eq!(historial[0].retirada_en, Some(2000));
        assert!(!historial[0].activa());
        assert_eq!(
            historial[0].recursos,
            vec![recurso(TipoRecurso::Cpu, "CPU")]
        );
    }

    #[test]
    fn retirar_sin_autorizacion_activa_devuelve_false() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        assert!(!almacen.retirar_en(1000).unwrap());

        almacen.otorgar_en(Vec::new(), 1000).unwrap();
        assert!(almacen.retirar_en(2000).unwrap());
        assert!(!almacen.retirar_en(3000).unwrap());
    }

    #[test]
    fn otorgar_de_nuevo_deja_la_ultima_como_activa() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        almacen
            .otorgar_en(vec![recurso(TipoRecurso::Cpu, "CPU")], 1000)
            .unwrap();
        let segunda = almacen
            .otorgar_en(vec![recurso(TipoRecurso::Memoria, "RAM")], 1500)
            .unwrap();

        let activa = almacen.activa().unwrap().expect("debía haber una activa");
        assert_eq!(activa.id, segunda.id);
        assert_eq!(activa.recursos, vec![recurso(TipoRecurso::Memoria, "RAM")]);
        assert_eq!(almacen.historial().unwrap().len(), 2);
    }

    #[test]
    fn guarda_y_recupera_de_un_archivo_en_disco() {
        static CONTADOR: AtomicU32 = AtomicU32::new(0);
        let carpeta = std::env::temp_dir().join(format!(
            "nexus-resources-prueba-{}-{}",
            std::process::id(),
            CONTADOR.fetch_add(1, Ordering::SeqCst)
        ));
        let ruta = carpeta.join("datos").join("nexus.db");
        let recursos = vec![recurso(TipoRecurso::Modelo, "modelo-local")];
        {
            let mut almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            almacen.otorgar_en(recursos.clone(), 1000).unwrap();
        }
        {
            let almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            let activa = almacen.activa().unwrap().expect("debía persistir en disco");
            assert_eq!(activa.otorgada_en, 1000);
            assert_eq!(activa.recursos, recursos);
        }
        let _ = std::fs::remove_dir_all(&carpeta);
    }

    #[test]
    fn limites_por_defecto_si_nunca_se_guardaron() {
        let almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        assert_eq!(almacen.limites().unwrap(), LimitesRecursos::default());
    }

    #[test]
    fn guarda_y_recupera_limites_tras_reabrir() {
        let ruta = ruta_temporal("limites");
        let limites = LimitesRecursos::nuevo(50, 25, 2048, 4096, 2).unwrap();
        {
            let mut almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            almacen.guardar_limites(&limites).unwrap();
        }
        {
            let almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            assert_eq!(almacen.limites().unwrap(), limites);
        }
        limpiar_temporal(&ruta);
    }

    #[test]
    fn otorgar_con_limites_guarda_instantanea_y_alcance() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        let limites = LimitesRecursos::nuevo(40, 10, 2048, 1024, 1).unwrap();
        let alcance = vec![
            recurso(TipoRecurso::Cpu, "CPU"),
            recurso(TipoRecurso::Memoria, "RAM"),
        ];

        let otorgada = almacen
            .otorgar_con_limites(alcance.clone(), &limites)
            .unwrap();

        assert_eq!(almacen.limites().unwrap(), limites);
        assert_eq!(almacen.recursos_permitidos().unwrap(), alcance);
        assert_eq!(
            almacen.limites_de_autorizacion(otorgada.id).unwrap(),
            Some(limites)
        );
    }

    #[test]
    fn actualizar_limites_y_alcance_solo_tocan_la_autorizacion_activa() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        let primera = almacen
            .otorgar_en(vec![recurso(TipoRecurso::Cpu, "CPU")], 1000)
            .unwrap();
        assert!(almacen.retirar_en(1100).unwrap());
        let segunda = almacen
            .otorgar_con_limites(
                vec![recurso(TipoRecurso::Cpu, "CPU")],
                &LimitesRecursos::nuevo(25, 0, 1024, 0, 0).unwrap(),
            )
            .unwrap();

        let nuevos = LimitesRecursos::nuevo(50, 5, 512, 2048, 3).unwrap();
        assert!(almacen.actualizar_limites(&nuevos).unwrap());
        let nuevo_alcance = vec![recurso(TipoRecurso::Memoria, "RAM")];
        assert!(almacen
            .actualizar_alcance_activo(nuevo_alcance.clone())
            .unwrap());

        assert_eq!(almacen.limites().unwrap(), nuevos);
        assert_eq!(
            almacen.limites_de_autorizacion(segunda.id).unwrap(),
            Some(nuevos)
        );
        assert_eq!(almacen.recursos_permitidos().unwrap(), nuevo_alcance);
        // El historial conserva intacta la autorización retirada.
        let historial = almacen.historial().unwrap();
        assert_eq!(historial.len(), 2);
        let vieja = historial.iter().find(|a| a.id == primera.id).unwrap();
        assert_eq!(vieja.recursos, vec![recurso(TipoRecurso::Cpu, "CPU")]);
        assert_eq!(
            almacen.limites_de_autorizacion(primera.id).unwrap(),
            Some(LimitesRecursos::default())
        );

        assert!(almacen.retirar().unwrap());
        assert!(!almacen.actualizar_limites(&nuevos).unwrap());
        assert!(!almacen.actualizar_alcance_activo(Vec::new()).unwrap());
    }

    #[test]
    fn rechaza_limites_invalidos_y_no_pisa_los_guardados() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        let validos = LimitesRecursos::nuevo(30, 0, 1024, 0, 0).unwrap();
        almacen.guardar_limites(&validos).unwrap();
        let invalidos = LimitesRecursos {
            cpu_porcentaje: 200,
            ..validos
        };

        assert!(matches!(
            almacen.guardar_limites(&invalidos),
            Err(ErrorAlmacen::Dato(_))
        ));
        assert_eq!(almacen.limites().unwrap(), validos);
    }

    #[test]
    fn limites_corruptos_en_disco_dan_error_sin_panico() {
        let ruta = ruta_temporal("corruptos");
        {
            let _ = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
        }
        {
            let conexion = Connection::open(&ruta).unwrap();
            conexion
                .execute(
                    "INSERT INTO limites_recursos (id, cpu_porcentaje, gpu_porcentaje,
                        memoria_mb, almacenamiento_mb, max_modelos)
                     VALUES (1, 500, 0, 0, 0, 0)",
                    [],
                )
                .unwrap();
        }
        let almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
        assert!(matches!(almacen.limites(), Err(ErrorAlmacen::Dato(_))));
        limpiar_temporal(&ruta);
    }

    fn ruta_temporal(nombre: &str) -> std::path::PathBuf {
        static CONTADOR: AtomicU32 = AtomicU32::new(0);
        std::env::temp_dir()
            .join(format!(
                "nexus-resources-{nombre}-{}-{}",
                std::process::id(),
                CONTADOR.fetch_add(1, Ordering::SeqCst)
            ))
            .join("datos")
            .join("nexus.db")
    }

    fn limpiar_temporal(ruta: &std::path::Path) {
        if let Some(carpeta) = ruta.parent().and_then(|p| p.parent()) {
            let _ = std::fs::remove_dir_all(carpeta);
        }
    }

    #[test]
    fn modo_participacion_por_defecto_es_consumidor() {
        let almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        assert_eq!(
            almacen.modo_participacion().unwrap(),
            ModoParticipacion::Consumidor
        );
    }

    #[test]
    fn guarda_y_recupera_modo_participacion() {
        let mut almacen = AlmacenAutorizaciones::en_memoria().unwrap();
        almacen
            .guardar_modo_participacion(ModoParticipacion::Hibrido)
            .unwrap();
        assert_eq!(
            almacen.modo_participacion().unwrap(),
            ModoParticipacion::Hibrido
        );
        // Sobrescribe.
        almacen
            .guardar_modo_participacion(ModoParticipacion::Colaborador)
            .unwrap();
        assert_eq!(
            almacen.modo_participacion().unwrap(),
            ModoParticipacion::Colaborador
        );
        assert!(ModoParticipacion::Colaborador.puede_ejecutar_tareas());
        assert!(!ModoParticipacion::Colaborador.puede_enviar_tareas());
    }

    #[test]
    fn modo_participacion_persiste_en_disco() {
        let ruta = ruta_temporal("modo");
        {
            let mut almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            almacen
                .guardar_modo_participacion(ModoParticipacion::Hibrido)
                .unwrap();
        }
        {
            let almacen = AlmacenAutorizaciones::abrir_en(&ruta).unwrap();
            assert_eq!(
                almacen.modo_participacion().unwrap(),
                ModoParticipacion::Hibrido
            );
        }
        limpiar_temporal(&ruta);
    }
}
