use std::{
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::Engine;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    objetivos::Objetivo,
    runner::{EjecutorFailClosed, EjecutorMision},
};

const LIMITE: usize = 256 * 1024;
const PROTOCOL: &str = "2025-11-25";

pub fn ejecutar_stdio() -> Result<(), String> {
    let data = std::env::var_os("CASTOR_DATA_DIR")
        .or_else(|| std::env::var_os("ORCHESTOR_DATA_DIR"))
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("Falta CASTOR_DATA_DIR (o ORCHESTOR_DATA_DIR)")?;
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    loop {
        let mut bytes = Vec::with_capacity(1024);
        let mut grande = false;
        let mut eof = false;
        loop {
            let chunk = input.fill_buf().map_err(|e| e.to_string())?;
            if chunk.is_empty() {
                eof = true;
                break;
            }
            let n = chunk
                .iter()
                .position(|b| *b == b'\n')
                .map_or(chunk.len(), |i| i + 1);
            if bytes.len().saturating_add(n) <= LIMITE {
                bytes.extend_from_slice(&chunk[..n]);
            } else {
                grande = true;
            }
            let termina = chunk[n - 1] == b'\n';
            input.consume(n);
            if termina {
                break;
            }
        }
        if eof && bytes.is_empty() && !grande {
            break;
        }
        let line = String::from_utf8_lossy(&bytes);
        if grande {
            let value = error(
                Value::Null,
                -32600,
                "Mensaje JSON demasiado grande (máximo 256 KiB)",
            );
            serde_json::to_writer(&mut stdout, &value).map_err(|e| e.to_string())?;
            stdout.write_all(b"\n").map_err(|e| e.to_string())?;
            stdout.flush().map_err(|e| e.to_string())?;
            continue;
        }
        if serde_json::from_str::<Value>(&line)
            .ok()
            .and_then(|v| v.get("method").and_then(Value::as_str).map(str::to_owned))
            .as_deref()
            == Some("notifications/initialized")
        {
            continue;
        }
        let value = procesar(&data, &line);
        serde_json::to_writer(&mut stdout, &value).map_err(|e| e.to_string())?;
        stdout.write_all(b"\n").map_err(|e| e.to_string())?;
        stdout.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn procesar(data: &Path, raw: &str) -> Value {
    if raw.len() > LIMITE {
        return error(
            Value::Null,
            -32600,
            "Mensaje JSON demasiado grande (máximo 256 KiB)",
        );
    }
    let req: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => return error(Value::Null, -32700, &format!("JSON inválido: {e}")),
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = &req["params"];
    let result: Result<Value, String> = match method {
        "initialize" => Ok(
            json!({"protocolVersion": params["protocolVersion"].as_str().filter(|v| conocido(v)).unwrap_or(PROTOCOL), "capabilities":{"tools":{}}, "serverInfo":{"name":"castor-mcp","version":env!("CARGO_PKG_VERSION")}}),
        ),
        "notifications/initialized" => return Value::Null,
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": herramientas()})),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match llamar(data, name, args) {
                Ok(v) if v.get("_mcp_content").is_some() => {
                    Ok(json!({"content":v["_mcp_content"],"isError":false}))
                }
                Ok(v) => Ok(
                    json!({"content":[{"type":"text","text":serde_json::to_string(&v).unwrap_or_else(|_| "null".into())}]}),
                ),
                Err(e) => Ok(json!({"isError":true,"content":[{"type":"text","text":e}]})),
            }
        }
        _ => return error(id, -32601, "Método JSON-RPC desconocido"),
    };
    match result {
        Ok(v) => json!({"jsonrpc":"2.0","id":id,"result":v}),
        Err(e) => error(id, -32603, &e),
    }
}

