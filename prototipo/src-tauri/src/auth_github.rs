use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::Command,
    sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}},
    time::{Duration, Instant},
};

const RETORNO: &str = "http://127.0.0.1:47613/auth/callback";
const PLAZO: Duration = Duration::from_secs(180);

struct Intento {
    id: String,
    cancelar: Arc<AtomicBool>,
    resultado: Arc<Mutex<Option<Result<String, String>>>>,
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
            anterior.cancelar.store(true, Ordering::Relaxed);
            anterior.tarea.take()
        })
    };
    if let Some(Some(tarea)) = anterior {
        let _ = tarea.await;
    }
    let mut actual = estado.0.lock().map_err(|_| "No se pudo preparar el acceso.")?;
    if actual.as_ref().is_some_and(|i| i.inicio.elapsed() < PLAZO) {
        return Err("Ya hay un acceso a GitHub en curso.".into());
    }
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 47613)).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AddrInUse {
            "El puerto 47613 está ocupado. Cierra el otro intento o la aplicación que lo usa y reintenta."
        } else { "No se pudo abrir el retorno local de GitHub." }.to_string()
    })?;
    listener.set_nonblocking(true).map_err(|_| "No se pudo preparar el retorno local.")?;
    let id = uuid::Uuid::new_v4().to_string();
    let cancelar = Arc::new(AtomicBool::new(false));
    let resultado = Arc::new(Mutex::new(None));
    let (id_worker, cancelar_worker, resultado_worker) = (id.clone(), cancelar.clone(), resultado.clone());
    let inicio = Instant::now();
    // Empieza el plazo al abrir el puerto, incluso si la interfaz se cierra antes de esperar.
    let tarea = tauri::async_runtime::spawn_blocking(move || {
        let retorno = esperar(listener, &id_worker, &cancelar_worker, inicio, PLAZO);
        if let Ok(mut salida) = resultado_worker.lock() { *salida = Some(retorno); }
    });
    *actual = Some(Intento { id: id.clone(), cancelar, resultado, tarea: Some(tarea), esperando: false, inicio });
    Ok(id)
}

