//! Propuestas y aplicación de cambios reales en archivos desde el chat del PC.
//!
//! Reglas:
//! - Solo se escribe dentro de la carpeta de trabajo elegida por el usuario.
//! - Nada se escribe sin permiso explícito: primero se prepara la propuesta y
//!   el usuario pulsa «Aplicar cambios».
//! - Se rechazan rutas absolutas, `..`, carpetas de compilación o control de versiones.

use std::path::{Path, PathBuf};

const IGNORAR: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    ".freebuff",
    "out",
    ".vscode",
    "__pycache__",
];
const MAX_CAMBIOS: usize = 6;
const MAX_ARCHIVOS: usize = 120;
const MAX_BYTES_LECTURA: u64 = 512 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CambioArchivo {
    pub ruta: String,
    pub buscar: String,
    pub reemplazar: String,
}

#[derive(Clone, Debug)]
pub struct CambioPreparado {
    pub ruta: String,
    pub buscar: String,
    pub reemplazar: String,
    pub nuevo: bool,
    pub antes: String,
    pub despues: String,
}

/// Lista los archivos de la carpeta (máximo `limite`, profundidad 4).
pub fn listar_archivos(raiz: &Path, limite: usize) -> Vec<String> {
    let limite = limite.clamp(1, MAX_ARCHIVOS);
    let mut salida = Vec::new();
    recorrer(raiz, "", 0, limite, &mut salida);
    salida
}

fn recorrer(dir: &Path, rel: &str, profundidad: usize, limite: usize, salida: &mut Vec<String>) {
    if salida.len() >= limite || profundidad > 4 {
        return;
    }
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<_> = entradas.filter_map(Result::ok).collect();
    items.sort_by_key(|e| e.file_name().to_string_lossy().to_lowercase());
    for item in items {
        if salida.len() >= limite {
            break;
        }
        let nombre = item.file_name().to_string_lossy().into_owned();
        if IGNORAR.contains(&nombre.to_lowercase().as_str()) {
            continue;
        }
        let ruta = if rel.is_empty() {
            nombre.clone()
        } else {
            format!("{rel}/{nombre}")
        };
        let Ok(tipo) = item.file_type() else {
            continue;
        };
        if tipo.is_dir() {
            recorrer(&item.path(), &ruta, profundidad + 1, limite, salida);
        } else if tipo.is_file() {
            salida.push(ruta);
        }
    }
}

