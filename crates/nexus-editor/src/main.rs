//! NEXUS Editor — editor de código con IA local.
//!
//! Abre y guarda archivos de texto y consulta al modelo local a través de
//! `nexus-ai --consulta` (el mismo puente que usa la extensión de VS Code).

slint::include_modules!();
#[allow(dead_code)]
#[path = "../../nexus-app/src/archivos.rs"]
mod archivos;

const FORMATO: &str = r#"Eres un agente de programación. Implementa el pedido en el lenguaje del proyecto. Devuelve SOLO JSON válido: {"cambios":[{"ruta":"src/archivo.js","buscar":"","reemplazar":"contenido completo"}]}. Una entrada por archivo. Para editar usa buscar con un fragmento exacto y reemplazar con su sustituto. Para crear usa buscar vacío. Rutas relativas. Escapa saltos de línea. No escribas explicaciones."#;

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use slint::ComponentHandle;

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
    agente: bool,
) -> Result<String, String> {
    let exe = exe_nexus_ai().ok_or("No se encontró nexus-ai.exe junto al editor.")?;
    let entrada = serde_json::json!({
        "q": pregunta,
        "history": historial,
        "context": contexto,
        "editor_agente":agente,
        "instrucciones":if agente {FORMATO}else{""},
        "max_tokens":if agente {1200}else{300},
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
    let out = proceso.wait_with_output().map_err(|e| e.to_string())?;
    let salida = String::from_utf8_lossy(&out.stdout);
    let errores = String::from_utf8_lossy(&out.stderr);
    let estado = out.status;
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

use slint::{ModelRc, SharedString, VecModel};
use std::{fs, path::Path};

#[derive(Default)]
struct Documento {
    ruta: String,
    original: String,
    texto: String,
    destino: String,
}
impl Documento {
    fn titulo(&self) -> String {
        nombre(&self.destino)
    }
    fn guardar(&mut self) -> Result<(), String> {
        let ruta = self.destino.trim();
        if ruta.is_empty() {
            return Err("Indica una ruta para guardar.".into());
        }
        if ruta == self.ruta {
            if leer_archivo(ruta)? != self.original {
                return Err("El archivo cambió en disco. Guarda en otra ruta.".into());
            }
            guardar_archivo(ruta, &self.texto)?;
        } else {
            let mut f =
                fs::File::create_new(ruta).map_err(|e| format!("Elige un nombre nuevo. {e}"))?;
            f.write_all(self.texto.as_bytes())
                .map_err(|e| e.to_string())?;
            self.ruta = ruta.into();
        }
        self.destino = self.ruta.clone();
        self.original = self.texto.clone();
        Ok(())
    }
}
fn nombre(r: &str) -> String {
    Path::new(r)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(if r.is_empty() { "Sin título" } else { r })
        .into()
}

#[derive(Default)]
struct Chat {
    activo_agente: String,
    raiz: Option<PathBuf>,
    cambios: Vec<archivos::CambioPreparado>,
    turnos: Vec<(String, String, bool)>,
    adjuntos: Vec<usize>,
    borrador: String,
}
impl Chat {
    fn propuestas(&mut self, respuesta: &str) -> String {
        let Some(base) = &self.raiz else {
            return respuesta.into();
        };
        let Ok(datos) = serde_json::from_str::<serde_json::Value>(respuesta) else {
            return "Actualiza nexus-ai.exe para usar el agente.".into();
        };
        let mut resumen = datos["equipo"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for texto in datos["soluciones"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_str())
        {
            let mut cambios = archivos::parsear_cambios(texto);
            if cambios.is_empty() {
                let pedido = self.turnos.last().map_or("", |t| t.0.as_str());
                cambios = bloques_codigo(texto, pedido, &self.activo_agente);
            }
            let (listos, errores) = archivos::preparar(base, &cambios);
            for err in errores {
                resumen.push_str(&format!("\nOmitido: {err}"));
            }
            for cambio in listos {
                if !self
                    .cambios
                    .iter()
                    .any(|c| c.ruta.eq_ignore_ascii_case(&cambio.ruta))
                {
                    self.cambios.push(cambio);
                }
            }
        }
        if self.cambios.is_empty() {
            resumen
                .push_str("\nSin cambios válidos. Prueba con una ruta y una tarea más concreta.\n");
            resumen.push_str(datos["soluciones"][0].as_str().unwrap_or(""));
        } else {
            resumen.push_str(&format!(
                "\nProyecto: {}\nPor revisar: {}",
                base.display(),
                self.cambios
                    .iter()
                    .map(|c| c.ruta.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        resumen
    }
    fn contexto(&self, docs: &[Documento]) -> String {
        let limite = 2500 / self.adjuntos.len().max(1);
        self.adjuntos
            .iter()
            .map(|&i| {
                let d = &docs[i];
                let encabezado = format!("--- {} ---\n", d.titulo());
                let n = limite.saturating_sub(encabezado.chars().count() + 1);
                format!(
                    "{encabezado}{}\n",
                    d.texto.chars().take(n).collect::<String>()
                )
            })
            .collect()
    }
    fn historial(&self) -> Vec<Vec<String>> {
        let mut h: Vec<_> = self
            .turnos
            .iter()
            .rev()
            .filter(|t| !t.2)
            .take(3)
            .map(|t| vec![t.0.clone(), t.1.clone()])
            .collect();
        h.reverse();
        h
    }
}

#[derive(Default)]
struct Sesion {
    proyectos: Vec<String>,
    carpeta: String,
    entradas: Vec<String>,
    docs: Vec<Documento>,
    activo: usize,
    chats: Vec<Chat>,
    chat: usize,
    pendiente: Option<usize>,
    archivo: Option<PathBuf>,
}
type Datos = (Vec<String>, Vec<Vec<(String, String, bool)>>);
impl Sesion {
    fn cargar() -> Self {
        let mut s = Self {
            archivo: std::env::var_os("LOCALAPPDATA")
                .map(|p| PathBuf::from(p).join("NexusEditor.json")),
            ..Default::default()
        };
        if let Some(p) = &s.archivo {
            if p.exists() {
                if let Some((proyectos, chats)) = fs::read(p)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Datos>(&b).ok())
                {
                    s.proyectos = proyectos;
                    s.chats = chats
                        .into_iter()
                        .map(|turnos| Chat {
                            turnos,
                            ..Default::default()
                        })
                        .collect();
                } else {
                    s.archivo = None;
                }
            }
        }
        if s.chats.is_empty() {
            s.chats.push(Chat::default())
        }
        s.chat = s.chats.len() - 1;
        if let Some(p) = s.proyectos.last() {
            let _ = s.navegar(p.clone());
        }
        s
    }
    fn persistir(&self) -> Result<(), String> {
        let p = self
            .archivo
            .as_ref()
            .ok_or("Historial en memoria. Revisa NexusEditor.json.")?;
        let datos = serde_json::to_vec(&(
            &self.proyectos,
            self.chats
                .iter()
                .enumerate()
                .map(|(i, c)| &c.turnos[..c.turnos.len() - usize::from(self.pendiente == Some(i))])
                .collect::<Vec<_>>(),
        ))
        .map_err(|e| e.to_string())?;
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, datos)
            .and_then(|_| fs::rename(tmp, p))
            .map_err(|e| format!("No se guardó el historial. {e}"))
    }
    fn navegar(&mut self, r: String) -> Result<(), String> {
        let mut entradas: Vec<_> = fs::read_dir(&r)
            .map_err(|e| e.to_string())?
            .flatten()
            .filter_map(|e| e.path().into_os_string().into_string().ok())
            .collect();
        entradas.sort_by_cached_key(|p| (!Path::new(p).is_dir(), p.to_lowercase()));
        self.carpeta = r;
        self.entradas = entradas;
        Ok(())
    }
    fn abrir(&mut self, r: String) -> Result<(), String> {
        let path = fs::canonicalize(&r).map_err(|e| e.to_string())?;
        if path.is_dir() {
            self.navegar(r.clone())?;
            if !self.proyectos.contains(&r) {
                self.proyectos.push(r);
                self.persistir()?
            }
        } else if let Some(i) = self.docs.iter().position(|d| {
            !d.ruta.is_empty() && fs::canonicalize(&d.ruta).ok().as_ref() == Some(&path)
        }) {
            self.activo = i
        } else {
            let texto = leer_archivo(&r)?;
            if texto.contains('\0') {
                return Err("Archivo binario. Elige un archivo de texto.".into());
            }
            self.agregar(Documento {
                ruta: r.clone(),
                destino: r,
                original: texto.clone(),
                texto,
            });
        }
        Ok(())
    }
    fn agregar(&mut self, d: Documento) {
        self.activo = self.docs.len();
        self.docs.push(d)
    }
    fn cerrar(&mut self) {
        let i = self.activo;
        self.docs.remove(i);
        for c in &mut self.chats {
            c.adjuntos.retain(|&j| j != i);
            for j in &mut c.adjuntos {
                if *j > i {
                    *j -= 1
                }
            }
        }
        self.activo = i.min(self.docs.len().saturating_sub(1));
    }
    fn capturar(&mut self, w: &EditorWindow) {
        if let Some(d) = self.docs.get_mut(self.activo) {
            d.texto = w.get_codigo().into();
            d.destino = w.get_ruta().into()
        }
        self.chats[self.chat].borrador = w.get_pregunta().into();
    }
    fn mostrar(&self, w: &EditorWindow) {
        w.set_proyectos(lista(self.proyectos.iter().map(|r| nombre(r))));
        w.set_carpeta(self.carpeta.clone().into());
        w.set_entradas(lista(self.entradas.iter().map(|r| {
            if Path::new(r).is_dir() {
                format!("›  {}", nombre(r))
            } else {
                format!("    {}", nombre(r))
            }
        })));
        let c = &self.chats[self.chat];
        w.set_tabs(lista(self.docs.iter().enumerate().map(|(i, d)| {
            format!(
                "{}{}{}",
                if c.adjuntos.contains(&i) { "@ " } else { "" },
                d.titulo(),
                if d.texto != d.original { " •" } else { "" }
            )
        })));
        w.set_activo(self.activo as i32);
        let d = self.docs.get(self.activo);
        let codigo = d.map_or("", |d| &d.texto);
        if w.get_codigo() != codigo {
            w.set_codigo(codigo.into())
        }
        w.set_ruta(d.map_or("", |d| d.destino.as_str()).into());
        w.set_sucio(d.is_some_and(|d| d.texto != d.original));
        w.set_titulos(lista(self.chats.iter().enumerate().map(|(i, c)| {
            c.turnos
                .first()
                .map_or_else(|| format!("Nueva conversación {}", i + 1), |t| t.0.clone())
        })));
        w.set_chat(self.chat as i32);
        w.set_pregunta(c.borrador.clone().into());
        w.set_adjunto(c.adjuntos.contains(&self.activo));
        w.set_contexto(
            c.adjuntos
                .iter()
                .map(|&i| self.docs[i].titulo())
                .collect::<Vec<_>>()
                .join(", ")
                .into(),
        );
        w.set_ocupado(self.pendiente.is_some());
        w.set_revision(!c.cambios.is_empty());
        let mut mensajes = vec![];
        for (q, a, error) in &c.turnos {
            mensajes.push(MensajeEditor {
                autor: "Tú".into(),
                texto: q.into(),
                es_usuario: true,
                es_aviso: false,
            });
            mensajes.push(MensajeEditor {
                autor: "NEXUS".into(),
                texto: a.into(),
                es_usuario: false,
                es_aviso: *error,
            });
        }
        if let Some(p) = c.cambios.first() {
            mensajes.push(MensajeEditor {
                autor: format!(
                    "{} · {} · {} pendientes",
                    if p.nuevo { "Crear" } else { "Editar" },
                    p.ruta,
                    c.cambios.len()
                )
                .into(),
                texto: format!("ANTES\n{}\n\nDESPUÉS\n{}", p.antes, p.despues).into(),
                ..Default::default()
            });
        }
        w.set_mensajes(ModelRc::new(VecModel::from(mensajes)));
        w.set_aplicable(c.turnos.last().is_some_and(|t| !t.2));
    }

    fn accion(&mut self, w: &EditorWindow, a: &str, i: usize) -> Result<(), String> {
        match a {
            "proyecto" | "abrir" => {
                for r in elegir(a == "proyecto")? {
                    self.abrir(r)?
                }
            }
            "ruta" => self.abrir(w.get_buscar().trim().to_owned())?,
            "raiz" => self.navegar(self.proyectos[i].clone())?,
            "subir" => {
                if !self.proyectos.contains(&self.carpeta) {
                    if let Some(p) = Path::new(&self.carpeta).parent() {
                        self.navegar(p.display().to_string())?
                    }
                }
            }
            "entrada" => {
                let r = self.entradas[i].clone();
                if Path::new(&r).is_dir() {
                    self.navegar(r)?
                } else {
                    self.abrir(r)?
                }
            }
            "nuevo" | "aplicar" => {
                let texto = if a == "aplicar" {
                    self.chats[self.chat].turnos.last().unwrap().1.clone()
                } else {
                    String::new()
                };
                let destino = Path::new(&self.carpeta)
                    .join("nuevo.txt")
                    .display()
                    .to_string();
                self.agregar(Documento {
                    texto,
                    destino,
                    ..Default::default()
                });
            }
            "tab" => self.activo = i,
            "guardar" => {
                self.docs[self.activo].guardar()?;
                w.set_estado("Guardado".into());
                let _ = self.navegar(self.carpeta.clone());
            }
            "cerrar" | "descartar" => self.cerrar(),
            "chat" => self.chat = i,
            "crear" => {
                self.chat = self.chats.len();
                self.chats.push(Chat::default())
            }
            "adjuntar" => {
                let v = &mut self.chats[self.chat].adjuntos;
                if v.contains(&self.activo) {
                    v.retain(|&j| j != self.activo)
                } else if v.len() < 6 {
                    v.push(self.activo)
                } else {
                    return Err("Máximo 6 archivos por consulta.".into());
                }
            }
            "limpiar" => self.chats[self.chat].adjuntos.clear(),
            "aceptar" | "omitir" => {
                let c = &mut self.chats[self.chat];
                let p = c.cambios.first().ok_or("No hay cambios")?;
                let base = c.raiz.as_ref().ok_or("Falta proyecto")?;
                let accion = if a == "aceptar" {
                    if fs::canonicalize(&self.carpeta).as_ref().ok() != Some(base) {
                        return Err("Vuelve a la carpeta original para aplicar.".into());
                    }
                    let ruta = archivos::ruta_segura(base, &p.ruta).ok_or("Ruta inválida")?;
                    let abierto = self.docs.iter_mut().find(|d| {
                        !d.ruta.is_empty() && fs::canonicalize(&d.ruta).is_ok_and(|r| r == ruta)
                    });
                    if abierto
                        .as_ref()
                        .is_some_and(|d| d.texto != d.original || d.original != p.antes)
                    {
                        return Err(
                            "Hay cambios en la pestaña. Guarda y vuelve a pedir el cambio.".into(),
                        );
                    }
                    archivos::aplicar(base, p)?;
                    if let Some(d) = abierto {
                        d.texto = p.despues.clone();
                        d.original = p.despues.clone();
                    }
                    "Guardado"
                } else {
                    "Descartado"
                };
                let nota = format!("{accion}: {}", p.ruta);
                c.turnos
                    .last_mut()
                    .unwrap()
                    .1
                    .push_str(&format!("\n{nota}"));
                c.cambios.remove(0);
                w.set_estado(nota.into());
                self.navegar(self.carpeta.clone())?;
                self.persistir()?;
            }
            "enviar" if self.pendiente.is_none() => {
                let c = &mut self.chats[self.chat];
                if !c.cambios.is_empty() {
                    return Err("Revisa los cambios pendientes.".into());
                }
                let q = c.borrador.trim().to_owned();
                if q.is_empty() {
                    return Ok(());
                }
                let agente = w.get_agente() && !w.get_solo();
                let mut contexto = c.contexto(&self.docs);
                c.raiz = None;
                c.activo_agente.clear();
                if agente {
                    if self.carpeta.is_empty() {
                        return Err("Abre una carpeta para usar el agente.".into());
                    }
                    let base = fs::canonicalize(&self.carpeta)
                        .map_err(|_| "Abre una carpeta para usar el agente.")?;
                    let lista = archivos::listar_archivos(&base, 40)
                        .join(", ")
                        .chars()
                        .take(500)
                        .collect::<String>();
                    let mut activo = String::new();
                    if let Some((d, rel)) = self.docs.get(self.activo).and_then(|d| {
                        let path = fs::canonicalize(&d.ruta).ok()?;
                        Some((d, path.strip_prefix(&base).ok()?.to_owned()))
                    }) {
                        c.activo_agente = rel.display().to_string();
                        activo = format!("Activo: {}\n", rel.display());
                        if !c.adjuntos.contains(&self.activo) {
                            activo.extend(d.texto.chars().take(if contexto.is_empty() {
                                1700
                            } else {
                                750
                            }));
                        }
                    }
                    contexto = format!("{activo}\nArchivos: {lista}\n{contexto}");
                    c.raiz = Some(base);
                }
                let h = c.historial();
                c.borrador.clear();
                c.turnos.push((q.clone(), "Generando…".into(), true));
                self.pendiente = Some(self.chat);
                let weak = w.as_weak();
                std::thread::spawn(move || {
                    let res = consultar_ia(&q, &contexto, &h, agente);
                    let _ = weak.upgrade_in_event_loop(move |w| {
                        let error = res.is_err();
                        w.invoke_respuesta(res.unwrap_or_else(|e| e).into(), error)
                    });
                });
            }
            _ => {}
        }
        Ok(())
    }
}
fn bloques_codigo(texto: &str, pedido: &str, activo: &str) -> Vec<archivos::CambioArchivo> {
    let mut bloques = texto.split("```").skip(1);
    let mut cambios = Vec::new();
    while let (Some(bloque), Some(_)) = (bloques.next(), bloques.next()) {
        let Some((cabecera, codigo)) = bloque.split_once('\n') else {
            continue;
        };
        let etiqueta = cabecera.trim();
        let ext = match etiqueta.to_ascii_lowercase().as_str() {
            "javascript" | "js" => "js",
            "typescript" | "ts" => "ts",
            "python" | "py" => "py",
            "rust" | "rs" => "rs",
            "html" => "html",
            "css" => "css",
            "java" => "java",
            "json" => "json",
            "jsx" => "jsx",
            "tsx" => "tsx",
            "sql" => "sql",
            _ => "",
        };
        let ruta = if etiqueta.contains('.') {
            etiqueta.to_owned()
        } else if !ext.is_empty() {
            let fin = format!(".{ext}");
            pedido
                .split_whitespace()
                .map(|p| p.trim_matches(['`', '"', ',', '.', '\'']))
                .find(|p| p.ends_with(&fin))
                .or_else(|| activo.ends_with(&fin).then_some(activo))
                .map(str::to_owned)
                .unwrap_or_else(|| match ext {
                    "html" => "index.html".into(),
                    "css" => "style.css".into(),
                    _ => format!("main.{ext}"),
                })
        } else {
            continue;
        };
        if !codigo.trim().is_empty() {
            cambios.push(archivos::CambioArchivo {
                ruta,
                buscar: String::new(),
                reemplazar: codigo.into(),
            });
        }
    }
    cambios
}
fn lista(it: impl Iterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(it.map(Into::into).collect::<Vec<_>>()))
}

fn elegir(carpeta: bool) -> Result<Vec<String>, String> {
    let dialogo = if carpeta {
        "$d=New-Object Windows.Forms.FolderBrowserDialog; if($d.ShowDialog() -eq 'OK'){$d.SelectedPath}"
    } else {
        "$d=New-Object Windows.Forms.OpenFileDialog; $d.Multiselect=$true; if($d.ShowDialog() -eq 'OK'){$d.FileNames}"
    };
    let mut cmd = Command::new("powershell.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out=cmd.args(["-NoProfile","-STA","-Command",&format!("[Console]::OutputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; {dialogo}")]).output().map_err(|e|e.to_string())?;
    if !out.status.success() {
        return Err("No se abrió el selector. Usa la ruta manual.".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::to_owned)
        .collect())
}
fn main() -> Result<(), slint::PlatformError> {
    use std::{cell::RefCell, rc::Rc};
    let w = EditorWindow::new()?;
    let mut s = Sesion::cargar();
    for r in std::env::args().skip(1) {
        if let Err(e) = s.abrir(r) {
            w.set_estado(e.into())
        }
    }
    s.mostrar(&w);
    let sesion = Rc::new(RefCell::new(s));
    let s = sesion.clone();
    let weak = w.as_weak();
    w.on_accion(move |a, i| {
        let Some(w) = weak.upgrade() else { return };
        let mut s = s.borrow_mut();
        s.capturar(&w);
        w.set_estado("Listo".into());
        if let Err(e) = s.accion(&w, &a, i as usize) {
            w.set_estado(e.into())
        }
        s.mostrar(&w);
    });
    let weak = w.as_weak();
    let s = sesion.clone();
    w.on_respuesta(move |texto, error| {
        let Some(w) = weak.upgrade() else { return };
        let mut s = s.borrow_mut();
        s.capturar(&w);
        if let Some(i) = s.pendiente.take() {
            let respuesta = if error {
                texto.into()
            } else {
                s.chats[i].propuestas(texto.as_str())
            };
            let t = s.chats[i].turnos.last_mut().unwrap();
            t.1 = respuesta;
            t.2 = error;
            if let Err(e) = s.persistir() {
                w.set_estado(e.into())
            }
            s.mostrar(&w);
        }
    });
    let weak = w.as_weak();
    w.window().on_close_requested(move || {
        if let Some(w) = weak.upgrade() {
            let mut s = sesion.borrow_mut();
            s.capturar(&w);
            if s.docs.iter().any(|d| d.texto != d.original) {
                w.set_estado(
                    "Hay cambios pendientes. Guarda o descarta cada pestaña antes de salir.".into(),
                );
                w.set_solo(false);
                return slint::CloseRequestResponse::KeepWindowShown;
            }
        }
        slint::CloseRequestResponse::HideWindow
    });
    w.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segundo_intento_recupera_boton() {
        let cambios = bloques_codigo(
            "```html\n<button>Hola</button>\n```\nTokens generados",
            "Crea index.html con un botón",
            "home.js",
        );
        assert_eq!(cambios[0].ruta, "index.html");
        assert!(cambios[0].reemplazar.contains("<button>"));
        assert!(bloques_codigo("```html\ntruncado", "", "").is_empty());
    }

    #[test]
    fn equipo_revisa_y_protege_cambios() {
        let dir = std::env::temp_dir().join(format!("nx-equipo-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut chat = Chat {
            raiz: Some(dir.clone()),
            ..Default::default()
        };
        let propuesta = |ruta: &str, codigo: &str| {
            serde_json::json!({"cambios":[{"ruta":ruta,"buscar":"","reemplazar":codigo}]})
                .to_string()
        };
        let respuesta = serde_json::json!({"equipo":["PC","Android"],"soluciones":[propuesta("home.js","document.createElement('button')"),propuesta("style.css","button {color:red}"),propuesta("home.js","otro"),propuesta("../fuera.txt","no")]});
        assert!(chat.propuestas(&respuesta.to_string()).contains("Android"));
        assert_eq!(chat.cambios.len(), 2);
        assert!(!dir.join("home.js").exists());
        archivos::aplicar(&dir, &chat.cambios[0]).unwrap();
        assert!(fs::read_to_string(dir.join("home.js"))
            .unwrap()
            .contains("button"));
        fs::write(dir.join("style.css"), "manual").unwrap();
        assert!(archivos::aplicar(&dir, &chat.cambios[1]).is_err());
        fs::remove_file(dir.join("home.js")).unwrap();
        fs::remove_file(dir.join("style.css")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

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
        let err = consultar_ia("hola", "", &[], false).unwrap_err();
        std::env::remove_var("NEXUS_AI_EXE");
        assert!(!err.is_empty(), "el error debe explicar qué falló");
    }
    #[test]
    fn ventana_conserva_ediciones_y_separa_chats() {
        i_slint_backend_testing::init_no_event_loop();
        let w = EditorWindow::new().unwrap();
        w.show().unwrap();
        let mut s = Sesion {
            chats: vec![Chat::default()],
            ..Default::default()
        };
        let mut actuar = |a: &str, i| {
            s.capturar(&w);
            s.accion(&w, a, i).unwrap();
            s.mostrar(&w);
        };
        actuar("nuevo", 0);
        w.set_codigo("primero".into());
        w.set_pregunta("borrador".into());
        actuar("adjuntar", 0);
        actuar("nuevo", 0);
        w.set_codigo("segundo".into());
        actuar("tab", 0);
        assert_eq!(w.get_codigo(), "primero");
        assert!(w.get_sucio());
        actuar("crear", 0);
        assert_eq!(w.get_contexto(), "");
        assert_eq!(w.get_pregunta(), "");
        w.set_solo(true);
        actuar("chat", 0);
        assert!(w.get_adjunto());
        assert_eq!(w.get_pregunta(), "borrador");
        w.set_solo(false);
        actuar("tab", 1);
        assert_eq!(w.get_codigo(), "segundo");
    }
    #[test]
    fn adjuntos_explicitos_y_limitados() {
        let mut s = Sesion::default();
        for t in ["privado", "uno", "dos"] {
            s.agregar(Documento {
                texto: t.repeat(3000),
                ..Default::default()
            })
        }
        let mut c = Chat::default();
        assert!(c.contexto(&s.docs).is_empty());
        c.adjuntos = vec![1, 2];
        let texto = c.contexto(&s.docs);
        assert!(
            texto.contains("uno")
                && texto.contains("dos")
                && !texto.contains("privado")
                && texto.chars().count() <= 2500
        );
        s.chats.push(c);
        s.activo = 0;
        s.cerrar();
        assert_eq!(s.chats[0].adjuntos, [0, 1]);
    }
    #[test]
    fn evita_sobrescribir_cambios_externos() {
        let p = std::env::temp_dir().join(format!("nexus-conflicto-{}.txt", std::process::id()));
        let mut d = Documento {
            destino: p.display().to_string(),
            texto: "uno".into(),
            ..Default::default()
        };
        d.guardar().unwrap();
        fs::write(&p, "externo").unwrap();
        assert!(d.guardar().is_err());
        assert_eq!(fs::read_to_string(&p).unwrap(), "externo");
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn proyectos_e_historial_sin_adjuntos() {
        let p = std::env::temp_dir().join(format!("nexus-historial-{}.json", std::process::id()));
        let mut s = Sesion {
            archivo: Some(p.clone()),
            chats: vec![Chat::default()],
            ..Default::default()
        };
        s.abrir("src".into()).unwrap();
        s.abrir("ui".into()).unwrap();
        s.chats[0]
            .turnos
            .push(("hola".into(), "respuesta".into(), false));
        s.persistir().unwrap();
        let (proyectos, chats): Datos = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
        assert_eq!(proyectos, ["src", "ui"]);
        assert_eq!(chats[0], s.chats[0].turnos);
        fs::remove_file(p).unwrap();
    }
}
