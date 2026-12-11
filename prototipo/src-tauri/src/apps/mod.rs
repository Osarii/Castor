//! Adaptador Tauri de Apps. La ejecución requiere confirmación visible y usa el aislamiento nativo.
mod dependencias;
mod carpetas;

use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::Emitter;

static CORRIDAS: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
fn corridas() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    CORRIDAS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn cerrar_todo() {
    for cancelado in corridas()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
    {
        cancelado.store(true, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn apps(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    match accion.as_str() {
        "carpetas" => carpetas::consultar(datos),
        "explorar" => explorar(datos).await,
        "leer_archivo" => leer_archivo(datos).await,
        "probar" => iniciar_prueba(app, datos),
        "probar_tests" => ejecutar_pruebas(&app, datos).await,
        "detener" => detener(datos),
        "abrir_preview" => abrir_preview(datos),
        "preparar" => preparar(&app, datos).await,
        _ => {
            use tauri::Manager;
            let data = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("APPS_DATOS: {e}"))?
                .join("apps");
            tauri::async_runtime::spawn_blocking(move || {
                fiber_rs::apps::comando(&data, &accion, datos)
            })
            .await
            .map_err(|_| "APPS_FALLO: falló el módulo".to_string())?
        }
    }
}

fn abrir_preview(datos: Value) -> Result<Value, String> {
    let texto = datos
        .get("url")
        .and_then(Value::as_str)
        .ok_or("APPS_URL: falta la dirección local")?;
    let url = reqwest::Url::parse(texto).map_err(|_| "APPS_URL: dirección inválida")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str() != Some("127.0.0.1")
        || url.username() != ""
        || url.password().is_some()
    {
        return Err("APPS_URL: solo se permite abrir una dirección http(s) de 127.0.0.1".into());
    }
    #[cfg(windows)]
    let mut comando = {
        let mut c = std::process::Command::new("rundll32.exe");
        c.args(["url.dll,FileProtocolHandler", url.as_str()]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut comando = {
        let mut c = std::process::Command::new("/usr/bin/open");
        c.arg(url.as_str());
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut comando = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(url.as_str());
        c
    };
    comando
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| "APPS_ABRIR: no se pudo abrir el navegador predeterminado")?;
    Ok(json!({"abierto":true}))
}

async fn ejecutar_pruebas(app: &tauri::AppHandle, datos: Value) -> Result<Value, String> {
    if datos.get("confirmado").and_then(Value::as_bool) != Some(true) {
        return Err("APPS_APROBACION: revisa el comando y autoriza las pruebas".into());
    }
    let repo = ruta_repo(&datos)?;
    let head = fiber_rs::safe_git::head_sha(&repo)?;
    comprobar_base(&datos, &head)?;
    let m = fiber_rs::contratos::manifiesto::leer_base(&repo, &head)?
        .ok_or("APPS_MANIFIESTO: falta quimera-app.json")?;
    let mut argv = m.probar;
    let entorno = dependencias::entorno(app, &repo, &head, &mut argv)?;
    let repo_run = repo.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let temporal = std::env::temp_dir().join(format!("quimera-app-tests-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temporal).map_err(|e| format!("APPS_TMP: {e}"))?;
        let mut solicitud = fiber_rs::isolation::SolicitudAislada {
            limpiar_descendientes: false,
            programa: argv[0].clone(), args: argv.iter().skip(1).cloned().collect(), cwd: repo_run.clone(),
            lectura_rx: vec![repo_run.clone()], escritura_rw: vec![repo_run.clone(), temporal.clone()], denegadas: vec![],
            permitir_red: false, modo: fiber_rs::isolation::ModoAislamiento::ContenedorEstricto, permitir_llavero_agy: false,
            env: vec![("PATH".into(), std::env::var("PATH").unwrap_or_default()), ("TMPDIR".into(), temporal.to_string_lossy().into_owned())],
            timeout_ms: Some(600_000), silence_timeout_ms: None,
        };
        solicitud.env.extend(entorno);
        let r = fiber_rs::isolation::aislamiento_nativo().ejecutar_cancelable(&solicitud, &AtomicBool::new(false));
        let _ = std::fs::remove_dir_all(temporal);
        let salida = r?;
        Ok(json!({"codigo":salida.exit_code,"stdout":fiber_rs::secretos::redactar(&salida.stdout).chars().take(6000).collect::<String>(),"stderr":fiber_rs::secretos::redactar(&salida.stderr).chars().take(6000).collect::<String>(),"paso":salida.exit_code == 0}))
    }).await.map_err(|_| "APPS_FALLO: fallaron las pruebas aisladas".to_string())?
}

async fn preparar(app: &tauri::AppHandle, datos: Value) -> Result<Value, String> {
    if datos.get("confirmado").and_then(Value::as_bool) != Some(true) {
        return Err("APPS_APROBACION: revisa los comandos y autoriza la preparación".into());
    }
    let repo = ruta_repo(&datos)?;
    let head = fiber_rs::safe_git::head_sha(&repo)?;
    comprobar_base(&datos, &head)?;
    let data = crate::vista_fases::directorio_datos(app)?;
    if fiber_rs::preparacion::estado(&repo, &head, Some(&data)).is_ok_and(|e| e.presente && e.aprobado) {
        return tauri::async_runtime::spawn_blocking(move || dependencias::preparar(&repo, &head, &data))
            .await.map_err(|e| e.to_string())?;
    }
    let m = fiber_rs::contratos::manifiesto::leer_base(&repo, &head)?
        .ok_or("APPS_MANIFIESTO: falta quimera-app.json")?;
    if m.preparar.is_empty() {
        return Ok(
            json!({"preparados":0,"mensaje":"El proyecto no declara dependencias que preparar."}),
        );
    }
    let esperado = ["bun", "install", "--frozen-lockfile", "--ignore-scripts"];
    for argv in &m.preparar {
        if argv.len() != esperado.len() || !argv.iter().zip(esperado).all(|(arg, esp)| arg == esp) {
            return Err(
                "APPS_PREPARAR_RECHAZADO: solo se permite Bun con lockfile y scripts desactivados"
                    .into(),
            );
        }
    }
    let repo_run = repo.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let cache = std::env::temp_dir().join(format!("quimera-app-cache-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&cache).map_err(|e| format!("APPS_CACHE: {e}"))?;
        let aislamiento = fiber_rs::isolation::aislamiento_nativo();
        let cancelado = AtomicBool::new(false);
        let resultado = (|| {
            for argv in &m.preparar {
                let solicitud = fiber_rs::isolation::SolicitudAislada {
                    limpiar_descendientes: false,
                    programa: argv[0].clone(), args: argv.iter().skip(1).cloned().collect(), cwd: repo_run.clone(),
                    lectura_rx: vec![repo_run.clone()], escritura_rw: vec![repo_run.clone(), cache.clone()], denegadas: vec![],
                    permitir_red: true, modo: fiber_rs::isolation::ModoAislamiento::ContenedorEstricto,
                    permitir_llavero_agy: false,
                    env: vec![("PATH".into(), std::env::var("PATH").unwrap_or_default()),
                        ("BUN_INSTALL_CACHE_DIR".into(), cache.to_string_lossy().into_owned()),
                        ("npm_config_cache".into(), cache.to_string_lossy().into_owned())],
                    timeout_ms: Some(600_000), silence_timeout_ms: None,
                };
                let salida = aislamiento.ejecutar_cancelable(&solicitud, &cancelado)?;
                if salida.exit_code != 0 { return Err(format!("APPS_PREPARAR: Bun terminó con código {}", salida.exit_code)); }
            }
            Ok::<(), String>(())
        })();
        let _ = std::fs::remove_dir_all(cache);
        resultado?;
        Ok(json!({"preparados":m.preparar.len(),"mensaje":"Dependencias preparadas con lockfile y scripts desactivados."}))
    }).await.map_err(|_| "APPS_FALLO: falló la preparación aislada".to_string())?
}

fn ruta_repo(datos: &Value) -> Result<PathBuf, String> {
    let texto = datos
        .get("repo")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or("APPS_REPO: selecciona una carpeta de proyecto")?;
    let repo = PathBuf::from(texto)
        .canonicalize()
        .map_err(|_| "APPS_REPO: no se pudo abrir la carpeta")?;
    if !repo.is_dir() {
        return Err("APPS_REPO: no es una carpeta".into());
    }
    Ok(repo)
}

fn comprobar_base(datos: &Value, head: &str) -> Result<(), String> {
    if datos.get("base_commit").and_then(Value::as_str) != Some(head) {
        return Err(
            "APPS_BASE_CAMBIO: el commit base cambió; vuelve a revisar el manifiesto".into(),
        );
    }
    Ok(())
}

fn iniciar_prueba(app: tauri::AppHandle, datos: Value) -> Result<Value, String> {
    if datos.get("confirmado").and_then(Value::as_bool) != Some(true) {
        return Err("APPS_APROBACION: revisa el comando y confirma antes de ejecutar".into());
    }
    let repo = ruta_repo(&datos)?;
    let head = fiber_rs::safe_git::head_sha(&repo)?;
    comprobar_base(&datos, &head)?;
    let manifiesto = fiber_rs::contratos::manifiesto::leer_base(&repo, &head)?
        .ok_or("APPS_MANIFIESTO: el commit actual no tiene quimera-app.json")?;
    let url = manifiesto.arrancar.url.clone();
    let mut argv = manifiesto.arrancar.argv;
    let entorno = dependencias::entorno(&app, &repo, &head, &mut argv)?;
    let temporal =
        std::env::temp_dir().join(format!("quimera-app-prueba-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&temporal).map_err(|e| format!("APPS_TMP: {e}"))?;
    let mut solicitud = fiber_rs::isolation::SolicitudAislada {
        limpiar_descendientes: false,
        programa: argv[0].clone(),
        args: argv.into_iter().skip(1).collect(),
        cwd: repo.clone(),
        lectura_rx: vec![repo.clone()],
        escritura_rw: vec![repo.clone(), temporal.clone()],
        denegadas: vec![],
        permitir_red: manifiesto.red,
        modo: fiber_rs::isolation::ModoAislamiento::ContenedorEstricto,
        permitir_llavero_agy: false,
        env: vec![
            ("PATH".into(), std::env::var("PATH").unwrap_or_default()),
            ("TMPDIR".into(), temporal.to_string_lossy().into_owned()),
            (
                "BUN_INSTALL_CACHE_DIR".into(),
                temporal.to_string_lossy().into_owned(),
            ),
        ],
        timeout_ms: None, silence_timeout_ms: None,
    };
    solicitud.env.extend(entorno);
    let id = uuid::Uuid::new_v4().to_string();
    let cancelado = Arc::new(AtomicBool::new(false));
    corridas()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id.clone(), cancelado.clone());
    let id_hilo = id.clone();
    let temporal_si_falla = temporal.clone();
    std::thread::Builder::new().name("quimera-app-aislada".into()).spawn(move || {
        let app_monitor = app.clone();
        let cancel_monitor = cancelado.clone();
        let monitor = std::thread::spawn(move || {
            use tauri::Manager;
            while !cancel_monitor.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(500));
                if app_monitor.get_webview_window("main").is_none() {
                    cancel_monitor.store(true, Ordering::SeqCst);
                    break;
                }
            }
        });
        let aislamiento = fiber_rs::isolation::aislamiento_nativo();
        let salida = aislamiento.ejecutar_cancelable_con_lineas(&solicitud, &cancelado, &|canal, linea| {
            let limpio = fiber_rs::secretos::redactar(linea);
            let texto: String = limpio.chars().take(4000).collect();
            let _ = app.emit("apps-salida", json!({"id": id_hilo, "canal": format!("{canal:?}"), "texto": texto}));
        });
        cancelado.store(true, Ordering::SeqCst);
        if let Err(error) = salida { let _ = app.emit("apps-salida", json!({"id": id_hilo, "canal":"error", "texto": fiber_rs::secretos::redactar(&error)})); }
        let _ = app.emit("apps-fin", json!({"id": id_hilo}));
        let _ = monitor.join();
        corridas().lock().unwrap_or_else(|e| e.into_inner()).remove(&id_hilo);
        let _ = std::fs::remove_dir_all(temporal);
    }).map_err(|e| { corridas().lock().unwrap_or_else(|x| x.into_inner()).remove(&id); let _ = std::fs::remove_dir_all(temporal_si_falla); format!("APPS_PROCESO: {e}") })?;
    Ok(
        json!({"id":id,"url":url,"mensaje":"Proceso iniciado en aislamiento nativo. Usa Detener para cerrarlo."}),
    )
}

fn detener(datos: Value) -> Result<Value, String> {
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .filter(|s| s.len() <= 64)
        .ok_or("APPS_ID: sesión inválida")?;
    let sesiones = corridas().lock().unwrap_or_else(|e| e.into_inner());
    let flag = sesiones
        .get(id)
        .ok_or("APPS_ID: no existe una prueba activa")?;
    flag.store(true, Ordering::SeqCst);
    Ok(json!({"detenido":true}))
}

async fn explorar(datos: Value) -> Result<Value, String> {
    let autor = datos
        .get("autor")
        .and_then(Value::as_str)
        .ok_or("APPS_REPOSITORIO: falta autor")?;
    let nombre = datos
        .get("nombre")
        .and_then(Value::as_str)
        .ok_or("APPS_REPOSITORIO: falta repositorio")?;
    let rama = datos.get("rama").and_then(Value::as_str).unwrap_or("HEAD");
    fn componente(s: &str, max: usize) -> bool {
        !s.is_empty()
            && s.len() <= max
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
            && s != "."
            && s != ".."
    }
    if !componente(autor, 39)
        || !componente(nombre, 100)
        || rama.is_empty()
        || rama.len() > 255
        || rama.chars().any(char::is_control)
        || (rama != "HEAD" && rama.split('/').any(|s| !componente(s, 128)))
    {
        return Err("APPS_REPOSITORIO: ruta inválida".into());
    }
    let cliente = reqwest::Client::builder()
        .user_agent("Quimera-App-Explorer")
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|_| "APPS_GITHUB: no se pudo preparar la consulta")?;
    let rama = if rama == "HEAD" {
        let repo_url = format!("https://api.github.com/repos/{autor}/{nombre}");
        let respuesta = cliente
            .get(repo_url)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
            .map_err(|_| "APPS_GITHUB: no se pudo conectar con GitHub")?;
        if !respuesta.status().is_success() {
            return Err(format!(
                "APPS_GITHUB: GitHub respondió HTTP {}",
                respuesta.status().as_u16()
            ));
        }
        if respuesta.content_length().is_some_and(|n| n > 1024 * 1024) {
            return Err("APPS_GITHUB: respuesta demasiado grande".into());
        }
        let doc: Value = respuesta
            .json()
            .await
            .map_err(|_| "APPS_GITHUB: respuesta inválida")?;
        doc.get("default_branch")
            .and_then(Value::as_str)
            .filter(|r| {
                !r.is_empty()
                    && r.len() <= 255
                    && !r.chars().any(char::is_control)
                    && r.split('/').all(|s| componente(s, 128))
            })
            .ok_or("APPS_GITHUB: GitHub no informó una rama predeterminada")?
            .to_string()
    } else {
        rama.to_string()
    };
    let rama_url = codificar(&rama);
    let url =
        format!("https://api.github.com/repos/{autor}/{nombre}/git/trees/{rama_url}?recursive=1");
    let respuesta = cliente
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "APPS_GITHUB: no se pudo conectar con GitHub")?;
    if !respuesta.status().is_success() {
        return Err(format!(
            "APPS_GITHUB: GitHub respondió HTTP {}",
            respuesta.status().as_u16()
        ));
    }
    if respuesta
        .content_length()
        .is_some_and(|n| n > 4 * 1024 * 1024)
    {
        return Err("APPS_GITHUB: el árbol supera el límite de lectura".into());
    }
    let mut respuesta = respuesta;
    let mut cuerpo = Vec::new();
    while let Some(chunk) = respuesta
        .chunk()
        .await
        .map_err(|_| "APPS_GITHUB: respuesta inválida")?
    {
        if cuerpo.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err("APPS_GITHUB: el árbol supera el límite de lectura".into());
        }
        cuerpo.extend_from_slice(&chunk);
    }
    let datos: Value =
        serde_json::from_slice(&cuerpo).map_err(|_| "APPS_GITHUB: respuesta inválida")?;
    let truncado = datos
        .get("truncated")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let elementos = datos
        .get("tree")
        .and_then(Value::as_array)
        .ok_or("APPS_GITHUB: falta el árbol del repositorio")?;
    let archivos: Vec<_> = elementos.iter().take(500).filter_map(|e| {
        let path = e.get("path")?.as_str()?;
        if path.len() > 500 || path.starts_with('/') || path.split('/').any(|p| p == "..") { return None; }
        Some(json!({"ruta":path,"tipo":e.get("type").and_then(Value::as_str).unwrap_or(""),"tamano":e.get("size").and_then(Value::as_u64)}))
    }).collect();
    Ok(
        json!({"autor":autor,"nombre":nombre,"rama":rama,"sha":datos.get("sha"),"archivos":archivos,"total":elementos.len(),"truncado":truncado || elementos.len()>500,"fuente":"GitHub API","fecha":chrono_fecha()}),
    )
}