/// Convierte una ruta relativa propuesta en una ruta segura dentro de `raiz`.
pub fn ruta_segura(raiz: &Path, rel: &str) -> Option<PathBuf> {
    let limpio = rel.trim().trim_matches('`').replace('\\', "/");
    let limpio = limpio.trim_start_matches("./");
    if limpio.is_empty() || limpio.starts_with('/') || limpio.contains(':') {
        return None;
    }
    let mut salida = raiz.to_path_buf();
    let mut partes = 0;
    for parte in limpio.split('/') {
        if parte.is_empty() || parte == "." || parte == ".." {
            return None;
        }
        if parte.len() > 120
            || parte.ends_with('.')
            || parte.ends_with(' ')
            || parte
                .chars()
                .any(|c| c.is_control() || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
        {
            return None;
        }
        if IGNORAR.contains(&parte.to_lowercase().as_str()) {
            return None;
        }
        partes += 1;
        if partes > 16 {
            return None;
        }
        salida.push(parte);
        match salida.symlink_metadata() {
            Ok(m) if m.file_type().is_symlink() || !m.is_file() && !m.is_dir() => return None,
            Ok(_) => {
                if !salida
                    .canonicalize()
                    .ok()?
                    .starts_with(raiz.canonicalize().ok()?)
                {
                    return None;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    if let (Ok(base), Ok(real)) = (raiz.canonicalize(), salida.canonicalize()) {
        if !real.starts_with(&base) {
            return None;
        }
    }
    Some(salida)
}

fn leer_texto(ruta: &Path) -> Result<String, String> {
    let tamano = std::fs::metadata(ruta).map_err(|e| e.to_string())?.len();
    if tamano > MAX_BYTES_LECTURA {
        return Err("el archivo es demasiado grande".into());
    }
    std::fs::read_to_string(ruta).map_err(|e| e.to_string())
}

/// Archivos de la lista que se mencionan en el texto (máximo 3).
pub fn archivos_mencionados(texto: &str, lista: &[String]) -> Vec<String> {
    let minusculas = texto.to_lowercase();
    let mut salida = Vec::new();
    for archivo in lista {
        let nombre = archivo.rsplit('/').next().unwrap_or(archivo).to_lowercase();
        if minusculas.contains(&archivo.to_lowercase()) || minusculas.contains(&nombre) {
            salida.push(archivo.clone());
            if salida.len() >= 3 {
                break;
            }
        }
    }
    salida
}

fn es_marca(marca: &str, nombre: &str) -> bool {
    marca == nombre || marca.starts_with(&format!("{nombre}:"))
}

fn limpiar_marca(linea: &str) -> String {
    let t = linea.trim();
    t.trim_start_matches("<<<")
        .trim_end_matches(">>>")
        .trim()
        .trim_end_matches(':')
        .trim()
        .to_string()
}

fn rango_json_cambios(texto: &str) -> Option<(usize, usize)> {
    let bytes = texto.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'{' {
            i += 1;
            continue;
        }
        let mut nivel = 0i32;
        let mut en_cadena = false;
        let mut escape = false;
        let mut j = i;
        while j < bytes.len() {
            let c = bytes[j] as char;
            if en_cadena {
                if escape {
                    escape = false;
                } else if c == '\\' {
                    escape = true;
                } else if c == '"' {
                    en_cadena = false;
                }
            } else if c == '"' {
                en_cadena = true;
            } else if c == '{' {
                nivel += 1;
            } else if c == '}' {
                nivel -= 1;
                if nivel == 0 {
                    let trozo = &texto[i..=j];
                    if let Ok(valor) = serde_json::from_str::<serde_json::Value>(trozo) {
                        if valor.get("cambios").and_then(|v| v.as_array()).is_some() {
                            return Some((i, j + 1));
                        }
                    }
                    break;
                }
            }
            j += 1;
        }
        i += 1;
    }
    None
}

/// Extrae los cambios propuestos de la respuesta del modelo.
/// Acepta JSON `{"cambios":[...]}` o bloques `<<<ARCHIVO: ...>>>`.
pub fn parsear_cambios(texto: &str) -> Vec<CambioArchivo> {
    let mut cambios = Vec::new();
    if let Some((inicio, fin)) = rango_json_cambios(texto) {
        if let Ok(valor) = serde_json::from_str::<serde_json::Value>(&texto[inicio..fin]) {
            if let Some(lista) = valor.get("cambios").and_then(|v| v.as_array()) {
                for c in lista {
                    let Some(ruta) = c.get("ruta").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let buscar = c
                        .get("buscar")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    let reemplazar = c
                        .get("reemplazar")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    if buscar.is_empty() && reemplazar.is_empty() {
                        continue;
                    }
                    cambios.push(CambioArchivo {
                        ruta: ruta.trim().trim_matches('`').replace('\\', "/"),
                        buscar,
                        reemplazar,
                    });
                    if cambios.len() >= MAX_CAMBIOS {
                        break;
                    }
                }
            }
        }
        if !cambios.is_empty() {
            return cambios;
        }
    }

    let mut ruta = String::new();
    let mut seccion = 0u8; // 0 = nada, 1 = buscar, 2 = reemplazar/contenido
    let mut buscar_lineas: Vec<String> = Vec::new();
    let mut reemplazo_lineas: Vec<String> = Vec::new();
    let mut en_cerca = false;
    let mut cerca_vista = false;
    let guardar = |ruta: &str,
                   buscar_lineas: &mut Vec<String>,
                   reemplazo_lineas: &mut Vec<String>,
                   cambios: &mut Vec<CambioArchivo>| {
        if ruta.is_empty() || cambios.len() >= MAX_CAMBIOS {
            buscar_lineas.clear();
            reemplazo_lineas.clear();
            return;
        }
        let buscar = buscar_lineas.join("\n").trim().to_string();
        let reemplazar = reemplazo_lineas.join("\n");
        if !buscar.is_empty() || !reemplazar.trim().is_empty() {
            cambios.push(CambioArchivo {
                ruta: ruta.trim().trim_matches('`').replace('\\', "/"),
                buscar,
                reemplazar,
            });
        }
        buscar_lineas.clear();
        reemplazo_lineas.clear();
    };

    for linea in texto.lines() {
        let cruda = linea.trim();
        let marca = limpiar_marca(cruda);
        let mayus = marca.to_uppercase();
        if es_marca(&mayus, "ARCHIVO") {
            guardar(
                &ruta,
                &mut buscar_lineas,
                &mut reemplazo_lineas,
                &mut cambios,
            );
            ruta = marca
                .split_once(':')
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
            seccion = 0;
            en_cerca = false;
            cerca_vista = false;
            continue;
        }
        if ruta.is_empty() {
            continue;
        }
        if es_marca(&mayus, "FIN") {
            guardar(
                &ruta,
                &mut buscar_lineas,
                &mut reemplazo_lineas,
                &mut cambios,
            );
            ruta.clear();
            seccion = 0;
            en_cerca = false;
            cerca_vista = false;
            continue;
        }
        if es_marca(&mayus, "BUSCAR") {
            seccion = 1;
            let resto = marca
                .split_once(':')
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
            if !resto.is_empty() {
                buscar_lineas.push(resto);
            }
            continue;
        }
        if es_marca(&mayus, "REEMPLAZAR") || es_marca(&mayus, "CONTENIDO") {
            seccion = 2;
            en_cerca = false;
            cerca_vista = false;
            let resto = marca
                .split_once(':')
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
            if !resto.is_empty() {
                reemplazo_lineas.push(resto);
            }
            continue;
        }
        if seccion == 1 {
            buscar_lineas.push(linea.to_string());
        } else if seccion == 2 {
            if cruda.starts_with("```") {
                if en_cerca {
                    en_cerca = false;
                    continue;
                }
                if !cerca_vista && reemplazo_lineas.is_empty() {
                    en_cerca = true;
                    cerca_vista = true;
                    continue;
                }
            }
            if (en_cerca || !cerca_vista) && !cruda.starts_with("```") {
                reemplazo_lineas.push(linea.to_string());
            }
        }
    }
    guardar(
        &ruta,
        &mut buscar_lineas,
        &mut reemplazo_lineas,
        &mut cambios,
    );
    cambios
}

/// Quita los bloques de cambio de la respuesta para mostrarla limpia en el chat.
pub fn quitar_protocolo(texto: &str) -> String {
    let mut limpio = texto.to_string();
    if let Some((inicio, fin)) = rango_json_cambios(&limpio) {
        limpio.replace_range(inicio..fin, "");
    }
    let mut salida = Vec::new();
    let mut dentro = false;
    for linea in limpio.lines() {
        let marca = limpiar_marca(linea);
        let mayus = marca.to_uppercase();
        if es_marca(&mayus, "ARCHIVO") {
            dentro = true;
            continue;
        }
        if dentro {
            if es_marca(&mayus, "FIN") {
                dentro = false;
            }
            continue;
        }
        salida.push(linea);
    }
    salida.join("\n").trim().to_string()
}

/// Comprueba y calcula el resultado de cada cambio antes de pedir permiso.
pub fn preparar(raiz: &Path, cambios: &[CambioArchivo]) -> (Vec<CambioPreparado>, Vec<String>) {
    let mut listos = Vec::new();
    let mut errores = Vec::new();
    for cambio in cambios.iter().take(MAX_CAMBIOS) {
        match preparar_uno(raiz, cambio) {
            Ok(preparado) => listos.push(preparado),
            Err(error) => errores.push(format!("{}: {error}", cambio.ruta)),
        }
    }
    (listos, errores)
}

fn preparar_uno(raiz: &Path, cambio: &CambioArchivo) -> Result<CambioPreparado, String> {
    let ruta = ruta_segura(raiz, &cambio.ruta).ok_or("ruta no permitida")?;
    let relativa = cambio.ruta.trim().trim_matches('`').replace('\\', "/");
    let existe = ruta.is_file();
    let antes = if existe {
        leer_texto(&ruta).map_err(|_| "no se pudo leer el archivo")?
    } else {
        String::new()
    };
    let despues = if cambio.buscar.is_empty() {
        cambio.reemplazar.clone()
    } else {
        if !existe {
            return Err("el archivo no existe; usa BUSCAR vacío para crearlo".into());
        }
        if !antes.contains(&cambio.buscar) {
            return Err("no se encontró el texto de BUSCAR".into());
        }
        antes.replacen(&cambio.buscar, &cambio.reemplazar, 1)
    };
    if cambio.buscar.is_empty() && existe && antes == despues {
        return Err("el contenido es igual al actual".into());
    }
    if !cambio.buscar.is_empty() && antes == despues {
        return Err("el cambio no modifica el archivo".into());
    }
    Ok(CambioPreparado {
        ruta: relativa,
        buscar: cambio.buscar.clone(),
        reemplazar: cambio.reemplazar.clone(),
        nuevo: !existe,
        antes,
        despues,
    })
}

/// Escribe el cambio en disco. Vuelve a comprobar que el texto original siga igual.
pub fn aplicar(raiz: &Path, cambio: &CambioPreparado) -> Result<(), String> {
    let ruta = ruta_segura(raiz, &cambio.ruta).ok_or("ruta no permitida")?;
    let actual = if ruta.is_file() {
        Some(leer_texto(&ruta).map_err(|_| "no se pudo leer el archivo")?)
    } else {
        None
    };
    if actual.as_deref() != (!cambio.nuevo).then_some(cambio.antes.as_str()) {
        return Err("El archivo cambió desde la propuesta.".into());
    }
    let nuevo = if cambio.buscar.is_empty() {
        cambio.reemplazar.clone()
    } else {
        let base = actual
            .as_deref()
            .ok_or("el archivo ya no existe en la carpeta")?;
        if !base.contains(&cambio.buscar) {
            return Err("el archivo cambió y ya no contiene el texto original".into());
        }
        base.replacen(&cambio.buscar, &cambio.reemplazar, 1)
    };
    if let Some(padre) = ruta.parent() {
        std::fs::create_dir_all(padre).map_err(|e| e.to_string())?;
    }
    if cambio.nuevo {
        use std::io::Write;
        std::fs::File::create_new(&ruta)
            .and_then(|mut f| f.write_all(nuevo.as_bytes()))
            .map_err(|e| e.to_string())
    } else {
        std::fs::write(&ruta, nuevo).map_err(|e| e.to_string())
    }
}

/// Texto corto para la vista previa de la tarjeta de cambios.
pub fn vista(texto: &str, maximo: usize) -> String {
    let plano = texto.replace("\r\n", "\n").replace('\n', " ⏎ ");
    let recortado: String = plano.chars().take(maximo).collect();
    if plano.chars().count() > maximo {
        format!("{recortado}…")
    } else {
        recortado
    }
}

/// Instrucciones y contexto para el modelo cuando los archivos están permitidos.
pub fn instrucciones_archivos(raiz: &Path, peticion: &str) -> String {
    let lista = listar_archivos(raiz, 60);
    let mencionados = archivos_mencionados(peticion, &lista);
    let mut contexto = String::new();
    for rel in &mencionados {
        if let Some(ruta) = ruta_segura(raiz, rel) {
            if let Ok(contenido) = leer_texto(&ruta) {
                contexto.push_str(&format!(
                    "\nArchivo actual {rel}:\n{}\n",
                    vista_contenido(&contenido, 1400)
                ));
            }
        }
    }
    format!(
        "Puedes proponer archivos reales dentro de la carpeta de trabajo. Si el usuario pide crear o editar archivos, responde con el formato exacto:\n<<<ARCHIVO: ruta/relativa>>>\n<<<BUSCAR>>>\ntexto exacto actual (vacío si es un archivo nuevo)\n<<<REEMPLAZAR>>>\ncontenido nuevo\n<<<FIN>>>\nUsa solo rutas relativas. No uses rutas absolutas ni salgas de la carpeta. Explica el cambio en una frase antes del bloque.\nArchivos de la carpeta: {}\n{}",
        if lista.is_empty() {
            "(vacía)".to_string()
        } else {
            lista.join(", ")
        },
        contexto
    )
}

fn vista_contenido(texto: &str, maximo: usize) -> String {
    let recortado: String = texto.chars().take(maximo).collect();
    if texto.chars().count() > maximo {
        format!("{recortado}\n...(recortado)")
    } else {
        recortado
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporal(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nexus-archivos-{}-{}-{nombre}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn ruta_segura_rechaza_fuera_de_la_carpeta() {
        let raiz = temporal("rutas");
        assert!(ruta_segura(&raiz, "../secreto.txt").is_none());
        assert!(ruta_segura(&raiz, "C:/Windows/x.txt").is_none());
        assert!(ruta_segura(&raiz, "/etc/passwd").is_none());
        assert!(ruta_segura(&raiz, "target/debug/x.txt").is_none());
        assert!(ruta_segura(&raiz, ".git/config").is_none());
        assert!(ruta_segura(&raiz, "sub/carpeta/web/index.html").is_some());
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn parsea_bloques_de_archivo() {
        let texto = "Voy a crear la página.\n<<<ARCHIVO: web/index.html>>>\n<<<BUSCAR>>>\n<<<REEMPLAZAR>>>\n<!DOCTYPE html>\n<html><body><button>Hola</button></body></html>\n<<<FIN>>>\nListo.";
        let cambios = parsear_cambios(texto);
        assert_eq!(cambios.len(), 1);
        assert_eq!(cambios[0].ruta, "web/index.html");
        assert_eq!(cambios[0].buscar, "");
        assert!(cambios[0].reemplazar.contains("<button>Hola</button>"));
        let limpio = quitar_protocolo(texto);
        assert_eq!(limpio, "Voy a crear la página.\nListo.");
    }

    #[test]
    fn parsea_bloques_de_reemplazo_y_json() {
        let texto = "Cambio título.\n<<<ARCHIVO: web/index.html>>>\n<<<BUSCAR>>>\n<title>Viejo</title>\n<<<REEMPLAZAR>>>\n<title>Nuevo</title>\n<<<FIN>>>";
        let cambios = parsear_cambios(texto);
        assert_eq!(cambios.len(), 1);
        assert_eq!(cambios[0].buscar, "<title>Viejo</title>");
        assert_eq!(cambios[0].reemplazar, "<title>Nuevo</title>");
        let json = r#"{"cambios":[{"ruta":"a.txt","buscar":"","reemplazar":"hola"}]}"#;
        let cambios = parsear_cambios(json);
        assert_eq!(cambios.len(), 1);
        assert_eq!(cambios[0].ruta, "a.txt");
        assert_eq!(quitar_protocolo(json), "");
    }

    #[test]
    fn prepara_y_aplica_crear_y_editar() {
        let raiz = temporal("aplicar");
        let (listos, errores) = preparar(
            &raiz,
            &[CambioArchivo {
                ruta: "web/index.html".into(),
                buscar: String::new(),
                reemplazar: "<h1>Hola</h1>\n".into(),
            }],
        );
        assert!(errores.is_empty());
        assert_eq!(listos.len(), 1);
        assert!(listos[0].nuevo);
        aplicar(&raiz, &listos[0]).unwrap();
        assert_eq!(
            std::fs::read_to_string(raiz.join("web/index.html")).unwrap(),
            "<h1>Hola</h1>\n"
        );

        let (listos, errores) = preparar(
            &raiz,
            &[CambioArchivo {
                ruta: "web/index.html".into(),
                buscar: "<h1>Hola</h1>".into(),
                reemplazar: "<h1>Adiós</h1>".into(),
            }],
        );
        assert!(errores.is_empty());
        assert!(!listos[0].nuevo);
        aplicar(&raiz, &listos[0]).unwrap();
        assert_eq!(
            std::fs::read_to_string(raiz.join("web/index.html")).unwrap(),
            "<h1>Adiós</h1>\n"
        );

        let (listos, errores) = preparar(
            &raiz,
            &[CambioArchivo {
                ruta: "web/index.html".into(),
                buscar: "no existe".into(),
                reemplazar: "x".into(),
            }],
        );
        assert!(listos.is_empty());
        assert_eq!(errores.len(), 1);
        let _ = std::fs::remove_dir_all(&raiz);
    }

    #[test]
    fn instrucciones_incluyen_el_formato_y_el_archivo_mencionado() {
        let raiz = temporal("instrucciones");
        std::fs::create_dir_all(raiz.join("web")).unwrap();
        std::fs::write(raiz.join("web/index.html"), "<h1>Viejo</h1>").unwrap();
        let texto = instrucciones_archivos(&raiz, "cambia web/index.html");
        assert!(texto.contains("<<<ARCHIVO: ruta/relativa>>>"));
        assert!(texto.contains("Archivo actual web/index.html"));
        assert!(texto.contains("<h1>Viejo</h1>"));
        let _ = std::fs::remove_dir_all(&raiz);
    }
}