#[tauri::command]
pub async fn github_cancelar(id: String, estado: tauri::State<'_, AuthGithub>) -> Result<(), String> {
    let resultado = {
        let actual = estado.0.lock().map_err(|_| "No se pudo cancelar el acceso.")?;
        actual.as_ref().filter(|i| i.id == id).map(|i| {
            i.cancelar.store(true, Ordering::Relaxed);
            i.resultado.clone()
        })
    };
    if let Some(resultado) = resultado {
        while resultado.lock().map_err(|_| "No se pudo cancelar el acceso.")?.is_none() {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        let mut actual = estado.0.lock().map_err(|_| "No se pudo cancelar el acceso.")?;
        if actual.as_ref().is_some_and(|i| i.id == id) { actual.take(); }
    }
    Ok(())
}

#[tauri::command]
pub async fn github_esperar(id: String, estado: tauri::State<'_, AuthGithub>) -> Result<String, String> {
    let salida = {
        let mut actual = estado.0.lock().map_err(|_| "No se pudo recibir el retorno.")?;
        let intento = actual.as_mut().filter(|i| i.id == id).ok_or("El acceso ya no está activo.")?;
        if intento.esperando { return Err("El retorno es de un solo uso.".into()); }
        intento.esperando = true;
        intento.resultado.clone()
    };
    let resultado = loop {
        if let Some(resultado) = salida.lock().map_err(|_| "No se pudo recibir el retorno.")?.as_ref().cloned() { break resultado; }
        tokio::time::sleep(Duration::from_millis(25)).await;
    };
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
        let resultado = Command::new("/usr/bin/open").arg(&url).status();
        #[cfg(target_os = "windows")]
        let resultado = Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", &url]).status();
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let resultado = Command::new("xdg-open").arg(&url).status();
        match resultado {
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

fn recibir(stream: &mut TcpStream, cancelar: &AtomicBool) -> Option<String> {
    stream.set_read_timeout(Some(Duration::from_millis(100))).ok()?;
    let inicio = Instant::now();
    let mut datos = Vec::new();
    let mut bloque = [0; 1024];
    while datos.len() < 8192 && inicio.elapsed() < Duration::from_secs(2) && !cancelar.load(Ordering::Relaxed) {
        match stream.read(&mut bloque) {
            Ok(0) => return None,
            Ok(n) => { datos.extend_from_slice(&bloque[..n]); if datos.ends_with(b"\r\n\r\n") { return String::from_utf8(datos).ok(); } }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {},
            Err(_) => return None,
        }
    }
    None
}

fn esperar(listener: TcpListener, id: &str, cancelar: &AtomicBool, inicio: Instant, plazo: Duration) -> Result<String, String> {
    if cancelar.load(Ordering::Relaxed) { return Err("Acceso cancelado.".into()); }
    while inicio.elapsed() < plazo {
        if cancelar.load(Ordering::Relaxed) { return Err("Acceso cancelado.".into()); }
        match listener.accept() {
            Ok((mut stream, direccion)) => {
                if direccion.ip() != Ipv4Addr::LOCALHOST { continue; }
                let peticion = recibir(&mut stream, cancelar);
                let resultado = peticion.as_ref().and_then(|p| validar_retorno(p, id));
                // Los fragmentos de error OAuth no viajan por HTTP. El navegador los descarta
                // y comunica un error fijo; nunca envía tokens ni textos del fragmento a Rust.
                let puente = peticion.as_ref().and_then(|p| url_retorno(p, id))
                    .is_some_and(|u| u.query_pairs().count() == 1);
                let (estado, tipo, mensaje) = if puente {
                    ("200 OK", "text/html", format!("<!doctype html><html lang=\"es\"><meta charset=\"utf-8\"><title>Volver a Quimera</title><p>Volviendo a Quimera…</p><script nonce=\"{id}\">location.replace(location.pathname+location.search+'&error=oauth_error')</script><noscript>Habilita JavaScript o cancela el intento en Quimera.</noscript></html>"))
                } else if resultado.is_some() {
                    ("200 OK", "text/plain", "Retorno recibido. Puedes volver a Quimera para ver el resultado y cerrar esta pestaña.".to_string())
                } else { ("400 Bad Request", "text/plain", "Retorno no válido. Vuelve a Quimera e intenta de nuevo.".to_string()) };
                let respuesta = format!("HTTP/1.1 {estado}\r\nContent-Type: {tipo}; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; script-src 'nonce-{id}'; base-uri 'none'\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{mensaje}", mensaje.len());
                let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
                let _ = stream.write_all(respuesta.as_bytes());
                if cancelar.load(Ordering::Relaxed) { return Err("Acceso cancelado.".into()); }
                if let Some(resultado) = resultado { return resultado; }
            },
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(25)),
            Err(_) => return Err("No se pudo recibir el retorno local.".into()),
        }
    }
    Err("Se agotó el tiempo para entrar con GitHub. Reintenta.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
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
            match TcpListener::bind(direccion) {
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
            if TcpStream::connect_timeout(&direccion, Duration::from_millis(100)).is_err() {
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
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let direccion = listener.local_addr().unwrap();
            listener.set_nonblocking(true).unwrap();
            let error = esperar(listener, "abc", &AtomicBool::new(cancelado), Instant::now(), Duration::from_millis(5)).unwrap_err();
            assert!(error.contains(if cancelado { "cancelado" } else { "tiempo" }));
            asegurar_puerto_libre(direccion);
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let direccion = listener.local_addr().unwrap();
        listener.set_nonblocking(true).unwrap();
        let receptor = std::thread::spawn(move || esperar(listener, "abc", &AtomicBool::new(false), Instant::now(), Duration::from_secs(5)));
        for (destino, estado) in [("/otra?intento=abc&code=ignorado", "400 Bad Request"), ("/auth/callback?intento=abc&code=valido", "200 OK")] {
            let mut stream = TcpStream::connect(direccion).unwrap();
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