async fn leer_archivo(datos: Value) -> Result<Value, String> {
    let autor = datos
        .get("autor")
        .and_then(Value::as_str)
        .ok_or("APPS_REPOSITORIO: falta autor")?;
    let nombre = datos
        .get("nombre")
        .and_then(Value::as_str)
        .ok_or("APPS_REPOSITORIO: falta repositorio")?;
    let rama = datos.get("rama").and_then(Value::as_str).unwrap_or("HEAD");
    let ruta = datos
        .get("ruta")
        .and_then(Value::as_str)
        .ok_or("APPS_RUTA: falta la ruta del archivo")?;
    fn comp(s: &str, max: usize) -> bool {
        !s.is_empty()
            && s.len() <= max
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
            && s != "."
            && s != ".."
    }
    if !comp(autor, 39)
        || !comp(nombre, 100)
        || rama.is_empty()
        || rama.len() > 255
        || rama.chars().any(char::is_control)
        || rama.split('/').any(|s| !comp(s, 128))
        || ruta.len() > 500
        || ruta.starts_with('/')
        || ruta.chars().any(char::is_control)
        || ruta
            .split('/')
            .any(|s| s.is_empty() || s == "." || s == "..")
    {
        return Err("APPS_RUTA: ruta inválida".into());
    }
    let ruta_url = ruta.split('/').map(codificar).collect::<Vec<_>>().join("/");
    let mut url = reqwest::Url::parse(&format!(
        "https://api.github.com/repos/{autor}/{nombre}/contents/{ruta_url}"
    ))
    .map_err(|_| "APPS_GITHUB: URL inválida")?;
    url.query_pairs_mut().append_pair("ref", rama);
    let cliente = reqwest::Client::builder()
        .user_agent("Quimera-App-Explorer")
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|_| "APPS_GITHUB: no se pudo preparar la consulta")?;
    let respuesta = cliente
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "APPS_GITHUB: no se pudo conectar con GitHub")?;
    if !respuesta.status().is_success() {
        return Err(format!(
            "APPS_GITHUB: GitHub respondió HTTP {}",
            respuesta.status().as_u16()
        ));
    }
    if respuesta.content_length().is_some_and(|n| n > 1024 * 1024) {
        return Err("APPS_ARCHIVO: respuesta demasiado grande".into());
    }
    let mut respuesta = respuesta;
    let mut cuerpo = Vec::new();
    while let Some(chunk) = respuesta
        .chunk()
        .await
        .map_err(|_| "APPS_GITHUB: respuesta inválida")?
    {
        if cuerpo.len() + chunk.len() > 1024 * 1024 {
            return Err("APPS_ARCHIVO: respuesta demasiado grande".into());
        }
        cuerpo.extend_from_slice(&chunk);
    }
    let doc: Value =
        serde_json::from_slice(&cuerpo).map_err(|_| "APPS_GITHUB: respuesta inválida")?;
    if doc.get("type").and_then(Value::as_str) != Some("file")
        || doc.get("encoding").and_then(Value::as_str) != Some("base64")
    {
        return Err("APPS_ARCHIVO: GitHub no devolvió un archivo de texto base64".into());
    }
    let contenido_b64 = doc
        .get("content")
        .and_then(Value::as_str)
        .ok_or("APPS_ARCHIVO: contenido ausente")?
        .replace('\n', "");
    if contenido_b64.len() > 100 * 1024 {
        return Err("APPS_ARCHIVO: el archivo supera 64 KiB".into());
    }
    let contenido =
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, contenido_b64)
            .map_err(|_| "APPS_ARCHIVO: base64 inválido")?;
    if contenido.len() > 64 * 1024 {
        return Err("APPS_ARCHIVO: el archivo supera 64 KiB".into());
    }
    let contenido =
        String::from_utf8(contenido).map_err(|_| "APPS_ARCHIVO: el archivo no es texto UTF-8")?;
    Ok(json!({"ruta":ruta,"contenido":contenido,"fuente":"GitHub API","fecha":chrono_fecha()}))
}

fn codificar(texto: &str) -> String {
    let mut salida = String::new();
    for byte in texto.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            salida.push(byte as char);
        } else {
            salida.push_str(&format!("%{byte:02X}"));
        }
    }
    salida
}

fn chrono_fecha() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}
