//! Cliente HTTP seguro y exclusivo para la biblioteca (solo dominios permitidos, tamaño máximo y plazo).
use fiber_rs::biblioteca::cache::ValidadoresCatalogo;
use reqwest::{header, redirect::Policy, Client, Url};
use std::{sync::OnceLock, time::Duration};

pub const URL_COMPONENTS_AITMPL: &str = "https://www.aitmpl.com/components.json";
pub const URL_TRENDING_AITMPL: &str = "https://www.aitmpl.com/trending-data.json";
pub const URL_COMPANIES_AITMPL: &str = "https://www.aitmpl.com/companies.json";
pub const BASE_RAW_CLAUDE_TEMPLATES: &str = "https://raw.githubusercontent.com/davila7/claude-code-templates/main/";
pub const BASE_RAW_CLAUDE_TEMPLATES_COMMIT: &str = "https://raw.githubusercontent.com/davila7/claude-code-templates/";
pub const URL_COMMIT_CLAUDE_TEMPLATES: &str = "https://api.github.com/repos/davila7/claude-code-templates/commits/main";
pub const URL_GITHUB_SEARCH: &str = "https://api.github.com/search/repositories";

#[derive(Debug, Clone, Copy)]
pub struct PoliticaRed {
    pub hosts_permitidos: &'static [&'static str],
    pub max_redirecciones: usize,
    pub max_bytes: usize,
    pub plazo: Duration,
    pub accept: &'static str,
}

pub const POLITICA_AITMPL: PoliticaRed = PoliticaRed {
    hosts_permitidos: &["www.aitmpl.com", "aitmpl.com"],
    max_redirecciones: 3,
    max_bytes: 10 * 1024 * 1024,
    plazo: Duration::from_secs(20),
    accept: "application/json",
};

pub const POLITICA_AITMPL_DATOS: PoliticaRed = PoliticaRed {
    hosts_permitidos: &["www.aitmpl.com", "aitmpl.com"],
    max_redirecciones: 3,
    max_bytes: 4 * 1024 * 1024,
    plazo: Duration::from_secs(15),
    accept: "application/json",
};

pub const POLITICA_RAW_GITHUB: PoliticaRed = PoliticaRed {
    hosts_permitidos: &["raw.githubusercontent.com"],
    max_redirecciones: 0,
    max_bytes: 512 * 1024,
    plazo: Duration::from_secs(12),
    accept: "text/plain",
};

pub const POLITICA_RAW_INSTALACION: PoliticaRed = PoliticaRed {
    hosts_permitidos: &["raw.githubusercontent.com"],
    max_redirecciones: 0,
    max_bytes: fiber_rs::biblioteca::instalacion::MAX_BYTES_ARCHIVO,
    plazo: Duration::from_secs(12),
    accept: "text/plain",
};

static CLIENTE_HTTP: OnceLock<Client> = OnceLock::new();

fn cliente_http(plazo: Duration, permitir_http_local: bool) -> Result<Client, String> {
    if !permitir_http_local {
        if let Some(existente) = CLIENTE_HTTP.get() {
            return Ok(existente.clone());
        }
        let construido = Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .redirect(Policy::none())
            .user_agent("Quimera-Biblioteca/0.1")
            .build()
            .map_err(|_| "BIBLIOTECA_RED: no se pudo iniciar el cliente HTTP".to_string())?;
        return Ok(CLIENTE_HTTP.get_or_init(|| construido).clone());
    }
    Client::builder()
        .connect_timeout(Duration::from_secs(8).min(plazo))
        .timeout(plazo)
        .redirect(Policy::none())
        .user_agent("Quimera-Biblioteca/0.1")
        .no_proxy()
        .build()
        .map_err(|_| "BIBLIOTECA_RED: no se pudo iniciar el cliente HTTP".to_string())
}

pub const POLITICA_API_GITHUB: PoliticaRed = PoliticaRed {
    hosts_permitidos: &["api.github.com"],
    max_redirecciones: 0,
    max_bytes: 1024 * 1024,
    plazo: Duration::from_secs(12),
    accept: "application/vnd.github+json",
};

