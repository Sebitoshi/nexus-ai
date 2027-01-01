//! Implementación de la plataforma para Windows 10/11 de 64 bits.
//!
//! Detección de hardware:
//! - CPU y memoria RAM: `sysinfo` (datos reales del sistema; la memoria es física, no virtual).
//! - Almacenamiento: `sysinfo` (unidades montadas con su espacio real).
//! - GPU: `Win32_VideoController` mediante PowerShell/CIM. Es la fuente más fiable sin
//!   dependencias nativas extra; `AdapterRAM` es de 32 bits, así que la memoria puede
//!   faltar o estar limitada a 4 GiB (se informa `None` si no viene).
//! - Modelos locales: búsqueda en carpetas y formatos configurables (ver [`ConfiguracionHardware`]).

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, Once, OnceLock};

use sysinfo::{Disks, System};

use crate::hardware::{
    detectar_modelos, ConfiguracionHardware, CpuInfo, Detectado, GpuInfo, Hardware, MemoriaInfo,
    MetricasEquipo, UnidadInfo,
};
use crate::{Plataforma, Sistema, NOMBRE_APLICACION};

/// Plataforma en Windows. Es la única implementación verificada.
#[derive(Debug, Default)]
pub struct Windows;

static CPU_CACHE: OnceLock<Detectado<CpuInfo>> = OnceLock::new();
static GPU_CACHE: OnceLock<Detectado<Vec<GpuInfo>>> = OnceLock::new();

