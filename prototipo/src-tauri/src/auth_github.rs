use std::{
    net::Ipv4Addr,
    process::Command,
    sync::Mutex,
    time::{Duration, Instant},
};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

const RETORNO: &str = "http://127.0.0.1:47613/auth/callback";
const PLAZO: Duration = Duration::from_secs(180);

struct Intento {
    id: String,
    cancelar: CancellationToken,
    resultado: watch::Receiver<Option<Result<String, String>>>,
    tarea: Option<tauri::async_runtime::JoinHandle<()>>,
    esperando: bool,
    inicio: Instant,
}

#[derive(Default)]
pub struct AuthGithub(Mutex<Option<Intento>>);

#[tauri::command]
pub async fn github_preparar(estado: tauri::State<'_, AuthGithub>) -> Result<String, String> {
    let anterior = {
        let mut actual = estado.0.lock().map_err(|_| "No se pudo preparar el acceso.")?;
        if actual.as_ref().is_some_and(|i| i.inicio.elapsed() < PLAZO) {
            return Err("Ya hay un acceso a GitHub en curso.".into());
        }
        actual.take().map(|mut anterior| {
            anterior.cancelar.cancel();
            anterior.tarea.take()
        })
    };
    if let Some(Some(tarea)) = anterior {
        let _ = tarea.await;
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 47613)).await.map_err(|e| {
        if e.kind() == std::io::ErrorKind::AddrInUse {
            "El puerto 47613 está ocupado. Cierra el otro intento o la aplicación que lo usa y reintenta."
        } else { "No se pudo abrir el retorno local de GitHub." }.to_string()
    })?;
    let mut actual = estado.0.lock().map_err(|_| "No se pudo preparar el acceso.")?;
    if actual.as_ref().is_some_and(|i| i.inicio.elapsed() < PLAZO) {
        return Err("Ya hay un acceso a GitHub en curso.".into());
    }
    let id = uuid::Uuid::new_v4().to_string();
    let cancelar = CancellationToken::new();
    let (tx, resultado) = watch::channel(None);
    let (id_worker, cancelar_worker) = (id.clone(), cancelar.clone());
    let inicio = Instant::now();
    // Empieza el plazo al abrir el puerto, incluso si la interfaz se cierra antes de esperar.
    let tarea = tauri::async_runtime::spawn(async move {
        let retorno = esperar(listener, &id_worker, cancelar_worker, inicio, PLAZO).await;
        let _ = tx.send(Some(retorno));
    });
    *actual = Some(Intento { id: id.clone(), cancelar, resultado, tarea: Some(tarea), esperando: false, inicio });
    Ok(id)
}

#[tauri::command]
pub async fn github_cancelar(id: String, estado: tauri::State<'_, AuthGithub>) -> Result<(), String> {
    let (mut resultado, tarea) = {
        let mut actual = estado.0.lock().map_err(|_| "No se pudo cancelar el acceso.")?;
        match actual.as_mut().filter(|i| i.id == id) {
            Some(i) => {
                i.cancelar.cancel();
                (Some(i.resultado.clone()), i.tarea.take())
            }
            None => (None, None),
        }
    };
    if let Some(tarea) = tarea {
        let _ = tarea.await;
    } else if let Some(ref mut rx) = resultado {
        let _ = rx.wait_for(|v| v.is_some()).await;
    }
    if resultado.is_some() {
        let mut actual = estado.0.lock().map_err(|_| "No se pudo cancelar el acceso.")?;
        if actual.as_ref().is_some_and(|i| i.id == id) { actual.take(); }
    }
    Ok(())
}

#[tauri::command]
pub async fn github_esperar(id: String, estado: tauri::State<'_, AuthGithub>) -> Result<String, String> {
    let mut salida = {
        let mut actual = estado.0.lock().map_err(|_| "No se pudo recibir el retorno.")?;
        let intento = actual.as_mut().filter(|i| i.id == id).ok_or("El acceso ya no está activo.")?;
        if intento.esperando { return Err("El retorno es de un solo uso.".into()); }
        intento.esperando = true;
        intento.resultado.clone()
    };
    let resultado = salida
        .wait_for(|v| v.is_some())
        .await
        .map_err(|_| "No se pudo recibir el retorno.".to_string())?
        .as_ref()
        .cloned()
        .ok_or_else(|| "No se pudo recibir el retorno.".to_string())?;
    github_cancelar(id, estado).await?;
    resultado
}