fn conocido(v: &str) -> bool {
    matches!(v, "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25")
}
fn error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn herramienta(name: &str, description: &str, schema: Value) -> Value {
    json!({"name":name,"description":description,"inputSchema":schema})
}
fn obj(props: Value, required: &[&str]) -> Value {
    json!({"type":"object","properties":props,"required":required,"additionalProperties":false})
}
fn herramientas() -> Vec<Value> {
    vec![
        herramienta(
            "objetivos_listar",
            "Lista objetivos y estado de tareas.",
            obj(json!({}), &[]),
        ),
        herramienta(
            "objetivo_estado",
            "Lee el estado completo de un objetivo.",
            obj(json!({"id":{"type":"string"}}), &["id"]),
        ),
        herramienta(
            "fase_resultado",
            "Lee resultado de una corrida por UUID.",
            obj(json!({"run_id":{"type":"string"}}), &["run_id"]),
        ),
        herramienta(
            "actividad_corrida",
            "Lee actividad JSONL de una corrida.",
            obj(
                json!({"mision":{"type":"string"},"desde":{"type":"integer","minimum":0}}),
                &["mision"],
            ),
        ),
        herramienta(
            "objetivo_crear",
            "Crea objetivo pausado; los argumentos siguen el contrato NuevoObjetivo.",
            obj(
                json!({
                    "solicitud_id":{"type":"string","format":"uuid"},
                    "titulo":{"type":"string"},
                    "politica":{"type":"object"},
                    "tareas":{"type":"array","items":{"type":"object"}},
                    "cuenta_codex":{"type":["string","null"]}
                }),
                &["solicitud_id", "titulo", "tareas"],
            ),
        ),
        herramienta(
            "objetivo_continuar",
            "Reanuda un objetivo; requiere confirmación explícita.",
            obj(
                json!({"id":{"type":"string"},"confirmado":{"type":"boolean"}}),
                &["id", "confirmado"],
            ),
        ),
        herramienta(
            "objetivo_pausar",
            "Pausa un objetivo.",
            obj(json!({"id":{"type":"string"}}), &["id"]),
        ),
        herramienta(
            "objetivo_cancelar",
            "Cancela un objetivo.",
            obj(json!({"id":{"type":"string"}}), &["id"]),
        ),
        herramienta(
            "tarea_aprobar",
            "Aprueba tarea y autoriza consumo; requiere confirmación.",
            obj(
                json!({"id":{"type":"string"},"tarea":{"type":"string"},"confirmado":{"type":"boolean"}}),
                &["id", "tarea", "confirmado"],
            ),
        ),
        herramienta(
            "integracion_confirmar",
            "Confirma SHA base de integración.",
            obj(
                json!({"id":{"type":"string"},"tarea":{"type":"string"},"base_commit":{"type":"string"}}),
                &["id", "tarea", "base_commit"],
            ),
        ),
        herramienta(
            "tarea_recuperar_ultima",
            "Recupera una entrega parcial verificando el checkpoint; requiere escritura habilitada.",
            obj(json!({"id":{"type":"string"},"tarea":{"type":"string"}}), &["id", "tarea"]),
        ),
        herramienta(
            "captura_pantalla",
            "Captura una ventana nombrada de macOS o una URL local en un navegador headless; requiere CASTOR_MCP_PERMITIR_CAPTURA=1.",
            obj(json!({
                "objetivo":{"oneOf":[
                    {"type":"object","properties":{"tipo":{"const":"ventana"},"app":{"type":"string","minLength":1}},"required":["tipo","app"],"additionalProperties":false},
                    {"type":"object","properties":{"tipo":{"const":"url"},"url":{"type":"string"},"ancho":{"type":"integer","minimum":320,"maximum":3840},"alto":{"type":"integer","minimum":240,"maximum":2400}},"required":["tipo","url"],"additionalProperties":false}
                ]},
                "espera_ms":{"type":"integer","minimum":0,"maximum":10000},
                "ancho":{"type":"integer","minimum":320,"maximum":3840},
                "alto":{"type":"integer","minimum":240,"maximum":2400},
                "etiqueta":{"type":"string","pattern":"^[a-z0-9_-]{1,40}$"}
            }), &["objetivo"]),
        ),
    ]
}

