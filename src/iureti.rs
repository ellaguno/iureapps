//! ¿Corre la sonda iureTI en este equipo? Para poner en su ficha la liga a su interfaz web.
//!
//! El paquete `.deb` (o `install.sh`) deja el servicio `iureti-discovery` con sus ajustes en
//! `/etc/default/iureti-discovery` (`IURETI_HOST`, `IURETI_PORT`; por omisión
//! `127.0.0.1:8765`). La imagen de Docker usa `--network host` y el mismo puerto.

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;

const CONF: &str = "/etc/default/iureti-discovery";
const BIN: &str = "/usr/bin/iureti-discovery";
const PORT: u16 = 8765;

/// La sonda en este equipo.
#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    /// Interfaz web, vista desde este equipo.
    pub url: String,
    /// El paquete está instalado (si no, sólo se encontró algo escuchando en su puerto).
    pub installed: bool,
    /// La interfaz responde.
    pub running: bool,
}

/// Valor de `KEY=valor` en un archivo de entorno, sin comentarios ni comillas (gana el último).
fn conf_value(text: &str, key: &str) -> Option<String> {
    text.lines()
        .rev()
        .filter_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='))
        .map(|v| {
            let v = v.split_whitespace().next().unwrap_or("");
            v.trim_matches(|c| c == '"' || c == '\'').to_string()
        })
        .find(|v| !v.is_empty())
}

/// Host y puerto de la interfaz según los ajustes; escuchar en todas las interfaces se ve
/// desde este equipo como `127.0.0.1`.
fn address(conf: &str) -> (String, u16) {
    let host = match conf_value(conf, "IURETI_HOST").as_deref() {
        None | Some("0.0.0.0") | Some("::") | Some("[::]") => "127.0.0.1".to_string(),
        Some(h) => h.to_string(),
    };
    let port = conf_value(conf, "IURETI_PORT")
        .and_then(|p| p.parse().ok())
        .unwrap_or(PORT);
    (host, port)
}

fn url(host: &str, port: u16) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("http://[{host}]:{port}/")
    } else {
        format!("http://{host}:{port}/")
    }
}

fn responds(host: &str, port: u16) -> bool {
    let addrs: Vec<SocketAddr> = match (host, port).to_socket_addrs() {
        Ok(a) => a.collect(),
        Err(_) => return false,
    };
    addrs
        .iter()
        .any(|a| TcpStream::connect_timeout(a, Duration::from_millis(400)).is_ok())
}

/// La sonda de este equipo, si está instalada o algo responde en su puerto. Bloquea hasta
/// medio segundo: llamarla fuera del hilo de dibujo.
pub fn detect() -> Option<Local> {
    let conf = std::fs::read_to_string(CONF).ok();
    let installed = conf.is_some() || Path::new(BIN).exists();
    let (host, port) = address(conf.as_deref().unwrap_or(""));
    let running = responds(&host, port);
    (installed || running).then(|| Local {
        url: url(&host, port),
        installed,
        running,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_host_y_puerto() {
        assert_eq!(address(""), ("127.0.0.1".into(), 8765));
        let conf = "#IURETI_HOST=10.0.0.1\nIURETI_HOST=\"0.0.0.0\"\n IURETI_PORT=9000 # otro\n";
        assert_eq!(address(conf), ("127.0.0.1".into(), 9000));
        assert_eq!(
            address("IURETI_HOST=192.168.1.5"),
            ("192.168.1.5".into(), 8765)
        );
        assert_eq!(url("::1", 8765), "http://[::1]:8765/");
    }
}
