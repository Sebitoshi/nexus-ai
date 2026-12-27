//! Administrador de recursos: calcula la disponibilidad real respetando los límites
//! del propietario y la política conservadora, y detecta cambios importantes.
//!
//! Todavía no se ejecutan modelos ni se distribuyen tareas de IA: el campo
//! `comprometidos` queda siempre vacío y se reserva para cuando exista inferencia.

use nexus_platform::hardware::{GpuInfo, Hardware, MemoriaInfo, UnidadInfo};

use crate::limites::{
    LimitesRecursos, RESERVA_MINIMA_MEMORIA_BYTES, TOPE_CONSERVADOR_CPU, TOPE_CONSERVADOR_GPU,
};
use crate::TipoRecurso;

/// Un MiB en bytes.
pub const MIB: u64 = 1024 * 1024;

/// Recurso que el nodo puede ofrecer, con su cantidad y unidad.
#[derive(Debug, Clone, PartialEq)]
pub struct RecursoOferta {
    pub tipo: TipoRecurso,
    pub nombre: String,
    pub cantidad: f64,
    pub unidad: String,
}

/// Estado de la supervisión periódica de recursos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoSupervision {
    /// La supervisión está funcionando y hay datos del equipo.
    Activo,
    /// La supervisión no ha empezado o está detenida.
    Detenido,
    /// La detección devolvió errores o ningún dato.
    ConErrores,
}

impl EstadoSupervision {
    /// Texto para mostrar al usuario.
    pub fn como_texto(self) -> &'static str {
        match self {
            EstadoSupervision::Activo => "Activa",
            EstadoSupervision::Detenido => "Detenida",
            EstadoSupervision::ConErrores => "Con errores",
        }
    }
}

/// Foto de los recursos del equipo en un momento dado.
#[derive(Debug, Clone, PartialEq)]
pub struct InstantaneaRecursos {
    /// Hardware detectado (valores reales; sin inventar datos).
    pub hardware: Hardware,
    /// Límites configurados por el propietario.
    pub limites: LimitesRecursos,
    /// Si el propietario dio autorización explícita.
    pub autorizado: bool,
    /// Recursos que se podrían compartir ahora mismo (límites + disponibilidad real).
    pub disponibles: Vec<RecursoOferta>,
    /// Recursos autorizados para compartir (vacío sin autorización).
    pub autorizados: Vec<RecursoOferta>,
    /// Recursos comprometidos con NEXUS AI (vacío: todavía no se ejecutan tareas).
    pub comprometidos: Vec<RecursoOferta>,
    /// Estado de la supervisión.
    pub estado_supervision: EstadoSupervision,
    /// Cambios importantes detectados respecto a la actualización anterior.
    pub cambios: Vec<String>,
    /// Momento de la actualización (segundos UTC).
    pub actualizada_en: i64,
}

/// Núcleos lógicos de CPU que se pueden compartir según el límite y la política.
pub fn nucleos_cpu_compartibles(nucleos_logicos: u32, porcentaje: u8) -> u32 {
    let pct = u32::from(porcentaje.min(TOPE_CONSERVADOR_CPU));
    if nucleos_logicos == 0 || pct == 0 {
        return 0;
    }
    let calculado = (u64::from(nucleos_logicos) * u64::from(pct)) / 100;
    u32::try_from(calculado)
        .unwrap_or(nucleos_logicos)
        .clamp(1, nucleos_logicos)
}

/// Memoria RAM compartible en MiB: respeta el límite del usuario, deja una reserva
/// para el sistema y nunca ofrece más de la mitad de la RAM disponible.
pub fn memoria_compartible_mb(total_bytes: u64, disponible_bytes: u64, limite_mb: u64) -> u64 {
    if total_bytes == 0 || disponible_bytes == 0 || limite_mb == 0 {
        return 0;
    }
    let reserva = RESERVA_MINIMA_MEMORIA_BYTES.max(total_bytes / 4);
    let tope_total_mb = total_bytes.saturating_sub(reserva) / MIB;
    let tope_disponible_mb = disponible_bytes / 2 / MIB;
    limite_mb.min(tope_total_mb).min(tope_disponible_mb)
}