fn llamar(data: &Path, name: &str, args: Value) -> Result<Value, String> {
    let args_size = serde_json::to_vec(&args).map_err(|e| e.to_string())?.len();
    if args_size > LIMITE {
        return Err("Argumentos demasiado grandes (máximo 256 KiB)".into());
    }
    match name {
        "objetivos_listar" => Ok(json!(leer_objetivos(data)?
            .iter()
            .map(resumen)
            .collect::<Vec<_>>())),
        "objetivo_estado" => {
            let id = string(&args, "id")?;
            validar_id_obj(id)?;
            leer_objetivos(data)?
                .into_iter()
                .find(|o| o.id == id)
                .map(|o| resumen(&o))
                .ok_or_else(|| format!("Objetivo '{id}' no encontrado"))
        }
        "fase_resultado" => {
            let id = string(&args, "run_id")?;
            Uuid::parse_str(id).map_err(|_| "run_id debe ser un UUID válido")?;
            let dir = data.join("objetivos-resultados");
            let ruta = dir.join(format!("{id}.json"));
            if !ruta.starts_with(&dir) {
                return Err("Ruta de resultado inválida".into());
            }
            let real_dir = fs::canonicalize(&dir)
                .map_err(|e| format!("No se pudo resolver la carpeta de resultados: {e}"))?;
            let real_path =
                fs::canonicalize(&ruta).map_err(|e| format!("No se pudo leer resultado: {e}"))?;
            if !real_path.starts_with(real_dir) {
                return Err("La ruta del resultado sale de objetivos-resultados".into());
            }
            if fs::metadata(&real_path).map_err(|e| e.to_string())?.len() as usize > LIMITE {
                return Err("Resultado demasiado grande (máximo 256 KiB)".into());
            }
            let bytes =
                fs::read(real_path).map_err(|e| format!("No se pudo leer resultado: {e}"))?;
            let v: Value = serde_json::from_slice(&bytes)
                .map_err(|e| format!("Resultado JSON inválido: {e}"))?;
            Ok(
                json!({"run_id":v["run_id"],"status":v["status"],"reason":v["reason"],"changed_files":v["changed_files"],"file_diffs":v["file_diffs"],"before_capture_id":v["before_capture_id"],"after_capture_id":v["after_capture_id"]}),
            )
        }
        "actividad_corrida" => {
            let mision = string(&args, "mision")?;
            let desde = args
                .get("desde")
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(usize::MAX as u64) as usize;
            serde_json::to_value(crate::actividad_corrida::leer(data, mision, desde)?)
                .map_err(|e| e.to_string())
        }
        "objetivo_crear" => escribir(data, "crear", args),
        "objetivo_continuar" => {
            confirmar(&args)?;
            modificar(data, "continuar", &args, None)
        }
        "objetivo_pausar" => modificar(data, "pausar", &args, None),
        "objetivo_cancelar" => modificar(data, "cancelar", &args, None),
        "tarea_aprobar" => {
            confirmar(&args)?;
            modificar(data, "aprobar_tarea", &args, Some("tarea"))
        }
        "integracion_confirmar" => modificar(data, "confirmar_integracion", &args, Some("tarea")),
        "tarea_recuperar_ultima" => modificar(data, "recuperar_ultima", &args, Some("tarea")),
        "captura_pantalla" => capturar(data, &args),
        _ => Err(format!("Herramienta desconocida: {name}")),
    }
}

