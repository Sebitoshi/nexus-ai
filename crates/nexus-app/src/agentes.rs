//! Agentes conectados: cada equipo con modelo (o este PC) recibe una parte del
//! trabajo de pensamiento cuando llega una pregunta desde el chat o la extensión.
//!
//! La configuración se guarda en `agentes.json` junto a `nexus.db`. Las consultas
//! a agentes remotos usan el mismo protocolo TLS de `red.cjs` que la conexión
//! manual: huella/clave propias o el permiso de emparejamiento ya guardado.

use std::{
    io::{BufRead, BufReader, Write},
    net::Ipv4Addr,
    path::Path,
    sync::mpsc,
    time::{Duration, Instant},
};

use nexus_platform::OpcionesRed;

/// Agente guardado por el usuario. `clave` vacía = emparejamiento con token local.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgenteConfig {
    pub nombre: String,
    pub host: String,
    pub huella: String,
    pub clave: String,
}

/// Una tarea repartida a un agente: parte del pensamiento de la pregunta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrabajoAgente {
    pub rol: &'static str,
    pub instruccion: String,
}

/// Última tarea registrada de un agente, para el apartado de dispositivos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TareaAgente {
    pub agente: String,
    pub descripcion: String,
    pub estado: &'static str,
    pub resultado: String,
}

/// Lee la configuración de agentes. Ignora entradas con IP no privada.
pub fn parsear_config(texto: &str) -> Vec<AgenteConfig> {
    let Ok(datos) = serde_json::from_str::<serde_json::Value>(texto) else {
        return Vec::new();
    };
    let Some(lista) = datos.as_array() else {
        return Vec::new();
    };
    let mut salida: Vec<AgenteConfig> = Vec::new();
    for item in lista {
        let host = item["host"].as_str().unwrap_or_default().trim();
        let Ok(ip) = host.parse::<Ipv4Addr>() else {
            continue;
        };
        if !ip.is_private() || salida.iter().any(|a| a.host == host) {
            continue;
        }
        let nombre = item["nombre"].as_str().unwrap_or("Equipo").trim();
        salida.push(AgenteConfig {
            nombre: if nombre.is_empty() {
                "Equipo".into()
            } else {
                nombre.chars().take(80).collect()
            },
            host: host.to_owned(),
            huella: item["huella"].as_str().unwrap_or_default().to_owned(),
            clave: item["clave"].as_str().unwrap_or_default().to_owned(),
        });
    }
    salida
}

/// Serializa la configuración de agentes como JSON legible.
pub fn serializar_config(configs: &[AgenteConfig]) -> String {
    let lista: Vec<serde_json::Value> = configs
        .iter()
        .map(|a| {
            serde_json::json!({
                "nombre": a.nombre,
                "host": a.host,
                "huella": a.huella,
                "clave": a.clave,
            })
        })
        .collect();
    serde_json::Value::Array(lista).to_string()
}

pub fn cargar(ruta: &Path) -> Vec<AgenteConfig> {
    std::fs::read_to_string(ruta)
        .map(|t| parsear_config(&t))
        .unwrap_or_default()
}

pub fn guardar(ruta: &Path, configs: &[AgenteConfig]) -> std::io::Result<()> {
    if let Some(padre) = ruta.parent() {
        std::fs::create_dir_all(padre)?;
    }
    std::fs::write(ruta, serializar_config(configs))
}

/// Agrega un agente o reemplaza el existente con la misma IP.
pub fn agrupar(configs: &mut Vec<AgenteConfig>, nueva: AgenteConfig) {
    if let Some(actual) = configs.iter_mut().find(|a| a.host == nueva.host) {
        *actual = nueva;
    } else {
        configs.push(nueva);
    }
}

/// Quita un agente por su IP. Devuelve `true` si existía.
pub fn quitar(configs: &mut Vec<AgenteConfig>, id: &str) -> bool {
    let antes = configs.len();
    configs.retain(|a| a.host != id);
    configs.len() != antes
}