/// Almacenamiento compartible en MiB según las unidades y el límite del usuario.
pub fn almacenamiento_compartible_mb(unidades: &[UnidadInfo], limite_mb: u64) -> u64 {
    if limite_mb == 0 {
        return 0;
    }
    let mut suma_bytes = 0u64;
    for unidad in unidades {
        let reserva = RESERVA_MINIMA_MEMORIA_BYTES.max(unidad.total_bytes / 10);
        let tope = unidad.total_bytes.saturating_sub(reserva);
        let libre = unidad.disponible_bytes / 2;
        suma_bytes = suma_bytes.saturating_add(libre.min(tope));
    }
    (suma_bytes / MIB).min(limite_mb)
}

fn recurso(tipo: TipoRecurso, nombre: &str, cantidad: f64, unidad: &str) -> RecursoOferta {
    RecursoOferta {
        tipo,
        nombre: String::from(nombre),
        cantidad,
        unidad: String::from(unidad),
    }
}

fn nombre_gpu(gpu: &GpuInfo) -> String {
    gpu.modelo.trim().chars().take(128).collect()
}

fn nombre_modelo(nombre: &str) -> String {
    nombre.trim().chars().take(128).collect()
}

/// Calcula los recursos disponibles para compartir con los límites y la política.
/// No devuelve nada de un recurso cuyo dato no se detectó.
pub fn calcular_disponibles(hardware: &Hardware, limites: &LimitesRecursos) -> Vec<RecursoOferta> {
    let mut recursos = Vec::new();

    if let Some(cpu) = hardware.cpu.valor() {
        let nucleos = nucleos_cpu_compartibles(cpu.nucleos_logicos, limites.cpu_porcentaje);
        if nucleos > 0 {
            recursos.push(recurso(
                TipoRecurso::Cpu,
                "CPU",
                f64::from(nucleos),
                "nucleos",
            ));
        }
    }

    if let Some(memoria) = hardware.memoria.valor() {
        let mb = memoria_compartible_mb(
            memoria.total_bytes,
            memoria.disponible_bytes,
            limites.memoria_mb,
        );
        if mb > 0 {
            recursos.push(recurso(TipoRecurso::Memoria, "RAM", mb as f64, "MiB"));
        }
    }

    if let Some(gpus) = hardware.gpu.valor() {
        let pct = limites.gpu_porcentaje.min(TOPE_CONSERVADOR_GPU);
        if pct > 0 {
            for gpu in gpus {
                let nombre = nombre_gpu(gpu);
                if !nombre.is_empty() {
                    recursos.push(recurso(TipoRecurso::Gpu, &nombre, f64::from(pct), "%"));
                }
            }
        }
    }

    if let Some(unidades) = hardware.almacenamiento.valor() {
        let mb = almacenamiento_compartible_mb(unidades, limites.almacenamiento_mb);
        if mb > 0 {
            recursos.push(recurso(
                TipoRecurso::Disco,
                "Almacenamiento",
                mb as f64,
                "MiB",
            ));
        }
    }

    if let Some(modelos) = hardware.modelos.valor() {
        for modelo in modelos.iter().take(limites.max_modelos as usize) {
            let nombre = nombre_modelo(&modelo.nombre);
            if !nombre.is_empty() {
                recursos.push(recurso(TipoRecurso::Modelo, &nombre, 1.0, "modelo"));
            }
        }
    }

    recursos
}

/// Recursos autorizados: los disponibles solo si hay autorización explícita.
pub fn calcular_autorizados(disponibles: &[RecursoOferta], autorizado: bool) -> Vec<RecursoOferta> {
    if autorizado {
        disponibles.to_vec()
    } else {
        Vec::new()
    }
}

/// Recursos para el alcance en SQLite: tipo y nombre de cada recurso.
pub fn alcance_permitido(recursos: &[RecursoOferta]) -> Vec<crate::RecursoPermitido> {
    recursos
        .iter()
        .map(|recurso| crate::RecursoPermitido {
            tipo: recurso.tipo,
            nombre: recurso.nombre.clone(),
        })
        .collect()
}