fn escribir(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    if std::env::var("CASTOR_MCP_PERMITIR_ESCRITURA").as_deref() != Ok("1") {
        return Err("Servidor de solo lectura. Para permitir cambios, configure CASTOR_MCP_PERMITIR_ESCRITURA=1".into());
    }
    fs::create_dir_all(data).map_err(|e| e.to_string())?;
    let executor: Arc<dyn EjecutorMision> = Arc::new(EjecutorFailClosed);
    crate::autonomia::comando(data,executor,accion,datos).map_err(|e| if e.contains("STORE_LOCKED") { "Castor tiene la carpeta de datos abierta por la app u otro trabajador; cierre la ejecución y vuelva a intentar.".into() } else { e })
}
fn modificar(
    data: &Path,
    accion: &str,
    args: &Value,
    tarea: Option<&str>,
) -> Result<Value, String> {
    let id = string(args, "id")?;
    validar_id_obj(id)?;
    let mut datos = json!({"id":id});
    for key in ["confirmado", "base_commit"] {
        if let Some(v) = args.get(key) {
            datos[key] = v.clone();
        }
    }
    if let Some(k) = tarea {
        datos["tarea"] = Value::String(string(args, k)?.to_owned());
    }
    escribir(data, accion, datos)
}
fn confirmar(args: &Value) -> Result<(), String> {
    if args.get("confirmado") != Some(&Value::Bool(true)) {
        Err(
            "Esta acción consume cuota. El usuario debe confirmarla con \"confirmado\": true."
                .into(),
        )
    } else {
        Ok(())
    }
}
fn string<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    v.get(k)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("Falta argumento válido '{k}'"))
}
fn validar_id_obj(s: &str) -> Result<(), String> {
    Uuid::parse_str(s)
        .map(|_| ())
        .map_err(|_| "id debe ser un UUID válido".into())
}
fn resumen(o: &Objetivo) -> Value {
    json!({"id":o.id,"titulo":o.titulo,"estado":o.estado(),"politica":o.politica,"tareas":o.tareas.iter().map(|t|json!({"id":t.entrada.id,"criterio":t.entrada.criterio,"estado":t.estado,"depende_de":t.entrada.depende_de,"intentos":t.intentos,"intentos_agente":t.intentos_agente,"motivo":t.motivo,"mision":t.mision,"checkpoint":t.checkpoint})).collect::<Vec<_>>(),"avisos":o.avisos,"pausado":o.pausado,"cancelado":o.cancelado})
}