fn validar_url(valor: &str, supabase: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(valor).map_err(|_| "La dirección de acceso no es válida.")?;
    let esperado = reqwest::Url::parse(supabase).map_err(|_| "Configura la dirección de Supabase para entrar con GitHub.")?;
    if esperado.scheme() != "https" || esperado.host_str().is_none() || url.origin() != esperado.origin() {
        return Err("El acceso debe usar el proyecto Supabase configurado.".into());
    }
    let parametros: Vec<_> = url.query_pairs().collect();
    let retorno = parametros.iter().find(|(k, _)| k == "redirect_to")
        .and_then(|(_, v)| reqwest::Url::parse(v).ok());
    if url.scheme() != "https" || url.host_str().is_none() || !url.username().is_empty()
        || url.password().is_some() || url.fragment().is_some() || url.path() != "/auth/v1/authorize"
        || !parametros.iter().any(|(k, v)| k == "provider" && v == "github")
        || !retorno.is_some_and(|r| r.as_str().starts_with(&format!("{RETORNO}?intento="))
            && r.path() == "/auth/callback" && r.host_str() == Some("127.0.0.1") && r.port() == Some(47613)) {
        return Err("La dirección de acceso a GitHub no es válida.".into());
    }
    Ok(url)
}

#[tauri::command]
pub async fn github_abrir(url: String) -> Result<(), String> {
    let supabase = std::env::var("ORCHESTOR_SUPABASE_URL")
        .ok().or_else(|| option_env!("VITE_SUPABASE_URL").map(str::to_owned))
        .ok_or("Configura ORCHESTOR_SUPABASE_URL para entrar con GitHub.")?;
    let url = validar_url(&url, &supabase)?.to_string();
    abrir_navegador(url).await
}

pub(crate) async fn abrir_navegador(url: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "macos")]
        let resultado = Command::new("/usr/bin/open").arg(&url).spawn();
        #[cfg(target_os = "windows")]
        let resultado = Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", &url]).spawn();
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let resultado = Command::new("xdg-open").arg(&url).spawn();
        match resultado.and_then(|mut proceso| {
            let inicio = Instant::now();
            loop {
                if let Some(estado) = proceso.try_wait()? { return Ok(estado); }
                if inicio.elapsed() >= Duration::from_secs(10) {
                    let _ = proceso.kill();
                    let _ = proceso.wait();
                    return Err(std::io::ErrorKind::TimedOut.into());
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }) {
            Ok(s) if s.success() => Ok(()),
            _ => Err("No se pudo abrir el navegador del sistema. Revisa el navegador predeterminado y reintenta.".into()),
        }
    }).await.map_err(|_| "No se pudo abrir el navegador del sistema.".to_string())?
}

fn url_retorno(peticion: &str, id: &str) -> Option<reqwest::Url> {
    let mut lineas = peticion.split("\r\n");
    let mut partes = lineas.next()?.split_whitespace();
    if partes.next()? != "GET" { return None; }
    let destino = partes.next()?;
    if partes.next()? != "HTTP/1.1" || partes.next().is_some() || !destino.starts_with("/auth/callback?") { return None; }
    let hosts: Vec<_> = lineas.filter_map(|l| l.split_once(':'))
        .filter(|(k, _)| k.eq_ignore_ascii_case("host")).collect();
    if hosts.len() != 1 || hosts[0].1.trim() != "127.0.0.1:47613" { return None; }
    let url = reqwest::Url::parse(&format!("http://127.0.0.1:47613{destino}")).ok()?;
    if url.path() != "/auth/callback" || url.fragment().is_some() { return None; }
    let parametros: Vec<_> = url.query_pairs().collect();
    let intentos: Vec<_> = parametros.iter().filter(|(k, _)| k == "intento").map(|(_, v)| v.as_ref()).collect();
    if intentos != vec![id] { return None; }
    drop(parametros);
    Some(url)
}