fn cambio_memoria(anterior: &MemoriaInfo, nueva: &MemoriaInfo) -> bool {
    if anterior.total_bytes == 0 {
        return false;
    }
    let diferencia = anterior.disponible_bytes.abs_diff(nueva.disponible_bytes);
    // Cambio importante: 20 % del total o más.
    u128::from(diferencia) * 100 >= u128::from(anterior.total_bytes) * 20
}

/// Compara dos instantáneas y devuelve los cambios importantes, en texto.
pub fn detectar_cambios(
    anterior: &InstantaneaRecursos,
    nueva: &InstantaneaRecursos,
) -> Vec<String> {
    let mut cambios = Vec::new();
    if anterior.autorizado != nueva.autorizado {
        cambios.push(String::from(if nueva.autorizado {
            "Se otorgó la autorización del propietario"
        } else {
            "Se retiró la autorización del propietario"
        }));
    }
    if anterior.limites != nueva.limites {
        cambios.push(String::from("Cambiaron los límites de recursos"));
    }
    match (
        anterior.hardware.memoria.valor(),
        nueva.hardware.memoria.valor(),
    ) {
        (Some(a), Some(b)) if cambio_memoria(a, b) => {
            cambios.push(String::from("La RAM disponible cambió más del 20 %"));
        }
        (Some(_), None) => cambios.push(String::from("La memoria dejó de estar disponible")),
        (None, Some(_)) => cambios.push(String::from("La memoria está disponible otra vez")),
        _ => {}
    }
    let gpu_antes = anterior.hardware.gpu.esta_disponible();
    let gpu_ahora = nueva.hardware.gpu.esta_disponible();
    if gpu_antes && !gpu_ahora {
        cambios.push(String::from("La GPU dejó de estar disponible"));
    } else if !gpu_antes && gpu_ahora {
        cambios.push(String::from("La GPU está disponible"));
    }
    if anterior.disponibles != nueva.disponibles {
        cambios.push(String::from(
            "Cambiaron los recursos disponibles para compartir",
        ));
    }
    cambios
}

/// Supervisa los recursos del equipo, aplica límites y autorización, y guarda la última foto.
#[derive(Debug)]
pub struct AdministradorRecursos {
    limites: LimitesRecursos,
    autorizado: bool,
    ultima: Option<InstantaneaRecursos>,
    estado: EstadoSupervision,
    cambio_autorizacion_pendiente: Option<String>,
}

impl AdministradorRecursos {
    /// Crea el administrador con los límites y la autorización recuperados.
    pub fn nuevo(limites: LimitesRecursos, autorizado: bool) -> Self {
        Self {
            limites: limites.acotar(),
            autorizado,
            ultima: None,
            estado: EstadoSupervision::Detenido,
            cambio_autorizacion_pendiente: None,
        }
    }

    /// Límites configurados.
    pub fn limites(&self) -> LimitesRecursos {
        self.limites
    }

    /// Si hay autorización explícita.
    pub fn autorizado(&self) -> bool {
        self.autorizado
    }

    /// Última foto de recursos, si ya se hizo una supervisión.
    pub fn ultima(&self) -> Option<&InstantaneaRecursos> {
        self.ultima.as_ref()
    }

    /// Estado de la supervisión.
    pub fn estado_supervision(&self) -> EstadoSupervision {
        self.estado
    }

    /// Cambia los límites. Se aplican en la próxima actualización.
    pub fn fijar_limites(&mut self, limites: LimitesRecursos) {
        self.limites = limites.acotar();
        if let Some(ahora) = self.ultima.as_ref().map(|ultima| ultima.actualizada_en) {
            let _ = self.recalcular(ahora);
        }
    }