impl Plataforma for Windows {
    fn conectar_vscode(&self, manifest: &str, js: &str) -> Result<String, String> {
        use std::os::windows::process::CommandExt;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let output = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                include_str!("vscode.ps1"),
            ])
            .env("NX_EXE", exe)
            .env("NX_JSON", manifest)
            .env("NX_JS", js)
            .creation_flags(0x08000000)
            .output()
            .map_err(|e| e.to_string())?;
        let estado = String::from_utf8_lossy(&output.stdout);
        match estado.trim().lines().last() {
            Some("OK") => {
                Ok("Extensión instalada. En VS Code pulsa NEXUS AI en la barra inferior.".into())
            }
            Some("ISOLATED") => Ok(
                "Sin permiso en tu perfil habitual. Se abrió VS Code con un perfil de NEXUS."
                    .into(),
            ),
            Some("MISSING") => {
                Err("No se encontró VS Code. Instálalo y vuelve a intentarlo.".into())
            }
            _ => Err("No se pudo instalar o abrir la extensión en VS Code.".into()),
        }
    }
    fn buscar_web(&self, pregunta: &str) -> Option<Vec<u8>> {
        use std::{
            io::Write,
            os::windows::process::CommandExt,
            process::{Command, Stdio},
        };
        let mut p = Command::new(
            std::env::current_exe()
                .ok()?
                .with_file_name("nexus-runtime")
                .join("node.exe"),
        )
        .args(["-e", include_str!("red.cjs")])
        .env_remove("NODE_OPTIONS")
        .env("NX_MODULE", "search")
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
        p.stdin.take()?.write_all(pregunta.as_bytes()).ok()?;
        Some(p.wait_with_output().ok()?.stdout)
    }
    fn iniciar_red(&self, opciones: crate::OpcionesRed) -> std::io::Result<std::process::Child> {
        use std::io::Write;
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        let dir = std::env::current_exe()?.with_file_name("nexus-runtime");
        let ssl = std::path::Path::new(r"C:\Program Files\Git\usr\bin\openssl.exe");
        if !dir.join("node.exe").is_file()
            || !dir.join("llama-server.exe").is_file()
            || !dir.join("ggml-rpc-server.exe").is_file()
            || (opciones.modelo.is_some() && !ssl.is_file())
        {
            return Err(std::io::Error::other(
                "Faltan componentes de nexus-runtime o Git con OpenSSL",
            ));
        }
        if opciones.pares.contains(['\r', '\n', '\0']) || opciones.pares.len() > 512 {
            return Err(std::io::Error::other("Código de colaborador inválido"));
        }
        let mut child = Command::new(dir.join("node.exe"))
            .args(["-e", include_str!("red.cjs")])
            .env_remove("NX_TEST")
            .env_remove("NX_MODULE")
            .env_remove("NODE_OPTIONS")
            .env(
                "NX_REMOTE",
                opciones.remoto.map(|ip| ip.to_string()).unwrap_or_default(),
            )
            .env("NX_REMOTE_KEY", &opciones.clave)
            .env("NX_REMOTE_PIN", &opciones.huella)
            .env(
                "NX_REMOTE_AUTO",
                if opciones.agente_auto { "1" } else { "0" },
            )
            .env("NX_TOOLS", &dir)
            .env("NX_OPENSSL", ssl)
            .env("NX_MODEL", opciones.modelo.unwrap_or_default())
            .env("NX_CPU", opciones.cpu.to_string())
            .env("NX_RAM", opciones.ram_mb.to_string())
            .env("NX_WEB", if opciones.web { "1" } else { "0" })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(0x08000000)
            .spawn()?;
        write!(
            child.stdin.as_mut().unwrap(),
            "{}\n{}\0",
            opciones.pares,
            opciones.pagina
        )?;
        Ok(child)
    }
    fn descargar_gguf(
        &self,
        url: &str,
        destino: &std::path::Path,
        progreso: &mut dyn FnMut(u64),
    ) -> std::io::Result<()> {
        use std::io::{Read, Write};
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        let mut archivo = std::fs::File::create(destino)?;
        let mut proceso = Command::new("curl.exe")
            .args([
                "-q",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "-fsL",
                "--connect-timeout",
                "20",
                "--speed-limit",
                "1024",
                "--speed-time",
                "60",
                url,
            ])
            .creation_flags(0x08000000)
            .stdout(Stdio::piped())
            .spawn()?;
        let mut salida = proceso.stdout.take().unwrap();
        let mut buffer = [0; 65536];
        let mut total = 0;
        let copia = (|| -> std::io::Result<()> {
            loop {
                let n = salida.read(&mut buffer)?;
                if n == 0 {
                    return archivo.sync_all();
                }
                archivo.write_all(&buffer[..n])?;
                total += n as u64;
                progreso(total);
            }
        })();
        if copia.is_err() {
            let _ = proceso.kill();
        }
        let estado = proceso.wait()?;
        copia?;
        if !estado.success() {
            return Err(std::io::Error::other(format!(
                "Falló la descarga ({estado}). Revisa Internet y reintenta."
            )));
        }
        Ok(())
    }

    fn sha256(&self, archivo: &std::path::Path) -> std::io::Result<String> {
        use std::os::windows::process::CommandExt;
        let salida = std::process::Command::new("certutil.exe")
            .arg("-hashfile")
            .arg(archivo)
            .arg("SHA256")
            .creation_flags(0x08000000)
            .output()?;
        String::from_utf8_lossy(&salida.stdout)
            .lines()
            .map(str::trim)
            .find(|linea| {
                salida.status.success()
                    && linea.len() == 64
                    && linea.bytes().all(|b| b.is_ascii_hexdigit())
            })
            .map(str::to_ascii_lowercase)
            .ok_or_else(|| std::io::Error::other("No se pudo verificar el archivo"))
    }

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

    fn elegir_carpeta(&self) -> Option<String> {
        use std::os::windows::process::CommandExt;
        let guion = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = 'Elige la carpeta de trabajo de NEXUS AI'; $d.ShowNewFolderButton = $true; if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { [Console]::Out.WriteLine($d.SelectedPath) }";
        let salida = std::process::Command::new("powershell.exe")
            .args(["-STA", "-NoProfile", "-NonInteractive", "-Command", guion])
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        if !salida.status.success() {
            return None;
        }
        let ruta = String::from_utf8_lossy(&salida.stdout).trim().to_string();
        if ruta.is_empty() || !PathBuf::from(&ruta).is_dir() {
            None
        } else {
            Some(ruta)
        }
    }

    fn metricas_equipo(&self) -> MetricasEquipo {
        let (cpu_porciento, ram_porciento) = uso_cpu_y_ram();
        iniciar_muestreo_gpu();
        let gpu = match GPU_USO.load(Ordering::Relaxed) {
            valor if valor >= 0 => Some(valor as f32 / 10.0),
            _ => None,
        };
        MetricasEquipo {
            cpu_porciento,
            gpu_porciento: gpu,
            ram_porciento,
            // Windows no ofrece un sensor de RPM fiable sin controladores extra.
            ventilador_rpm: None,
        }
    }
}