#[derive(Debug, Clone)]
pub struct RespuestaHttp {
    pub estado: u16,
    pub url_final: String,
    pub cuerpo: Vec<u8>,
    pub validadores: ValidadoresCatalogo,
    pub retry_after: Option<String>,
    pub rate_limit_remaining: Option<String>,
    pub rate_limit_reset: Option<String>,
}

pub fn validar_url(
    url: &Url,
    hosts_permitidos: &[&str],
    permitir_http_local: bool,
) -> Result<(), String> {
    let host = url
        .host_str()
        .ok_or("BIBLIOTECA_RED: la dirección no tiene dominio")?;
    let local = host == "127.0.0.1" || host.eq_ignore_ascii_case("localhost");
    match url.scheme() {
        "https" => {
            if url.port().is_some_and(|p| p != 443) {
                return Err("BIBLIOTECA_RED: solo se permite el puerto HTTPS estándar".into());
            }
        }
        "http" if permitir_http_local && local => {}
        _ => return Err("BIBLIOTECA_RED: solo se permiten direcciones HTTPS".into()),
    }
    if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
        return Err("BIBLIOTECA_RED: la dirección contiene credenciales o fragmento".into());
    }
    if !hosts_permitidos.iter().any(|h| host.eq_ignore_ascii_case(h)) {
        return Err("BIBLIOTECA_REDIRECCION: dominio fuera de la lista permitida".into());
    }
    Ok(())
}

pub fn url_archivo_repo(ruta_repo: &str) -> Result<String, String> {
    let limpia = fiber_rs::biblioteca::esquema::validar_ruta_relativa(ruta_repo)?;
    if !limpia.starts_with("cli-tool/components/") {
        return Err("BIBLIOTECA_ARCHIVO: ruta fuera de cli-tool/components/".into());
    }
    Ok(format!("{BASE_RAW_CLAUDE_TEMPLATES}{limpia}"))
}

pub fn url_archivo_repo_en_commit(commit_sha: &str, ruta_repo: &str) -> Result<String, String> {
    let sha = fiber_rs::biblioteca::instalacion::validar_commit_sha(commit_sha)?;
    let limpia = fiber_rs::biblioteca::esquema::validar_ruta_relativa(ruta_repo)?;
    if !limpia.starts_with("cli-tool/components/") {
        return Err("BIBLIOTECA_ARCHIVO: ruta fuera de cli-tool/components/".into());
    }
    Ok(format!("{BASE_RAW_CLAUDE_TEMPLATES_COMMIT}{sha}/{limpia}"))
}

pub async fn descargar_url(url_texto: &str, politica: PoliticaRed) -> Result<RespuestaHttp, String> {
    descargar_con_opciones(url_texto, politica, false, None, false).await
}

#[cfg(test)]
pub(super) async fn descargar_url_prueba(
    url_texto: &str,
    politica: PoliticaRed,
) -> Result<RespuestaHttp, String> {
    descargar_con_opciones(url_texto, politica, true, None, false).await
}

pub async fn descargar_catalogo(
    respaldo: Option<(&str, &ValidadoresCatalogo)>,
    forzar: bool,
) -> Result<RespuestaHttp, String> {
    descargar_con_opciones(URL_COMPONENTS_AITMPL, POLITICA_AITMPL, false, respaldo, forzar).await
}

fn peticion_catalogo(
    cliente: &Client,
    url: &Url,
    politica: PoliticaRed,
    respaldo: Option<(&str, &ValidadoresCatalogo)>,
    forzar: bool,
) -> (reqwest::RequestBuilder, bool) {
    let peticion = cliente.get(url.clone()).timeout(politica.plazo).header(header::ACCEPT, politica.accept);
    if forzar {
        return (peticion.header(header::CACHE_CONTROL, "no-cache"), false);
    }
    if let Some((_, validadores)) = respaldo.filter(|(fuente, _)| *fuente == url.as_str()) {
        for (clave, valor) in [(header::IF_NONE_MATCH, &validadores.etag),
            (header::IF_MODIFIED_SINCE, &validadores.last_modified)] {
            if let Some(valor) = valor.as_deref().and_then(|v| header::HeaderValue::from_str(v).ok()) {
                return (peticion.header(clave, valor), true);
            }
        }
    }
    (peticion, false)
}

