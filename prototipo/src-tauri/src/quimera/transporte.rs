use reqwest::{Client, Url, redirect::Policy};
use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::OnceLock,
    time::Duration,
};

pub(super) const URL_LOCAL: &str = "http://127.0.0.1:8080";

static CLIENTE_REMOTO: OnceLock<Client> = OnceLock::new();
static CLIENTE_LOCAL_IP: OnceLock<Client> = OnceLock::new();
static CLIENTE_LOCAL_HOST: OnceLock<Client> = OnceLock::new();

#[derive(Clone)]
pub(super) struct Destino {
    base: Url,
    local: bool,
}

impl Destino {
    pub(super) fn leer(valor: &str) -> Result<Self, String> {
        let base = Url::parse(valor.trim()).map_err(|_| "La URL del servidor no es válida")?;
        if !base.username().is_empty() || base.password().is_some() {
            return Err("La URL del servidor no admite credenciales".into());
        }
        if base.query().is_some() || base.fragment().is_some() {
            return Err("La URL del servidor no admite parámetros ni fragmentos".into());
        }

        let host = base
            .host_str()
            .ok_or("La URL del servidor requiere un host")?;
        let local = host == "localhost"
            || host
                .trim_matches(['[', ']'])
                .parse::<IpAddr>()
                .is_ok_and(|ip| ip.is_loopback());
        match base.scheme() {
            "https" => {}
            "http" if local => {}
            "http" => return Err("Un servidor remoto de Quimera requiere HTTPS".into()),
            _ => return Err("La URL del servidor debe usar HTTP o HTTPS".into()),
        }
        Ok(Self { base, local })
    }

    pub(super) fn usa_servidor_embebido(&self) -> bool {
        self.base.as_str().trim_end_matches('/') == URL_LOCAL
    }

    pub(super) fn endpoint(&self, ruta: &str) -> String {
        format!("{}{}", self.base.as_str().trim_end_matches('/'), ruta)
    }

    pub(super) fn cliente(&self) -> Result<Client, reqwest::Error> {
        let slot = if !self.local {
            &CLIENTE_REMOTO
        } else if self.base.host_str() == Some("localhost") {
            &CLIENTE_LOCAL_HOST
        } else {
            &CLIENTE_LOCAL_IP
        };
        if let Some(cliente) = slot.get() {
            return Ok(cliente.clone());
        }
        let mut builder = Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(Policy::none());
        if self.local {
            builder = builder.no_proxy();
        }
        if self.base.host_str() == Some("localhost") {
            builder = builder.resolve_to_addrs(
                "localhost",
                &[
                    SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 0),
                    SocketAddr::new(Ipv6Addr::LOCALHOST.into(), 0),
                ],
            );
        }
        let cliente = builder.build()?;
        let _ = slot.set(cliente.clone());
        Ok(cliente)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };

    #[test]
    fn exige_https_fuera_de_loopback() {
        for base in [
            "http://localhost:8080",
            URL_LOCAL,
            "http://[::1]:8080",
            "https://quimera.example",
        ] {
            assert!(Destino::leer(base).is_ok(), "{base}");
        }
        for base in [
            "http://quimera.example",
            "http://192.168.0.2",
            "http://localhost.example",
            "file:///tmp/test",
        ] {
            assert!(Destino::leer(base).is_err(), "{base}");
        }
    }

    #[test]
    fn rechaza_credenciales_y_conserva_el_prefijo_de_ruta() {
        for base in [
            "https://usuario:clave@quimera.example",
            "https://quimera.example/?x=1",
            "https://quimera.example/#x",
        ] {
            assert!(Destino::leer(base).is_err(), "{base}");
        }
        let destino = Destino::leer("https://quimera.example/api/").unwrap();
        assert_eq!(
            destino.endpoint("/sesiones"),
            "https://quimera.example/api/sesiones"
        );
        assert!(
            Destino::leer(" http://127.0.0.1:8080/ ")
                .unwrap()
                .usa_servidor_embebido()
        );
        assert!(!destino.usa_servidor_embebido());
    }

    #[tokio::test]
    async fn devuelve_una_redireccion_sin_seguirla() {
        let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = escucha.local_addr().unwrap().port();
        let destino = Destino::leer(&format!("http://localhost:{puerto}")).unwrap();
        let servidor = thread::spawn(move || {
            let (mut socket, _) = escucha.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut lector = BufReader::new(&socket);
            loop {
                let mut linea = String::new();
                if lector.read_line(&mut linea).unwrap() == 0 || linea == "\r\n" {
                    break;
                }
            }
            socket.write_all(b"HTTP/1.1 307 Temporary Redirect\r\nLocation: /otra\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        });
        let respuesta = destino
            .cliente()
            .unwrap()
            .get(destino.endpoint("/sesiones"))
            .bearer_auth("token-de-prueba")
            .send()
            .await
            .unwrap();
        assert_eq!(respuesta.status(), reqwest::StatusCode::TEMPORARY_REDIRECT);
        servidor.join().unwrap();
    }
}