static SISTEMA_USO: OnceLock<Mutex<Option<System>>> = OnceLock::new();
static GPU_USO: AtomicI32 = AtomicI32::new(-1);
static GPU_INICIADA: Once = Once::new();

/// Uso de CPU y RAM con un `System` reutilizado (sysinfo necesita dos lecturas).
fn uso_cpu_y_ram() -> (Option<f32>, Option<f32>) {
    let candado = SISTEMA_USO.get_or_init(|| Mutex::new(None));
    let mut guard = candado
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner());
    let sistema = match guard.as_mut() {
        Some(sistema) => sistema,
        None => match System::new() {
            Ok(nuevo) => guard.insert(nuevo),
            Err(_) => return (None, None),
        },
    };
    sistema.refresh_cpu_usage();
    sistema.refresh_memory();
    let cpu = if sistema.cpus().is_empty() {
        None
    } else {
        Some(sistema.global_cpu_usage().clamp(0.0, 100.0))
    };
    let total = sistema.total_memory();
    let ram = if total == 0 {
        None
    } else {
        let usado = total.saturating_sub(sistema.available_memory());
        Some(((usado as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32)
    };
    (cpu, ram)
}

fn parsear_uso_gpu(linea: &str) -> Option<f32> {
    let texto = linea.trim();
    if texto.eq_ignore_ascii_case("none") || texto.is_empty() {
        return None;
    }
    texto
        .parse::<i32>()
        .ok()
        .filter(|valor| (0..=100).contains(valor))
        .map(|valor| valor as f32)
}

/// Arranca un lector oculto de PowerShell que consulta los contadores de GPU cada 2 s.
/// El proceso termina solo cuando termina el proceso padre de NEXUS.
fn iniciar_muestreo_gpu() {
    GPU_INICIADA.call_once(|| {
        std::thread::spawn(|| {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            const GUION: &str = "$p=[int]$env:NX_PADRE; while (Get-Process -Id $p -ErrorAction SilentlyContinue) { try { $s=(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -ErrorAction Stop | Measure-Object -Property UtilizationPercentage -Sum).Sum; if ($null -eq $s) { 'none' } else { [string][int][Math]::Min(100,[Math]::Max(0,[Math]::Round($s))) } } catch { 'none' }; Start-Sleep -Seconds 2 }";

            use std::os::windows::process::CommandExt;
            use std::process::{Command, Stdio};
            let Ok(mut hijo) = Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-Command", GUION])
                .env("NX_PADRE", std::process::id().to_string())
                .creation_flags(CREATE_NO_WINDOW)
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                return;
            };
            let Some(salida) = hijo.stdout.take() else {
                return;
            };
            for linea in BufReader::new(salida).lines().map_while(Result::ok) {
                match parsear_uso_gpu(&linea) {
                    Some(valor) => GPU_USO.store((valor * 10.0).round() as i32, Ordering::Relaxed),
                    None => GPU_USO.store(-1, Ordering::Relaxed),
                }
            }
        });
    });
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

#[test]
fn interpreta_la_linea_de_uso_de_gpu() {
    assert_eq!(parsear_uso_gpu("45"), Some(45.0));
    assert_eq!(parsear_uso_gpu(" 100 \r"), Some(100.0));
    assert_eq!(parsear_uso_gpu("none"), None);
    assert_eq!(parsear_uso_gpu(""), None);
    assert_eq!(parsear_uso_gpu("250"), None);
    assert_eq!(parsear_uso_gpu("texto"), None);
}

#[test]
fn uso_de_cpu_y_ram_en_rango() {
    let _ = uso_cpu_y_ram();
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (cpu, ram) = uso_cpu_y_ram();
    let cpu = cpu.expect("Windows debe informar uso de CPU");
    let ram = ram.expect("Windows debe informar uso de RAM");
    assert!((0.0..=100.0).contains(&cpu), "cpu: {cpu}");
    assert!((0.0..=100.0).contains(&ram), "ram: {ram}");
}

#[test]
fn comprueba_sha256_local() {
    let archivo = std::env::temp_dir().join(format!("nexus hash {}.tmp", std::process::id()));
    std::fs::write(&archivo, b"abc").unwrap();
    let hash = Windows.sha256(&archivo);
    std::fs::remove_file(archivo).unwrap();
    assert_eq!(
        hash.unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