fn capturar(data: &Path, args: &Value) -> Result<Value, String> {
    if std::env::var("CASTOR_MCP_PERMITIR_CAPTURA").as_deref() != Ok("1") {
        return Err(
            "Capturas deshabilitadas. Para permitirlas, configure CASTOR_MCP_PERMITIR_CAPTURA=1"
                .into(),
        );
    }
    let objetivo = args.get("objetivo").ok_or("Falta objetivo")?;
    let espera = args.get("espera_ms").and_then(Value::as_u64).unwrap_or(0);
    if espera > 10_000 {
        return Err("espera_ms debe estar entre 0 y 10000".into());
    }
    let etiqueta = args
        .get("etiqueta")
        .and_then(Value::as_str)
        .unwrap_or("captura");
    if etiqueta.is_empty()
        || etiqueta.len() > 40
        || !etiqueta
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    {
        return Err("etiqueta solo admite [a-z0-9_-] y hasta 40 caracteres".into());
    }
    let dir = data.join("capturas-mcp");
    fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear carpeta de capturas: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = dir.join(format!("{etiqueta}-{stamp}.png"));
    match objetivo.get("tipo").and_then(Value::as_str) {
        Some("url") => {
            let url = string(objetivo, "url")?;
            validar_url_local(url)?;
            let ancho = dimension(args, objetivo, "ancho", 1280, 320, 3840)?;
            let alto = dimension(args, objetivo, "alto", 800, 240, 2400)?;
            let bin = [
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
            ]
            .iter()
            .find(|p| Path::new(p).is_file())
            .ok_or("No se encontró Google Chrome ni Brave en /Applications")?;
            let perfil = dir.join(format!("perfil-{stamp}"));
            fs::create_dir(&perfil).map_err(|e| e.to_string())?;
            let mut comando = Command::new(bin);
            comando
                .arg("--headless=new")
                .arg("--disable-gpu")
                .arg("--no-first-run")
                .arg("--no-default-browser-check");
            // Con presupuesto 0 el navegador no termina de cargar la página: solo se usa si se pidió espera.
            if espera > 0 {
                comando.arg(format!("--virtual-time-budget={espera}"));
            }
            let child = comando
                .arg(format!("--user-data-dir={}", perfil.display()))
                .arg(format!("--screenshot={}", path.display()))
                .arg(format!("--window-size={ancho},{alto}"))
                .arg(url)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            let mut child = match child {
                Ok(child) => child,
                Err(error) => {
                    let _ = fs::remove_dir_all(&perfil);
                    return Err(format!("No se pudo iniciar el navegador: {error}"));
                }
            };
            let inicio = std::time::Instant::now();
            let status = loop {
                if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                    break status;
                }
                if inicio.elapsed() > Duration::from_secs(30) {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = fs::remove_dir_all(&perfil);
                    return Err("La captura excedió el límite de 30 segundos".into());
                }
                thread::sleep(Duration::from_millis(100));
            };
            let _ = fs::remove_dir_all(perfil);
            if !status.success() {
                return Err(format!("El navegador terminó con código {}", status));
            }
        }
        Some("ventana") => {
            #[cfg(target_os = "macos")]
            {
                let app = string(objetivo, "app")?;
                let script = "ObjC.import('CoreGraphics'); var ws=ObjC.deepUnwrap(ObjC.castRefToObject($.CGWindowListCopyWindowInfo(1,0))); var a=ws.filter(x=>x.kCGWindowOwnerName===ARGV[0] && x.kCGWindowIsOnscreen && x.kCGWindowLayer===0).map(x=>({id:x.kCGWindowNumber,area:(x.kCGWindowBounds.Width||0)*(x.kCGWindowBounds.Height||0)})).sort((a,b)=>b.area-a.area); JSON.stringify(a[0]||null)";
                let output = Command::new("/usr/bin/osascript")
                    .args(["-l", "JavaScript", "-e", script, "--", app])
                    .output()
                    .map_err(|e| format!("No se pudo enumerar ventanas de macOS: {e}"))?;
                if !output.status.success() {
                    return Err(format!("No se pudo enumerar ventanas. Comprueba el permiso de Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla: {}", String::from_utf8_lossy(&output.stderr)));
                }
                let window: Value = serde_json::from_slice(&output.stdout)
                    .map_err(|e| format!("No se pudo interpretar la ventana: {e}"))?;
                let id = window.get("id").and_then(Value::as_u64).ok_or_else(|| {
                    format!("La app '{app}' no está abierta o no tiene una ventana visible")
                })?;
                thread::sleep(Duration::from_millis(espera));
                let output = Command::new("/usr/sbin/screencapture")
                    .args([
                        "-l",
                        &id.to_string(),
                        "-o",
                        "-x",
                        path.to_str().ok_or("Ruta PNG inválida")?,
                    ])
                    .output()
                    .map_err(|e| format!("No se pudo ejecutar screencapture: {e}"))?;
                if !output.status.success() {
                    return Err(format!("No se pudo capturar la ventana. Comprueba el permiso de Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla: {}", String::from_utf8_lossy(&output.stderr)));
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                return Err("La captura de ventana solo está disponible en macOS".into());
            }
        }
        _ => return Err("objetivo.tipo debe ser 'ventana' o 'url'".into()),
    }
    let bytes = fs::read(&path).map_err(|e| format!("No se pudo leer PNG de captura: {e}"))?;
    if bytes.len() < 24 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let _ = fs::remove_file(&path);
        return Err("El navegador no produjo una captura PNG válida".into());
    }
    let bytes_len = bytes.len();
    let image = (bytes_len <= 5 * 1024 * 1024).then(|| json!({"type":"image","mimeType":"image/png","data":base64::engine::general_purpose::STANDARD.encode(&bytes)}));
    let ancho = u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as u64;
    let alto = u32::from_be_bytes(bytes[20..24].try_into().unwrap()) as u64;
    let content = image.into_iter().chain(std::iter::once(json!({"type":"text","text":format!("{} × {} px; {} bytes; {}", ancho, alto, bytes_len, if bytes_len > 5*1024*1024 { format!("PNG supera 5 MiB; guardado en {}", path.display()) } else { format!("Guardado en {}", path.display()) })}))).collect::<Vec<_>>();
    let _ = recortar_capturas(&dir);
    Ok(json!({"_mcp_content":content}))
}