// No se devuelve ni se registra el texto libre del proveedor: puede contener credenciales.
fn validar_retorno(peticion: &str, id: &str) -> Option<Result<String, String>> {
    let url = url_retorno(peticion, id)?;
    let parametros: Vec<_> = url.query_pairs().collect();
    let valores = |clave: &str| parametros.iter().filter(|(k, _)| k == clave).map(|(_, v)| v.as_ref()).collect::<Vec<_>>();
    let codigos = valores("code");
    let errores = valores("error");
    if codigos.is_empty() && errores.len() == 1 {
        return Some(Err(match errores[0] {
            "provider_disabled" | "unsupported_provider" => "El proveedor GitHub no está activado en Supabase. Avisa a quien administra Quimera.",
            "access_denied" => "Se denegó el acceso en GitHub. Puedes reintentar.",
            _ => "GitHub o Supabase no pudieron autorizar el acceso. Revisa la configuración del proveedor y reintenta.",
        }.into()));
    }
    if !errores.is_empty() || codigos.len() != 1 || codigos[0].is_empty() || codigos[0].len() > 2048
        || !codigos[0].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') { return None; }
    Some(Ok(codigos[0].to_string()))
}

async fn recibir(stream: &mut TcpStream, cancelar: &CancellationToken) -> Option<String> {
    let limite = Instant::now() + Duration::from_secs(2);
    let mut datos = Vec::new();
    let mut bloque = [0u8; 1024];
    while datos.len() < 8192 {
        let restante = limite.checked_duration_since(Instant::now())?;
        tokio::select! {
            _ = cancelar.cancelled() => return None,
            _ = tokio::time::sleep(restante) => return None,
            listo = stream.readable() => {
                listo.ok()?;
                match stream.try_read(&mut bloque) {
                    Ok(0) => return None,
                    Ok(n) => {
                        datos.extend_from_slice(&bloque[..n]);
                        if datos.ends_with(b"\r\n\r\n") {
                            return String::from_utf8(datos).ok();
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                    Err(_) => return None,
                }
            }
        }
    }
    None
}

async fn escribir_todo(stream: &mut TcpStream, mut bytes: &[u8]) {
    let limite = Instant::now() + Duration::from_millis(200);
    while !bytes.is_empty() {
        let Some(restante) = limite.checked_duration_since(Instant::now()) else { break };
        if tokio::time::timeout(restante, stream.writable()).await.ok().and_then(Result::ok).is_none() {
            break;
        }
        match stream.try_write(bytes) {
            Ok(0) => break,
            Ok(n) => bytes = &bytes[n..],
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
            Err(_) => break,
        }
    }
}

async fn esperar(listener: TcpListener, id: &str, cancelar: CancellationToken, inicio: Instant, plazo: Duration) -> Result<String, String> {
    if cancelar.is_cancelled() { return Err("Acceso cancelado.".into()); }
    loop {
        let Some(restante) = plazo.checked_sub(inicio.elapsed()) else {
            return Err("Se agotó el tiempo para entrar con GitHub. Reintenta.".into());
        };
        let aceptado = tokio::select! {
            biased;
            _ = cancelar.cancelled() => return Err("Acceso cancelado.".into()),
            _ = tokio::time::sleep(restante) => return Err("Se agotó el tiempo para entrar con GitHub. Reintenta.".into()),
            res = listener.accept() => res,
        };
        let (mut stream, direccion) = match aceptado {
            Ok(par) => par,
            Err(_) => return Err("No se pudo recibir el retorno local.".into()),
        };
        if direccion.ip() != Ipv4Addr::LOCALHOST { continue; }
        let peticion = recibir(&mut stream, &cancelar).await;
        let resultado = peticion.as_ref().and_then(|p| validar_retorno(p, id));
        // Los fragmentos de error OAuth no viajan por HTTP. El navegador los descarta
        // y comunica un error fijo; nunca envía tokens ni textos del fragmento a Rust.
        let puente = peticion.as_ref().and_then(|p| url_retorno(p, id))
            .is_some_and(|u| u.query_pairs().count() == 1);
        let (estado, tipo, mensaje) = if puente {
            ("200 OK", "text/html", format!("<!doctype html><html lang=\"es\"><meta charset=\"utf-8\"><title>Volver a Quimera</title><p>Volviendo a Quimera…</p><script nonce=\"{id}\">location.replace(location.pathname+location.search+'&error=oauth_error')</script><noscript>Habilita JavaScript o cancela el intento en Quimera.</noscript></html>"))
        } else if resultado.is_some() {
            ("200 OK", "text/html", pagina_retorno(id, true))
        } else { ("400 Bad Request", "text/html", pagina_retorno(id, false)) };
        let respuesta = format!("HTTP/1.1 {estado}\r\nContent-Type: {tipo}; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; script-src 'nonce-{id}'; style-src 'nonce-{id}'; base-uri 'none'\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{mensaje}", mensaje.len());
        escribir_todo(&mut stream, respuesta.as_bytes()).await;
        if cancelar.is_cancelled() { return Err("Acceso cancelado.".into()); }
        if let Some(resultado) = resultado { return resultado; }
    }
}

/// Página que ve la persona en el navegador al volver de GitHub. El estilo y el script llevan el `nonce` del intento
/// porque la política de seguridad de la respuesta no permite nada más.
fn pagina_retorno(nonce: &str, correcto: bool) -> String {
    let (titulo, texto, marca) = if correcto {
        ("Listo, ya iniciaste sesión", "Puedes cerrar esta pestaña y volver a Quimera.", "\u{2713}")
    } else {
        ("No se pudo completar", "Vuelve a Quimera e intenta de nuevo.", "!")
    };
    let cierre = if correcto { format!("<script nonce=\"{nonce}\">setTimeout(function(){{window.close()}},1500)</script>") } else { String::new() };
    format!(
        "<!doctype html><html lang=\"es\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>Quimera</title><style nonce=\"{nonce}\">\
body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#111113;color:#f2f2f3;font:16px/1.55 -apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif}}\
main{{max-width:26rem;padding:2rem;text-align:center}}\
.sello{{width:58px;height:58px;border-radius:50%;background:#e5484d;color:#111113;display:grid;place-items:center;margin:0 auto 1.1rem;font-size:30px;font-weight:700}}\
.marca{{font-weight:800;letter-spacing:.02em;color:#e5484d;font-size:1.1rem}}\
h1{{font-size:1.55rem;margin:.35rem 0 .6rem}}p{{color:#a9a9b0;margin:.3rem 0}}</style>\
<main><div class=\"sello\">{marca}</div><div class=\"marca\">Quimera</div><h1>{titulo}</h1><p>{texto}</p></main>{cierre}</html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener as StdTcpListener, TcpStream as StdTcpStream};
    #[test]
    fn autorizar_solo_en_el_origen_configurado() {
        let url = format!("https://proyecto.supabase.co/auth/v1/authorize?provider=github&redirect_to={RETORNO}?intento=abc");
        assert!(validar_url(&url, "https://proyecto.supabase.co").is_ok());
        assert!(validar_url(&url, "https://otro.supabase.co").is_err());
        assert!(validar_url(&url.replace(".co/auth", ".co:444/auth"), "https://proyecto.supabase.co").is_err());
        assert!(validar_url(&url, "").is_err());
    }
    fn peticion(destino: &str) -> String { format!("GET {destino} HTTP/1.1\r\nHost: 127.0.0.1:47613\r\n\r\n") }
    #[test]
    fn la_pagina_de_retorno_es_html_con_nonce_y_sin_datos_del_usuario() {
        let ok = pagina_retorno("intento-123", true);
        assert!(ok.contains("Listo, ya iniciaste sesión") && ok.contains("Quimera"));
        assert!(ok.contains("<style nonce=\"intento-123\">") && ok.contains("<script nonce=\"intento-123\">"));
        let mal = pagina_retorno("intento-123", false);
        assert!(mal.contains("No se pudo completar") && !mal.contains("<script"));
        for pagina in [&ok, &mal] {
            assert!(!pagina.contains("code=") && !pagina.contains("token"));
        }
    }
    #[test]
    fn valida_ruta_host_metodo_intento_y_codigo() {
        let valida = peticion("/auth/callback?intento=abc&code=code-123_A");
        assert_eq!(validar_retorno(&valida, "abc"), Some(Ok("code-123_A".into())));
        for invalida in [valida.replace("GET", "POST"), valida.replace("127.0.0.1", "localhost"), valida.replace("/auth/callback?", "/otra?"), valida.replace("intento=abc", "intento=otro"), valida.replace("code-123_A", "%00"), valida.replace("code=code-123_A", "code=a&code=b"), valida.replace("code=code-123_A", "code="), valida.replace("code=code-123_A", "code=a&error=access_denied")] {
            assert!(validar_retorno(&invalida, "abc").is_none());
        }
        assert!(validar_retorno(&peticion("/auth/callback?intento=abc&error=provider_disabled"), "abc").unwrap().unwrap_err().contains("no está activado"));
        assert!(url_retorno(&peticion("/auth/callback?intento=abc"), "abc").is_some());
        assert!(url_retorno(&peticion("/auth/callback?intento=abc&intento=abc"), "abc").is_none());
        assert!(validar_retorno(&peticion("/auth/callback?intento=abc&error=oauth_error"), "abc").unwrap().is_err());
    }
    fn asegurar_puerto_libre(direccion: std::net::SocketAddr) {
        // En pruebas paralelas en macOS, un subproceso recién bifurcado (fork -> exec)
        // puede retener brevemente el descriptor duplicado hasta completar exec.
        let limite = Instant::now() + Duration::from_secs(2);
        loop {
            match StdTcpListener::bind(direccion) {
                Ok(_) => return,
                Err(e) if e.kind() == std::io::ErrorKind::AddrInUse && Instant::now() < limite => {
                    std::thread::sleep(Duration::from_millis(15));
                }
                Err(e) => panic!("El listener en {direccion} no quedó libre: {e}"),
            }
        }
    }
    fn asegurar_puerto_cerrado(direccion: std::net::SocketAddr) {
        let limite = Instant::now() + Duration::from_secs(2);
        loop {
            if StdTcpStream::connect_timeout(&direccion, Duration::from_millis(100)).is_err() {
                return;
            }
            assert!(Instant::now() < limite, "El listener en {direccion} siguió aceptando conexiones");
            std::thread::sleep(Duration::from_millis(15));
        }
    }
    #[test]
    fn cancelacion_y_plazo_liberan_listener() {
        // Un fork de las pruebas de PTY puede retener el socket hasta cerrar sus descriptores.
        if std::env::var_os("QUIMERA_TEST_AUTH_LISTENER").is_none() {
            let salida = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "auth_github::tests::cancelacion_y_plazo_liberan_listener", "--nocapture"])
                .env("QUIMERA_TEST_AUTH_LISTENER", "1")
                .output().unwrap();
            assert!(salida.status.success(), "{}\n{}",
                String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr));
            return;
        }
        for cancelado in [false, true] {
            let (direccion, error) = tauri::async_runtime::block_on(async {
                let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
                let direccion = listener.local_addr().unwrap();
                let token = CancellationToken::new();
                if cancelado { token.cancel(); }
                let error = esperar(listener, "abc", token, Instant::now(), Duration::from_millis(5)).await.unwrap_err();
                (direccion, error)
            });
            assert!(error.contains(if cancelado { "cancelado" } else { "tiempo" }));
            asegurar_puerto_libre(direccion);
        }
        let listener = StdTcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let direccion = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let receptor = std::thread::spawn(move || {
            tauri::async_runtime::block_on(async move {
                let listener = TcpListener::from_std(listener).unwrap();
                esperar(listener, "abc", CancellationToken::new(), Instant::now(), Duration::from_secs(5)).await
            })
        });
        for (destino, estado) in [("/otra?intento=abc&code=ignorado", "400 Bad Request"), ("/auth/callback?intento=abc&code=valido", "200 OK")] {
            let mut stream = StdTcpStream::connect(direccion).unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            stream.write_all(peticion(destino).as_bytes()).unwrap();
            let mut respuesta = String::new();
            stream.read_to_string(&mut respuesta).unwrap();
            assert!(respuesta.starts_with(&format!("HTTP/1.1 {estado}")));
            assert!(!respuesta.contains("valido"));
        }
        assert_eq!(receptor.join().unwrap(), Ok("valido".into()));
        asegurar_puerto_cerrado(direccion);
    }
    #[test]
    fn solo_abre_autorizacion_https_github() {
        let url = format!("https://proyecto.supabase.co/auth/v1/authorize?provider=github&redirect_to={RETORNO}?intento=abc");
        assert!(validar_url(&url, "https://proyecto.supabase.co").is_ok());
        for invalida in [url.replace("https:", "http:"), url.replace("provider=github", "provider=google"), url.replace("127.0.0.1", "localhost"), "file:///etc/passwd".into()] { assert!(validar_url(&invalida, "https://proyecto.supabase.co").is_err()); }
    }
}
