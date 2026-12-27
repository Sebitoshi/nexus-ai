//! Implementación de la plataforma para Windows 10/11 de 64 bits.
//!
//! Detección de hardware:
//! - CPU y memoria RAM: `sysinfo` (datos reales del sistema; la memoria es física, no virtual).
//! - Almacenamiento: `sysinfo` (unidades montadas con su espacio real).
//! - GPU: `Win32_VideoController` mediante PowerShell/CIM. Es la fuente más fiable sin
//!   dependencias nativas extra; `AdapterRAM` es de 32 bits, así que la memoria puede
//!   faltar o estar limitada a 4 GiB (se informa `None` si no viene).
//! - Modelos locales: búsqueda en carpetas y formatos configurables (ver [`ConfiguracionHardware`]).

use std::path::PathBuf;
use std::sync::OnceLock;

use sysinfo::{Disks, System};

use crate::hardware::{
    detectar_modelos, ConfiguracionHardware, CpuInfo, Detectado, GpuInfo, Hardware, MemoriaInfo,
    UnidadInfo,
};
use crate::{Plataforma, Sistema, NOMBRE_APLICACION};

/// Plataforma en Windows. Es la única implementación verificada.
#[derive(Debug, Default)]
pub struct Windows;

static CPU_CACHE: OnceLock<Detectado<CpuInfo>> = OnceLock::new();
static GPU_CACHE: OnceLock<Detectado<Vec<GpuInfo>>> = OnceLock::new();

impl Plataforma for Windows {
    fn sistema(&self) -> Sistema {
        Sistema::Windows
    }

    fn nombre_equipo(&self) -> String {
        std::env::var("COMPUTERNAME")
            .ok()
            .filter(|valor| !valor.trim().is_empty())
            .unwrap_or_else(|| String::from("equipo-desconocido"))
    }

    fn directorio_datos(&self) -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join(NOMBRE_APLICACION)
    }

    fn detectar_hardware(&self, config: &ConfiguracionHardware) -> Hardware {
        Hardware {
            cpu: detectar_cpu(),
            memoria: detectar_memoria(),
            almacenamiento: detectar_almacenamiento(),
            gpu: detectar_gpu(),
            modelos: detectar_modelos(config),
        }
    }
}

/// CPU: nombre, núcleos físicos y lógicos. Los datos de CPU no cambian mientras
/// corre la aplicación, así que se detectan una vez.
fn detectar_cpu() -> Detectado<CpuInfo> {
    CPU_CACHE
        .get_or_init(|| {
            let Ok(mut sistema) = System::new() else {
                return Detectado::NoDisponible;
            };
            sistema.refresh_cpu_all();
            let cpus = sistema.cpus();
            if cpus.is_empty() {
                return Detectado::Desconocido;
            }
            let nombre = cpus
                .iter()
                .map(|cpu| cpu.brand().trim())
                .find(|marca| !marca.is_empty())
                .unwrap_or("CPU")
                .to_string();
            let nucleos_logicos = u32::try_from(cpus.len()).unwrap_or(u32::MAX);
            let nucleos_fisicos = System::physical_core_count()
                .ok()
                .and_then(|n| u32::try_from(n).ok());
            Detectado::Disponible(CpuInfo {
                nombre,
                nucleos_fisicos,
                nucleos_logicos,
            })
        })
        .clone()
}

/// Memoria RAM física: total, disponible y usada (se refresca en cada llamada).
fn detectar_memoria() -> Detectado<MemoriaInfo> {
    let Ok(mut sistema) = System::new() else {
        return Detectado::NoDisponible;
    };
    sistema.refresh_memory();
    let total_bytes = sistema.total_memory();
    if total_bytes == 0 {
        return Detectado::Desconocido;
    }
    let disponible_bytes = sistema.available_memory().min(total_bytes);
    Detectado::Disponible(MemoriaInfo {
        total_bytes,
        disponible_bytes,
        usada_bytes: total_bytes.saturating_sub(disponible_bytes),
    })
}

/// Unidades de almacenamiento montadas (se refresca en cada llamada).
fn detectar_almacenamiento() -> Detectado<Vec<UnidadInfo>> {
    let Ok(disks) = Disks::new_with_refreshed_list() else {
        return Detectado::NoDisponible;
    };
    let unidades: Vec<UnidadInfo> = disks
        .iter()
        .filter(|disco| disco.total_space() > 0)
        .map(|disco| UnidadInfo {
            nombre: disco.name().to_string_lossy().into_owned(),
            punto_montaje: disco.mount_point().to_string_lossy().into_owned(),
            sistema_archivos: {
                let fs = disco.file_system().to_string_lossy().into_owned();
                if fs.is_empty() {
                    None
                } else {
                    Some(fs)
                }
            },
            total_bytes: disco.total_space(),
            disponible_bytes: disco.available_space().min(disco.total_space()),
            removible: disco.is_removable(),
        })
        .collect();
    if unidades.is_empty() {
        Detectado::Desconocido
    } else {
        Detectado::Disponible(unidades)
    }
}