/// Reparte la pregunta en una parte de pensamiento para cada agente conectado.
pub fn repartir(pregunta: &str, nombres: &[String]) -> Vec<TrabajoAgente> {
    let q: String = pregunta.trim().chars().take(1800).collect();
    nombres
        .iter()
        .enumerate()
        .map(|(i, _)| {
            if nombres.len() == 1 {
                return TrabajoAgente {
                    rol: "Responde",
                    instruccion: format!(
                        "Responde en español, breve y directamente a esta pregunta:\n{q}"
                    ),
                };
            }
            let (rol, encargo) = match i {
                0 => (
                    "Coordina y responde",
                    "Da la respuesta principal, breve y directa, a esta pregunta:",
                ),
                1 => (
                    "Analiza y propone pasos",
                    "Explica en pocas líneas los pasos o ideas clave para resolver esta pregunta (sin repetir la respuesta completa):",
                ),
                2 => (
                    "Revisa y mejora",
                    "Señala riesgos, errores frecuentes o mejoras útiles para responder esta pregunta:",
                ),
                _ => (
                    "Aporta un ejemplo",
                    "Aporta un ejemplo breve o un dato práctico relacionado con esta pregunta:",
                ),
            };
            TrabajoAgente {
                rol,
                instruccion: format!("{encargo}\n{q}\nResponde solo con tu aporte, en español."),
            }
        })
        .collect()
}

/// Combina varias respuestas de agentes en un solo texto para la extensión.
pub fn unir_respuestas(pregunta: &str, respuestas: &[(String, String, String)]) -> String {
    if respuestas.is_empty() {
        return String::new();
    }
    if respuestas.len() == 1 {
        return respuestas[0].2.clone();
    }
    let mut texto = format!("Pregunta: {pregunta}\n");
    for (nombre, rol, respuesta) in respuestas {
        texto.push_str(&format!(
            "\nAgente {nombre} ({rol}):\n{}\n",
            respuesta.trim()
        ));
    }
    texto.trim_end().to_owned()
}

/// Consulta a un agente remoto una sola vez y devuelve su texto.
///
/// Usa el mismo proceso `red.cjs` del chat: primero espera `READY|` y luego envía
/// la pregunta como JSON. La huella y la clave (si existen) se verifican allí.
pub fn consultar(
    agente: &AgenteConfig,
    instruccion: &str,
    timeout: Duration,
) -> Result<String, String> {
    let ip: Ipv4Addr = agente
        .host
        .parse()
        .map_err(|_| "La IP del agente no es válida.".to_string())?;
    if !ip.is_private() {
        return Err("El agente debe estar en la red privada.".into());
    }
    let opciones = OpcionesRed {
        remoto: Some(ip),
        clave: agente.clave.clone(),
        huella: agente.huella.clone(),
        agente_auto: true,
        modelo: None,
        cpu: 0,
        ram_mb: 0,
        web: false,
        pares: String::new(),
        pagina: "",
    };
    let mut hijo = nexus_platform::plataforma_actual()
        .iniciar_red(opciones)
        .map_err(|e| format!("No se pudo iniciar el agente: {e}"))?;
    let resultado = consultar_hijo(&mut hijo, instruccion, timeout);
    let _ = hijo.kill();
    let _ = hijo.wait();
    resultado.map_err(|e| limpiar_error(&e))
}

fn limpiar_error(texto: &str) -> String {
    let limpio = texto.trim();
    if let Some(resto) =
        limpio.strip_prefix("No se pudo conectar. Comprueba que el nodo aloja un modelo. ")
    {
        return resto.to_string();
    }
    if limpio == "No se pudo conectar. Comprueba que el nodo aloja un modelo." {
        return "El equipo no responde como anfitrión de IA en el puerto 47802.".into();
    }
    limpio.chars().take(240).collect()
}