fn sin_cuerpo(estado: u16, condicional: bool) -> Result<bool, String> {
    if estado == 304 && !condicional {
        return Err("BIBLIOTECA_RED: respuesta 304 sin una solicitud condicional".into());
    }
    Ok(estado == 304)
}

async fn descargar_con_opciones(
    url_texto: &str,
    politica: PoliticaRed,
    permitir_http_local: bool,
    respaldo: Option<(&str, &ValidadoresCatalogo)>,
    forzar: bool,
) -> Result<RespuestaHttp, String> {
    let mut actual = Url::parse(url_texto)
        .map_err(|_| "BIBLIOTECA_RED: dirección de consulta inválida".to_string())?;
    validar_url(&actual, politica.hosts_permitidos, permitir_http_local)?;

    let cliente = cliente_http(politica.plazo, permitir_http_local)?;

    let tarea = async {
        let mut saltos = 0usize;
        loop {
            let (peticion, condicional) = peticion_catalogo(&cliente, &actual, politica, respaldo, forzar);
            let mut respuesta = peticion.send()
                .await
                .map_err(|e| {
                    if e.is_timeout() {
                        "BIBLIOTECA_PLAZO: se agotó el tiempo de espera al consultar el catálogo"
                            .to_string()
                    } else {
                        "BIBLIOTECA_RED: no se pudo conectar con el servidor remoto".to_string()
                    }
                })?;

            let no_modificado = sin_cuerpo(respuesta.status().as_u16(), condicional)?;
            if respuesta.status().is_redirection() && !no_modificado {
                if saltos >= politica.max_redirecciones {
                    return Err("BIBLIOTECA_REDIRECCION: demasiadas redirecciones".into());
                }
                let destino = respuesta
                    .headers()
                    .get(header::LOCATION)
                    .and_then(|v| v.to_str().ok())
                    .ok_or("BIBLIOTECA_REDIRECCION: redirección sin destino")?;
                let siguiente = actual
                    .join(destino)
                    .map_err(|_| "BIBLIOTECA_REDIRECCION: destino de redirección inválido".to_string())?;
                validar_url(&siguiente, politica.hosts_permitidos, permitir_http_local)?;
                actual = siguiente;
                saltos += 1;
                continue;
            }

            if !no_modificado && respuesta
                .content_length()
                .is_some_and(|n| n > politica.max_bytes as u64)
            {
                return Err("BIBLIOTECA_TAMANO: la respuesta supera el tamaño máximo permitido".into());
            }

            let estado = respuesta.status().as_u16();
            let retry_after = respuesta
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let rate_limit_remaining = respuesta
                .headers()
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let rate_limit_reset = respuesta
                .headers()
                .get("x-ratelimit-reset")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);

            let leer_header = |clave| respuesta.headers().get(clave)
                .and_then(|v| v.to_str().ok()).map(str::to_owned);
            let validadores = ValidadoresCatalogo {
                etag: leer_header(header::ETAG),
                last_modified: leer_header(header::LAST_MODIFIED),
            };
            let mut cuerpo = Vec::new();
            while !no_modificado {
                let Some(trozo) = respuesta
                .chunk()
                .await
                .map_err(|_| "BIBLIOTECA_RED: se interrumpió la lectura de la respuesta".to_string())?
                else { break; };
                if cuerpo.len().saturating_add(trozo.len()) > politica.max_bytes {
                    return Err("BIBLIOTECA_TAMANO: la respuesta supera el tamaño máximo permitido".into());
                }
                cuerpo.extend_from_slice(&trozo);
            }

            return Ok(RespuestaHttp {
                estado,
                url_final: actual.to_string(),
                cuerpo,
                validadores,
                retry_after,
                rate_limit_remaining,
                rate_limit_reset,
            });
        }
    };

    tokio::time::timeout(politica.plazo, tarea)
        .await
        .map_err(|_| "BIBLIOTECA_PLAZO: se agotó el tiempo de espera al consultar el catálogo".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };

    fn servir_una_vez(respuesta: Vec<u8>, demora: Duration) -> (u16, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = listener.local_addr().unwrap().port();
        let hilo = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let mut lector = BufReader::new(&stream);
                loop {
                    let mut linea = String::new();
                    if lector.read_line(&mut linea).unwrap_or(0) == 0 || linea == "\r\n" {
                        break;
                    }
                }
                if !demora.is_zero() {
                    thread::sleep(demora);
                }
                let _ = stream.write_all(&respuesta);
            }
        });
        (puerto, hilo)
    }

    #[test]
    fn catalogo_condicional_acepta_304_sin_cuerpo_y_forzar_omite_etag() {
        let cliente = Client::new();
        let url = Url::parse(URL_COMPONENTS_AITMPL).unwrap();
        let validadores = ValidadoresCatalogo { etag: Some("\"v1\"".into()), last_modified: None };
        let respaldo = Some((url.as_str(), &validadores));
        let (peticion, condicional) = peticion_catalogo(&cliente, &url, POLITICA_AITMPL, respaldo, false);
        assert_eq!(peticion.build().unwrap().headers()[header::IF_NONE_MATCH], "\"v1\"");
        assert!(sin_cuerpo(304, condicional).unwrap());
        assert!(!sin_cuerpo(200, condicional).unwrap());

        let (peticion, condicional) = peticion_catalogo(&cliente, &url, POLITICA_AITMPL, respaldo, true);
        let peticion = peticion.build().unwrap();
        assert!(!peticion.headers().contains_key(header::IF_NONE_MATCH));
        assert_eq!(peticion.headers()[header::CACHE_CONTROL], "no-cache");
        assert!(sin_cuerpo(304, condicional).is_err());

        let fecha = "Sun, 06 Dec 2026 20:00:00 GMT";
        let validadores = ValidadoresCatalogo { etag: None, last_modified: Some(fecha.into()) };
        let (peticion, condicional) = peticion_catalogo(
            &cliente, &url, POLITICA_AITMPL, Some((url.as_str(), &validadores)), false,
        );
        assert_eq!(peticion.build().unwrap().headers()[header::IF_MODIFIED_SINCE], fecha);
        assert!(sin_cuerpo(304, condicional).unwrap());

    }

    #[test]
    fn politica_de_dominios_y_archivos_es_estricta() {
        for ok in [
            URL_COMPONENTS_AITMPL,
            URL_TRENDING_AITMPL,
            URL_COMPANIES_AITMPL,
            "https://aitmpl.com/components.json",
            "https://aitmpl.com/trending-data.json",
            "https://aitmpl.com/companies.json",
        ] {
            let u = Url::parse(ok).unwrap();
            assert!(validar_url(&u, POLITICA_AITMPL.hosts_permitidos, false).is_ok());
            assert!(validar_url(&u, POLITICA_AITMPL_DATOS.hosts_permitidos, false).is_ok());
        }
        for mal in [
            "http://www.aitmpl.com/components.json",
            "https://www.aitmpl.com:8443/components.json",
            "https://aitmpl.com.evil.example/components.json",
            "https://usuario:clave@aitmpl.com/components.json",
            "https://aitmpl.com/components.json#frag",
            "https://github.com/davila7/claude-code-templates",
        ] {
            let u = Url::parse(mal).unwrap();
            assert!(validar_url(&u, POLITICA_AITMPL.hosts_permitidos, false).is_err(), "{mal}");
        }
        assert!(url_archivo_repo("cli-tool/components/skills/dev/rust/SKILL.md").is_ok());
        assert!(url_archivo_repo("cli-tool/components/../secret.txt").is_err());
        assert!(url_archivo_repo("README.md").is_err());
        let sha = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(
            url_archivo_repo_en_commit(sha, "cli-tool/components/skills/dev/rust/SKILL.md").unwrap(),
            format!("{BASE_RAW_CLAUDE_TEMPLATES_COMMIT}{sha}/cli-tool/components/skills/dev/rust/SKILL.md")
        );
        assert!(url_archivo_repo_en_commit("main", "cli-tool/components/skills/dev/rust/SKILL.md").is_err());
        assert!(url_archivo_repo_en_commit(sha, "README.md").is_err());
        let u_commit = Url::parse(URL_COMMIT_CLAUDE_TEMPLATES).unwrap();
        assert!(validar_url(&u_commit, POLITICA_API_GITHUB.hosts_permitidos, false).is_ok());
    }

    #[tokio::test]
    async fn sigue_redireccion_permitida_y_bloquea_dominio_externo() {
        let (puerto_ok, h_ok) = servir_una_vez(
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}".to_vec(),
            Duration::ZERO,
        );
        let redir_permitida = format!(
            "HTTP/1.1 301 Moved Permanently\r\nLocation: http://127.0.0.1:{puerto_ok}/components.json\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )
        .into_bytes();
        let (puerto_r1, h_r1) = servir_una_vez(redir_permitida, Duration::ZERO);
        let politica = PoliticaRed {
            hosts_permitidos: &["127.0.0.1"],
            max_redirecciones: 2,
            max_bytes: 1024,
            plazo: Duration::from_secs(5),
            accept: "application/json",
        };
        let resp = descargar_con_opciones(&format!("http://127.0.0.1:{puerto_r1}/components.json"), politica, true, None, false)
            .await
            .unwrap();
        assert_eq!(resp.estado, 200);
        assert_eq!(resp.cuerpo, b"{}");
        h_r1.join().unwrap();
        h_ok.join().unwrap();

        let (puerto_mal, h_mal) = servir_una_vez(
            b"HTTP/1.1 302 Found\r\nLocation: https://evil.example/components.json\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            Duration::ZERO,
        );
        let err = descargar_con_opciones(&format!("http://127.0.0.1:{puerto_mal}/components.json"), politica, true, None, false)
            .await
            .unwrap_err();
        assert!(err.starts_with("BIBLIOTECA_REDIRECCION:"));
        h_mal.join().unwrap();
    }

    #[tokio::test]
    async fn rechaza_respuesta_sobredimensionada_y_plazo_agotado() {
        let (puerto_grande, h_grande) = servir_una_vez(
            b"HTTP/1.1 200 OK\r\nContent-Length: 2048\r\nConnection: close\r\n\r\nabcd".to_vec(),
            Duration::ZERO,
        );
        let politica = PoliticaRed {
            hosts_permitidos: &["127.0.0.1"],
            max_redirecciones: 0,
            max_bytes: 128,
            plazo: Duration::from_secs(5),
            accept: "application/json",
        };
        let err = descargar_con_opciones(&format!("http://127.0.0.1:{puerto_grande}/big"), politica, true, None, false)
            .await
            .unwrap_err();
        assert!(err.starts_with("BIBLIOTECA_TAMANO:"));
        h_grande.join().unwrap();

        let mut sin_cl = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n".to_vec();
        sin_cl.extend_from_slice(&vec![b'x'; 256]);
        let (puerto_stream, h_stream) = servir_una_vez(sin_cl, Duration::ZERO);
        let err = descargar_con_opciones(&format!("http://127.0.0.1:{puerto_stream}/stream"), politica, true, None, false)
            .await
            .unwrap_err();
        assert!(err.starts_with("BIBLIOTECA_TAMANO:"));
        h_stream.join().unwrap();

        let (puerto_lento, h_lento) = servir_una_vez(
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}".to_vec(),
            Duration::from_millis(450),
        );
        let politica_corta = PoliticaRed { plazo: Duration::from_millis(120), ..politica };
        let err = descargar_con_opciones(&format!("http://127.0.0.1:{puerto_lento}/slow"), politica_corta, true, None, false)
            .await
            .unwrap_err();
        assert!(err.starts_with("BIBLIOTECA_PLAZO:"));
        h_lento.join().unwrap();
    }
}
