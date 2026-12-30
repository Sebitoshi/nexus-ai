//! NEXUS Editor — editor de código con IA local.
//!
//! Abre y guarda archivos de texto y consulta al modelo local a través de
//! `nexus-ai --consulta` (el mismo puente que usa la extensión de VS Code).

slint::include_modules!();

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use slint::{ComponentHandle, Model};

/// Localiza el ejecutable `nexus-ai` que sirve la consulta a la IA local.
fn exe_nexus_ai() -> Option<PathBuf> {
    if let Some(ruta) = std::env::var_os("NEXUS_AI_EXE") {
        return Some(PathBuf::from(ruta));
    }
    let nombre = if cfg!(windows) {
        "nexus-ai.exe"
    } else {
        "nexus-ai"
    };
    if let Ok(actual) = std::env::current_exe() {
        if let Some(dir) = actual.parent() {
            let candidato = dir.join(nombre);
            if candidato.is_file() {
                return Some(candidato);
            }
        }
    }
    Some(PathBuf::from(nombre))
}

/// Envía una pregunta al motor local y devuelve la respuesta como texto.
fn consultar_ia(
    pregunta: &str,
    contexto: &str,
    historial: &[Vec<String>],
) -> Result<String, String> {
    let exe = exe_nexus_ai().ok_or("No se encontró nexus-ai.exe junto al editor.")?;
    let entrada = serde_json::json!({
        "q": pregunta,
        "history": historial,
        "context": contexto,
    });
    let mut proceso = Command::new(&exe)
        .arg("--consulta")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("No se pudo iniciar {}: {e}", exe.display()))?;
    if let Some(mut stdin) = proceso.stdin.take() {
        stdin
            .write_all(entrada.to_string().as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let mut salida = String::new();
    if let Some(mut stdout) = proceso.stdout.take() {
        stdout
            .read_to_string(&mut salida)
            .map_err(|e| e.to_string())?;
    }
    let mut errores = String::new();
    if let Some(mut stderr) = proceso.stderr.take() {
        let _ = stderr.read_to_string(&mut errores);
    }
    let estado = proceso.wait().map_err(|e| e.to_string())?;
    if !estado.success() {
        let mensaje = errores
            .trim()
            .lines()
            .last()
            .filter(|l| !l.trim().is_empty())
            .or_else(|| {
                salida
                    .trim()
                    .lines()
                    .last()
                    .filter(|l| !l.trim().is_empty())
            })
            .unwrap_or("El motor local no respondió. Abre NEXUS y activa un modelo.");
        return Err(mensaje.trim().to_owned());
    }
    let respuesta = salida.trim().to_owned();
    if respuesta.is_empty() {
        return Err("El modelo no generó texto. Prueba otra pregunta.".into());
    }
    Ok(respuesta)
}

fn leer_archivo(ruta: &str) -> Result<String, String> {
    std::fs::read_to_string(ruta).map_err(|e| format!("No se pudo leer {ruta}: {e}"))
}

fn guardar_archivo(ruta: &str, contenido: &str) -> Result<(), String> {
    std::fs::write(ruta, contenido).map_err(|e| format!("No se pudo guardar {ruta}: {e}"))
}

fn main() -> Result<(), slint::PlatformError> {
    let window = EditorWindow::new()?;
    window.set_ia_disponible(exe_nexus_ai().is_some());
    window.set_ia_estado(if exe_nexus_ai().is_some() {
        "IA local".into()
    } else {
        "Sin motor".into()
    });

    if let Some(ruta) = std::env::args().nth(1) {
        if let Ok(texto) = leer_archivo(&ruta) {
            window.set_codigo(texto.into());
            window.set_estado(format!("Abierto · {ruta}").into());
        } else {
            window.set_estado(format!("No se pudo abrir · {ruta}").into());
        }
        window.set_ruta_archivo(ruta.into());
    }

    let weak = window.as_weak();
    window.on_abrir(move || {
        let Some(w) = weak.upgrade() else { return };
        let ruta = w.get_ruta_archivo().to_string();
        match leer_archivo(&ruta) {
            Ok(texto) => {
                w.set_codigo(texto.into());
                w.set_modificado(false);
                w.set_estado(format!("Abierto · {ruta}").into());
            }
            Err(e) => w.set_estado(e.into()),
        }
    });

    let weak = window.as_weak();
    window.on_guardar(move || {
        let Some(w) = weak.upgrade() else { return };
        let ruta = w.get_ruta_archivo().to_string();
        let texto = w.get_codigo().to_string();
        match guardar_archivo(&ruta, &texto) {
            Ok(()) => {
                w.set_modificado(false);
                w.set_estado(format!("Guardado · {ruta}").into());
            }
            Err(e) => w.set_estado(e.into()),
        }
    });

    let weak = window.as_weak();
    window.on_nuevo(move || {
        let Some(w) = weak.upgrade() else { return };
        w.set_codigo("".into());
        w.set_modificado(false);
        w.set_ultima_respuesta("".into());
        w.set_estado("Archivo nuevo sin guardar. Escribe la ruta y pulsa Guardar.".into());
    });

    let weak = window.as_weak();
    window.on_aplicar_respuesta(move || {
        let Some(w) = weak.upgrade() else { return };
        let respuesta = w.get_ultima_respuesta().to_string();
        if respuesta.is_empty() || w.get_generando() {
            return;
        }
        w.set_codigo(respuesta.into());
        w.set_modificado(true);
        w.set_estado("Respuesta aplicada al editor. Pulsa Guardar para conservarla.".into());
    });

    let weak = window.as_weak();
    window.on_enviar_ia(move |texto| {
        let Some(w) = weak.upgrade() else { return };
        let pregunta = texto.trim().to_string();
        if pregunta.is_empty() || w.get_generando() {
            return;
        }
        let mut mensajes = w.get_mensajes().iter().collect::<Vec<_>>();
        mensajes.push(MensajeEditor {
            autor: "Tú".into(),
            texto: pregunta.clone().into(),
            es_usuario: true,
            es_aviso: false,
        });
        mensajes.push(MensajeEditor {
            autor: "NEXUS AI".into(),
            texto: "Generando respuesta…".into(),
            es_usuario: false,
            es_aviso: true,
        });
        w.set_mensajes(slint::ModelRc::new(slint::VecModel::from(mensajes.clone())));
        w.set_generando(true);
        w.set_ia_estado("Generando…".into());
        w.set_ultima_respuesta("".into());

        let codigo = w.get_codigo().to_string();
        let contexto: String = codigo.chars().take(2500).collect();
        let mut historial: Vec<Vec<String>> = Vec::new();
        for par in mensajes.chunks(2).rev().skip(1).take(3) {
            if par.len() == 2 && !par[1].es_aviso {
                historial.push(vec![par[0].texto.to_string(), par[1].texto.to_string()]);
            }
        }
        historial.reverse();

        let destino = w.as_weak();
        std::thread::spawn(move || {
            let resultado = consultar_ia(&pregunta, &contexto, &historial);
            let _ = destino.upgrade_in_event_loop(move |w| {
                let mut lista = w.get_mensajes().iter().collect::<Vec<_>>();
                if let Some(ultimo) = lista.last_mut() {
                    match &resultado {
                        Ok(respuesta) => {
                            ultimo.texto = respuesta.clone().into();
                            ultimo.es_aviso = false;
                        }
                        Err(e) => {
                            ultimo.texto = e.clone().into();
                            ultimo.es_aviso = true;
                        }
                    }
                }
                w.set_mensajes(slint::ModelRc::new(slint::VecModel::from(lista)));
                w.set_generando(false);
                match resultado {
                    Ok(respuesta) => {
                        w.set_ultima_respuesta(respuesta.into());
                        w.set_ia_estado("IA local".into());
                        w.set_ia_disponible(true);
                    }
                    Err(_) => {
                        w.set_ia_estado("Revisar modelo".into());
                        w.set_ia_disponible(false);
                    }
                }
            });
        });
    });

    window.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leer_y_guardar_archivo_funciona() {
        let ruta = std::env::temp_dir().join(format!("nexus-editor-{}.txt", std::process::id()));
        let ruta_txt = ruta.to_string_lossy().into_owned();
        guardar_archivo(&ruta_txt, "fn main() {}\n").unwrap();
        assert_eq!(leer_archivo(&ruta_txt).unwrap(), "fn main() {}\n");
        let _ = std::fs::remove_file(&ruta);
    }

    #[test]
    fn error_si_no_existe_el_archivo() {
        assert!(leer_archivo("Z:\\no\\existe\\archivo.txt").is_err());
    }

    #[test]
    fn consulta_ia_falla_con_ejecutable_inexistente() {
        std::env::set_var("NEXUS_AI_EXE", "Z:\\nexus-no-existe.exe");
        let err = consultar_ia("hola", "", &[]).unwrap_err();
        std::env::remove_var("NEXUS_AI_EXE");
        assert!(!err.is_empty(), "el error debe explicar qué falló");
    }
}
