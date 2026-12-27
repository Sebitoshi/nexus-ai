//! Almacén SQLite de la autorización del propietario y de los recursos permitidos.
//!
//! La base vive en `directorio_datos()` de `nexus-platform` (vía [`crate::ruta_base_datos`]).
//! Cada autorización guarda su fecha, su alcance (los recursos permitidos) y,
//! si se retira, la fecha de retirada. El historial no se borra.

use std::fmt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};

use crate::ruta_base_datos;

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
}