    /// Actualiza la autorización. Al retirarla se borran los recursos autorizados y
    /// los comprometidos de inmediato.
    pub fn fijar_autorizacion(&mut self, autorizado: bool) {
        self.autorizado = autorizado;
        if let Some(ultima) = self.ultima.as_mut() {
            ultima.autorizado = autorizado;
            ultima.autorizados = calcular_autorizados(&ultima.disponibles, autorizado);
            if !autorizado {
                ultima.comprometidos.clear();
            }
            let texto = if autorizado {
                "Se otorgó la autorización del propietario"
            } else {
                "Se retiró la autorización del propietario"
            };
            if !ultima.cambios.iter().any(|cambio| cambio == texto) {
                ultima.cambios = vec![String::from(texto)];
            }
            self.cambio_autorizacion_pendiente = Some(String::from(texto));
        } else {
            self.cambio_autorizacion_pendiente = Some(String::from(if autorizado {
                "Se otorgó la autorización del propietario"
            } else {
                "Se retiró la autorización del propietario"
            }));
        }
    }

    /// Procesa una detección nueva: calcula disponibilidad, aplica límites y autorización,
    /// detecta cambios importantes y guarda la foto. No bloquea: la llama el hilo supervisor.
    pub fn actualizar(&mut self, hardware: Hardware, ahora: i64) -> InstantaneaRecursos {
        let disponibles = calcular_disponibles(&hardware, &self.limites);
        let autorizados = calcular_autorizados(&disponibles, self.autorizado);
        let estado = if hardware.cpu.esta_disponible()
            || hardware.memoria.esta_disponible()
            || hardware.almacenamiento.esta_disponible()
        {
            EstadoSupervision::Activo
        } else {
            EstadoSupervision::ConErrores
        };
        let mut nueva = InstantaneaRecursos {
            hardware,
            limites: self.limites,
            autorizado: self.autorizado,
            disponibles,
            autorizados,
            comprometidos: Vec::new(),
            estado_supervision: estado,
            cambios: Vec::new(),
            actualizada_en: ahora,
        };
        if let Some(anterior) = &self.ultima {
            nueva.cambios = detectar_cambios(anterior, &nueva);
        }
        if let Some(cambio) = self.cambio_autorizacion_pendiente.take() {
            if !nueva.cambios.contains(&cambio) {
                nueva.cambios.push(cambio);
            }
        }
        self.estado = estado;
        self.ultima = Some(nueva.clone());
        nueva
    }

    /// Vuelve a calcular con el mismo hardware guardado (por ejemplo al cambiar límites).
    pub fn recalcular(&mut self, ahora: i64) -> Option<InstantaneaRecursos> {
        let hardware = self.ultima.as_ref()?.hardware.clone();
        Some(self.actualizar(hardware, ahora))
    }
}

#[cfg(test)]
mod tests {
    use nexus_platform::hardware::{CpuInfo, Detectado, ModeloLocal};

    use super::*;

    fn hardware_de_prueba() -> Hardware {
        Hardware {
            cpu: Detectado::Disponible(CpuInfo {
                nombre: "CPU de prueba".into(),
                nucleos_fisicos: Some(4),
                nucleos_logicos: 8,
            }),
            memoria: Detectado::Disponible(MemoriaInfo {
                total_bytes: 16 * 1024 * MIB,
                disponible_bytes: 8 * 1024 * MIB,
                usada_bytes: 8 * 1024 * MIB,
            }),
            almacenamiento: Detectado::Disponible(vec![UnidadInfo {
                nombre: "C:".into(),
                punto_montaje: "C:\\".into(),
                sistema_archivos: Some("NTFS".into()),
                total_bytes: 500 * 1024 * MIB,
                disponible_bytes: 200 * 1024 * MIB,
                removible: false,
            }]),
            gpu: Detectado::Disponible(vec![GpuInfo {
                fabricante: Some("Fabricante de prueba".into()),
                modelo: "GPU de prueba".into(),
                memoria_bytes: Some(4 * 1024 * MIB),
            }]),
            modelos: Detectado::Disponible(vec![
                ModeloLocal {
                    nombre: "modelo-a.gguf".into(),
                    formato: "gguf".into(),
                    tamano_bytes: 100,
                },
                ModeloLocal {
                    nombre: "modelo-b.gguf".into(),
                    formato: "gguf".into(),
                    tamano_bytes: 200,
                },
            ]),
        }
    }

