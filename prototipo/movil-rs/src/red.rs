//! Dirección privada de Tailscale de esta Mac.

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

/// DNS interno de Tailscale. «Conectar» un socket UDP solo consulta la tabla de rutas: no envía nada.
const DNS_TAILSCALE: &str = "100.100.100.100:53";
const INTERNET: &str = "1.1.1.1:53";

fn salida_hacia(destino: &str) -> Option<Ipv4Addr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect(destino).ok()?;
    match s.local_addr().ok()? { SocketAddr::V4(d) => Some(*d.ip()), SocketAddr::V6(_) => None }
}

/// Tailscale reparte direcciones de 100.64.0.0/10.
pub fn es_de_tailscale(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    a == 100 && (64..128).contains(&b)
}

fn elegir(tailscale: Option<Ipv4Addr>, internet: Option<Ipv4Addr>) -> Option<Ipv4Addr> {
    // Algunas operadoras usan el mismo rango. Si es también la salida a internet no es el túnel privado
    // (o hay un nodo de salida activo): ante la duda la puerta queda cerrada.
    tailscale.filter(|ip| es_de_tailscale(*ip) && internet != Some(*ip))
}

pub fn direccion_tailscale() -> Option<Ipv4Addr> { elegir(salida_hacia(DNS_TAILSCALE), salida_hacia(INTERNET)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_acepta_el_tunel_privado() {
        let ip = |s: &str| Some(s.parse::<Ipv4Addr>().unwrap());
        assert_eq!(elegir(ip("100.111.187.113"), ip("192.168.1.9")), ip("100.111.187.113"));
        assert_eq!(elegir(ip("100.111.187.113"), None), ip("100.111.187.113"));
        assert_eq!(elegir(ip("192.168.1.9"), ip("192.168.1.9")), None);
        assert_eq!(elegir(ip("100.70.0.1"), ip("100.70.0.1")), None);
        assert_eq!(elegir(ip("100.128.0.1"), None), None);
        assert_eq!(elegir(None, ip("192.168.1.9")), None);
    }
}