fn consultar_hijo(
    hijo: &mut std::process::Child,
    instruccion: &str,
    timeout: Duration,
) -> Result<String, String> {
    let stdout = hijo
        .stdout
        .take()
        .ok_or_else(|| "El agente no abrió la salida.".to_string())?;
    let mut stdin = hijo
        .stdin
        .take()
        .ok_or_else(|| "El agente no abrió la entrada.".to_string())?;
    let (tx, rx) = mpsc::channel::<Result<String, String>>();
    std::thread::spawn(move || {
        let mut lector = BufReader::new(stdout);
        let mut linea = String::new();
        loop {
            linea.clear();
            match lector.read_line(&mut linea) {
                Ok(0) => {
                    let _ = tx.send(Err("El agente cerró la conexión.".into()));
                    break;
                }
                Ok(_) => {
                    if tx.send(Ok(linea.trim_end().to_string())).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    let _ = tx.send(Err(e.to_string()));
                    break;
                }
            }
        }
    });
    stdin
        .write_all(b"\n\0")
        .and_then(|_| stdin.flush())
        .map_err(|e| format!("No se pudo iniciar el agente: {e}"))?;
    let espera = timeout.clamp(Duration::from_secs(5), Duration::from_secs(20));
    let limite = Instant::now() + espera;
    loop {
        let restante = limite.saturating_duration_since(Instant::now());
        if restante.is_zero() {
            return Err("Tiempo agotado al conectar con el agente.".into());
        }
        match rx.recv_timeout(restante) {
            Ok(Ok(linea)) if linea.starts_with("READY|") => break,
            Ok(Ok(linea)) if linea.is_empty() || linea.starts_with("PAIR|") => continue,
            Ok(Ok(linea)) => return Err(linea),
            Ok(Err(error)) => return Err(error),
            Err(_) => return Err("Tiempo agotado al conectar con el agente.".into()),
        }
    }
    let comando = serde_json::json!({"q": instruccion, "history": [], "context": ""});
    stdin
        .write_all(comando.to_string().as_bytes())
        .and_then(|_| stdin.write_all(b"\0"))
        .and_then(|_| stdin.flush())
        .map_err(|e| format!("No se pudo enviar la tarea al agente: {e}"))?;
    let limite = Instant::now() + timeout;
    loop {
        let restante = limite.saturating_duration_since(Instant::now());
        if restante.is_zero() {
            return Err("Tiempo agotado esperando la respuesta del agente.".into());
        }
        match rx.recv_timeout(restante) {
            Ok(Ok(linea)) => {
                let Ok(datos) = serde_json::from_str::<serde_json::Value>(&linea) else {
                    continue;
                };
                if let Some(texto) = datos["text"].as_str() {
                    if !texto.trim().is_empty() {
                        return Ok(texto.trim().to_owned());
                    }
                }
                if let Some(error) = datos["error"].as_str() {
                    return Err(error.to_owned());
                }
                return Err("El agente no devolvió texto.".into());
            }
            Ok(Err(error)) => return Err(error),
            Err(_) => return Err("Tiempo agotado esperando la respuesta del agente.".into()),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn config_ida_y_vuelta_filtra_ips_publicas() {
        let cfg = vec![AgenteConfig {
            nombre: "Sebitas".into(),
            host: "192.168.18.151".into(),
            huella: "AA".repeat(32),
            clave: "TaKnFBnigZVmCw2QIESjaFBC".into(),
        }];
        let texto = serializar_config(&cfg);
        assert_eq!(parsear_config(&texto), cfg);
        let con_publica =
            r#"[{"nombre":"Web","host":"8.8.8.8"},{"nombre":"Cel","host":"192.168.1.9"}]"#;
        let lista = parsear_config(con_publica);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].host, "192.168.1.9");
    }

    #[test]
    fn agrupar_reemplaza_por_ip_y_quitar_elimina() {
        let mut lista = Vec::new();
        agrupar(
            &mut lista,
            AgenteConfig {
                nombre: "A".into(),
                host: "192.168.1.2".into(),
                huella: String::new(),
                clave: String::new(),
            },
        );
        agrupar(
            &mut lista,
            AgenteConfig {
                nombre: "B".into(),
                host: "192.168.1.2".into(),
                huella: "x".into(),
                clave: "y".into(),
            },
        );
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].nombre, "B");
        assert!(quitar(&mut lista, "192.168.1.2"));
        assert!(lista.is_empty());
    }

    #[test]
    fn reparto_da_un_rol_a_cada_agente() {
        let nombres = vec!["PC".to_string(), "Cel".to_string()];
        let trabajos = repartir("¿Cómo hago una página web?", &nombres);
        assert_eq!(trabajos.len(), 2);
        assert_ne!(trabajos[0].rol, trabajos[1].rol);
        assert!(trabajos[0].instruccion.contains("página web"));
        assert!(trabajos[1].instruccion.contains("pasos"));
        let unico = repartir("Hola", &["PC".to_string()]);
        assert_eq!(unico.len(), 1);
        assert!(unico[0].instruccion.contains("Hola"));
        assert!(repartir("Hola", &[]).is_empty());
    }

    #[test]
    fn unir_respuestas_respeta_el_orden() {
        let una = vec![("Cel".into(), "Responde".into(), "Hola".into())];
        assert_eq!(unir_respuestas("P", &una), "Hola");
        let dos = vec![
            ("PC".into(), "Coordina y responde".into(), "A".into()),
            ("Cel".into(), "Analiza y propone pasos".into(), "B".into()),
        ];
        let texto = unir_respuestas("P", &dos);
        assert!(texto.contains("Agente PC (Coordina y responde):\nA"));
        assert!(texto.contains("Agente Cel (Analiza y propone pasos):\nB"));
    }
}