    #[test]
    fn cpu_respeta_limite_y_tope_conservador() {
        assert_eq!(nucleos_cpu_compartibles(8, 25), 2);
        assert_eq!(nucleos_cpu_compartibles(8, 100), 4); // tope 50 %
        assert_eq!(nucleos_cpu_compartibles(8, 1), 1); // al menos 1 si el límite no es 0
        assert_eq!(nucleos_cpu_compartibles(8, 0), 0);
        assert_eq!(nucleos_cpu_compartibles(0, 50), 0);
    }

    #[test]
    fn memoria_respeta_limite_reserva_y_disponible() {
        let total = 16 * 1024 * MIB;
        let disponible = 8 * 1024 * MIB;
        assert_eq!(memoria_compartible_mb(total, disponible, 1024), 1024);
        // límite enorme: manda la reserva (25 % = 4 GiB) y la mitad de lo disponible (4 GiB)
        assert_eq!(memoria_compartible_mb(total, disponible, 100_000), 4096);
        // poca memoria disponible: mitad de lo disponible
        assert_eq!(memoria_compartible_mb(total, 2 * 1024 * MIB, 100_000), 1024);
        assert_eq!(memoria_compartible_mb(total, disponible, 0), 0);
        assert_eq!(memoria_compartible_mb(total, 0, 1024), 0);
    }

    #[test]
    fn almacenamiento_respeta_limite_y_reserva() {
        let unidades = hardware_de_prueba().almacenamiento.valor().unwrap().clone();
        // libre 200 GiB -> mitad 100 GiB; reserva 50 GiB deja 450 GiB; manda 100 GiB
        assert_eq!(almacenamiento_compartible_mb(&unidades, 500), 500);
        assert_eq!(
            almacenamiento_compartible_mb(&unidades, 1_000_000),
            100 * 1024
        );
        assert_eq!(almacenamiento_compartible_mb(&unidades, 0), 0);
    }

    #[test]
    fn los_limites_por_defecto_solo_ofrecen_cpu_y_memoria() {
        let hardware = hardware_de_prueba();
        let disponibles = calcular_disponibles(&hardware, &LimitesRecursos::default());
        let tipos: Vec<TipoRecurso> = disponibles.iter().map(|r| r.tipo).collect();
        assert_eq!(tipos, vec![TipoRecurso::Cpu, TipoRecurso::Memoria]);
        assert_eq!(disponibles[0].cantidad, 2.0);
        assert_eq!(disponibles[1].cantidad, 1024.0);
    }

    #[test]
    fn aplica_limites_independientes_de_gpu_disco_y_modelos() {
        let hardware = hardware_de_prueba();
        let limites = LimitesRecursos::nuevo(50, 30, 0, 500, 1).unwrap();

        let disponibles = calcular_disponibles(&hardware, &limites);

        let gpu = disponibles
            .iter()
            .find(|r| r.tipo == TipoRecurso::Gpu)
            .unwrap();
        assert_eq!(gpu.nombre, "GPU de prueba");
        assert_eq!(gpu.cantidad, 30.0);
        assert_eq!(gpu.unidad, "%");
        let disco = disponibles
            .iter()
            .find(|r| r.tipo == TipoRecurso::Disco)
            .unwrap();
        assert_eq!(disco.cantidad, 500.0);
        let modelos: Vec<&RecursoOferta> = disponibles
            .iter()
            .filter(|r| r.tipo == TipoRecurso::Modelo)
            .collect();
        assert_eq!(modelos.len(), 1);
        assert_eq!(modelos[0].nombre, "modelo-a.gguf");
        assert!(disponibles.iter().all(|r| r.tipo != TipoRecurso::Memoria));
    }