fn dimension(
    args: &Value,
    objetivo: &Value,
    key: &str,
    default: u64,
    min: u64,
    max: u64,
) -> Result<u64, String> {
    let n = args
        .get(key)
        .or_else(|| objetivo.get(key))
        .and_then(Value::as_u64)
        .unwrap_or(default);
    if !(min..=max).contains(&n) {
        return Err(format!("{key} debe estar entre {min} y {max}"));
    }
    Ok(n)
}
fn validar_url_local(url: &str) -> Result<(), String> {
    let (scheme, rest) = url
        .split_once("://")
        .ok_or("URL inválida: solo se permiten http:// o https:// locales")?;
    if !matches!(scheme, "http" | "https") {
        return Err("URL inválida: solo se permiten http:// o https:// locales".into());
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let local_authority = ["localhost", "127.0.0.1", "[::1]"].iter().any(|host| {
        authority == *host
            || authority
                .strip_prefix(&format!("{host}:"))
                .is_some_and(|port| {
                    !port.is_empty()
                        && port.bytes().all(|b| b.is_ascii_digit())
                        && port.parse::<u16>().is_ok()
                })
    });
    if !local_authority {
        return Err(
            "Por seguridad, solo se permiten URLs locales: localhost, 127.0.0.1 o [::1]".into(),
        );
    }
    Ok(())
}
fn recortar_capturas(dir: &Path) -> Result<(), String> {
    let mut files = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
        .collect::<Vec<_>>();
    files.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
    for e in files.into_iter().rev().skip(50) {
        fs::remove_file(e.path()).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn leer_objetivos(data: &Path) -> Result<Vec<Objetivo>, String> {
    let p = data.join("objetivos.json");
    if !p.exists() {
        return Ok(vec![]);
    }
    if fs::metadata(&p).map_err(|e| e.to_string())?.len() as usize > LIMITE {
        return Err("objetivos.json supera el máximo de lectura de 256 KiB".into());
    }
    let bytes = fs::read(p).map_err(|e| format!("No se pudo leer objetivos.json: {e}"))?;
    let doc: Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("objetivos.json inválido: {e}"))?;
    serde_json::from_value(doc.get("objetivos").cloned().unwrap_or_else(|| json!([])))
        .map_err(|e| format!("Almacén de objetivos inválido: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protocolo_y_errores() {
        let d = std::env::temp_dir();
        assert_eq!(
            procesar(
                &d,
                r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#
            )["result"]["protocolVersion"],
            "2025-06-18"
        );
        assert!(
            procesar(&d, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)["result"]["tools"]
                .is_array()
        );
        assert_eq!(
            procesar(&d, r#"{"id":3,"method":"nope"}"#)["error"]["code"],
            -32601
        );
        assert_eq!(procesar(&d, "{")["error"]["code"], -32700);
        assert_eq!(
            procesar(&d, &" ".repeat(LIMITE + 1))["error"]["code"],
            -32600
        );
        assert!(llamar(&d, "fase_resultado", json!({"run_id":"../../escape"})).is_err());
    }

    #[test]
    fn captura_valida_destino_parametros_y_permiso() {
        assert!(validar_url_local("http://localhost:5173/").is_ok());
        assert!(validar_url_local("https://127.0.0.1:8443/").is_ok());
        assert!(validar_url_local("http://[::1]:5173/").is_ok());
        assert!(validar_url_local("http://example.com/").is_err());
        assert!(validar_url_local("http://localhost.example.com/").is_err());
        assert!(validar_url_local("http://[::1]evil/").is_err());
        assert!(validar_url_local("file:///etc/passwd").is_err());
        assert!(validar_url_local("data:text/html,x").is_err());
        assert!(validar_url_local("javascript:alert(1)").is_err());
        assert!(dimension(&json!({"ancho":319}), &json!({}), "ancho", 1280, 320, 3840).is_err());
        assert!(dimension(&json!({}), &json!({"alto":2401}), "alto", 800, 240, 2400).is_err());
        let args = json!({"objetivo":{"tipo":"url","url":"http://localhost"},"espera_ms":10001});
        assert!(capturar(&std::env::temp_dir(), &args)
            .unwrap_err()
            .contains("CASTOR_MCP_PERMITIR_CAPTURA=1"));
        assert!(llamar(
            &std::env::temp_dir(),
            "captura_pantalla",
            json!({"objetivo":{"tipo":"url","url":"http://localhost"},"etiqueta":"Bad label"})
        )
        .is_err());
    }
}