/// GPU: fabricante, modelo y memoria por `Win32_VideoController`.
///
/// Si PowerShell falla o no devuelve adaptadores, el resultado es `NoDisponible`.
/// La detección se hace una vez y se guarda en caché.
fn detectar_gpu() -> Detectado<Vec<GpuInfo>> {
    GPU_CACHE.get_or_init(detectar_gpu_una_vez).clone()
}

fn detectar_gpu_una_vez() -> Detectado<Vec<GpuInfo>> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const CONSULTA: &str = "Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name + [char]9 + $_.AdapterCompatibility + [char]9 + $_.AdapterRAM }";

    use std::os::windows::process::CommandExt;
    let salida = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", CONSULTA])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let Ok(salida) = salida else {
        return Detectado::NoDisponible;
    };
    if !salida.status.success() {
        return Detectado::NoDisponible;
    }
    let texto = String::from_utf8_lossy(&salida.stdout);
    let mut gpus = Vec::new();
    for linea in texto.lines() {
        let mut partes = linea.splitn(3, '\t');
        let modelo = partes.next().unwrap_or("").trim();
        if modelo.is_empty() {
            continue;
        }
        let fabricante = partes
            .next()
            .map(str::trim)
            .filter(|valor| !valor.is_empty())
            .map(String::from);
        let memoria_bytes = partes
            .next()
            .and_then(|valor| valor.trim().parse::<u64>().ok())
            .filter(|bytes| *bytes > 0);
        gpus.push(GpuInfo {
            fabricante,
            modelo: modelo.to_string(),
            memoria_bytes,
        });
    }
    if gpus.is_empty() {
        Detectado::NoDisponible
    } else {
        Detectado::Disponible(gpus)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_cpu_real() {
        let hardware = detectar_cpu();
        let cpu = hardware.valor().expect("Windows debe informar la CPU");
        assert!(
            cpu.nucleos_logicos >= 1,
            "núcleos lógicos: {}",
            cpu.nucleos_logicos
        );
        assert!(!cpu.nombre.trim().is_empty(), "nombre de CPU vacío");
        if let Some(fisicos) = cpu.nucleos_fisicos {
            assert!(fisicos >= 1 && fisicos <= cpu.nucleos_logicos);
        }
    }

    #[test]
    fn detecta_memoria_real_sin_confundir_con_virtual() {
        let hardware = detectar_memoria();
        let memoria = hardware.valor().expect("Windows debe informar la RAM");
        assert!(memoria.total_bytes > 0);
        assert!(memoria.disponible_bytes <= memoria.total_bytes);
        assert_eq!(
            memoria.usada_bytes,
            memoria.total_bytes - memoria.disponible_bytes
        );
    }

    #[test]
    fn detecta_almacenamiento_real() {
        let hardware = detectar_almacenamiento();
        let unidades = hardware.valor().expect("Windows debe informar unidades");
        assert!(!unidades.is_empty());
        for unidad in unidades {
            assert!(unidad.total_bytes > 0);
            assert!(unidad.disponible_bytes <= unidad.total_bytes);
            assert!(!unidad.punto_montaje.is_empty());
        }
    }

    #[test]
    fn la_deteccion_de_gpu_no_falla_sin_gpu() {
        let gpu = detectar_gpu();
        match gpu {
            Detectado::Disponible(gpus) => {
                assert!(!gpus.is_empty());
                for g in gpus {
                    assert!(!g.modelo.trim().is_empty());
                }
            }
            Detectado::NoDisponible | Detectado::Desconocido => {}
            Detectado::NoSoportado => panic!("Windows debe intentar detectar la GPU"),
        }
    }

    #[test]
    fn detecta_hardware_completo_con_carpeta_de_modelos_propia() {
        let raiz =
            std::env::temp_dir().join(format!("nexus-platform-hw-{}-modelos", std::process::id()));
        std::fs::create_dir_all(&raiz).unwrap();
        let config = ConfiguracionHardware::con_rutas(vec![raiz.clone()]);

        let hardware = Windows.detectar_hardware(&config);

        assert!(hardware.cpu.esta_disponible());
        assert!(hardware.memoria.esta_disponible());
        assert!(hardware.modelos.esta_disponible());
        let _ = std::fs::remove_dir_all(&raiz);
    }
}