    #[test]
    fn sin_gpu_disponible_no_se_ofrece_gpu() {
        let mut hardware = hardware_de_prueba();
        hardware.gpu = Detectado::NoDisponible;
        let limites = LimitesRecursos::nuevo(25, 50, 1024, 0, 0).unwrap();

        let disponibles = calcular_disponibles(&hardware, &limites);

        assert!(disponibles.iter().all(|r| r.tipo != TipoRecurso::Gpu));
    }

    #[test]
    fn sin_autorizacion_no_hay_recursos_autorizados() {
        let hardware = hardware_de_prueba();
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), false);

        let instantanea = admin.actualizar(hardware, 1000);

        assert!(!instantanea.disponibles.is_empty());
        assert!(instantanea.autorizados.is_empty());
        assert!(instantanea.comprometidos.is_empty());
        assert_eq!(instantanea.estado_supervision, EstadoSupervision::Activo);
        assert_eq!(instantanea.actualizada_en, 1000);
    }

    #[test]
    fn con_autorizacion_se_autorizan_los_recursos_disponibles() {
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), true);

        let instantanea = admin.actualizar(hardware_de_prueba(), 1000);

        assert_eq!(instantanea.autorizados, instantanea.disponibles);
        assert!(!instantanea.autorizados.is_empty());
    }

    #[test]
    fn retirar_la_autorizacion_quita_los_recursos_autorizados_al_momento() {
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), true);
        admin.actualizar(hardware_de_prueba(), 1000);

        admin.fijar_autorizacion(false);

        let ultima = admin.ultima().expect("debía haber una foto");
        assert!(!ultima.autorizado);
        assert!(ultima.autorizados.is_empty());
        assert!(ultima.comprometidos.is_empty());
        assert!(ultima
            .cambios
            .iter()
            .any(|cambio| cambio.contains("retiró la autorización")));
    }

    #[test]
    fn cambiar_limites_recalcula_sin_nueva_deteccion() {
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), true);
        admin.actualizar(hardware_de_prueba(), 1000);

        admin.fijar_limites(LimitesRecursos::nuevo(50, 0, 0, 0, 0).unwrap());

        let ultima = admin.ultima().unwrap();
        assert_eq!(ultima.limites.cpu_porcentaje, 50);
        assert_eq!(ultima.disponibles.len(), 1);
        assert_eq!(ultima.disponibles[0].cantidad, 4.0);
        assert_eq!(ultima.autorizados, ultima.disponibles);
    }

    #[test]
    fn detecta_cambios_importantes_de_memoria_y_autorizacion() {
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), false);
        admin.actualizar(hardware_de_prueba(), 1000);

        let mut hardware = hardware_de_prueba();
        hardware.memoria = Detectado::Disponible(MemoriaInfo {
            total_bytes: 16 * 1024 * MIB,
            disponible_bytes: 3 * 1024 * MIB,
            usada_bytes: 13 * 1024 * MIB,
        });
        admin.fijar_autorizacion(true);
        let nueva = admin.actualizar(hardware, 1005);

        assert!(nueva
            .cambios
            .iter()
            .any(|cambio| cambio.contains("RAM disponible")));
        assert!(nueva
            .cambios
            .iter()
            .any(|cambio| cambio.contains("otorgó la autorización")));
        assert_eq!(nueva.actualizada_en, 1005);
        // Con 3 GiB disponibles: mitad = 1.5 GiB, pero el límite por defecto es 1024 MiB
        assert_eq!(nueva.autorizados[1].cantidad, 1024.0);
    }

    #[test]
    fn maneja_deteccion_vacia_sin_cerrar_ni_inventar() {
        let mut admin = AdministradorRecursos::nuevo(LimitesRecursos::default(), true);

        let instantanea = admin.actualizar(Hardware::vacio(), 1000);

        assert_eq!(
            instantanea.estado_supervision,
            EstadoSupervision::ConErrores
        );
        assert!(instantanea.disponibles.is_empty());
        assert!(instantanea.autorizados.is_empty());
        assert_eq!(
            instantanea.hardware.cpu.estado().como_texto(),
            "No disponible"
        );
    }
}
