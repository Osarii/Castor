use std::{
    collections::HashMap,
    fs,
    io::{self, BufRead, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::Engine;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    objetivos::Objetivo,
    runner::{EjecutorFailClosed, EjecutorMision},
};

mod ejecutor_real;
use crate::misiones_activas::MisionesActivas;
use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};

const LIMITE: usize = 256 * 1024;
const PROTOCOL: &str = "2025-11-25";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModoEjecucion {
    FailClosed,
    Real,
}

fn modo_ejecucion() -> (ModoEjecucion, Option<&'static str>) {
    match std::env::var("CASTOR_MCP_EJECUTOR").as_deref() {
        Ok("real") if std::env::var("CASTOR_MCP_PERMITIR_ESCRITURA").as_deref() == Ok("1") => (ModoEjecucion::Real, None),
        Ok("real") => (ModoEjecucion::FailClosed, Some("CASTOR_MCP_EJECUTOR=real requiere CASTOR_MCP_PERMITIR_ESCRITURA=1; el MCP está en fail_closed.")),
        Ok("fail_closed") | Err(_) => (ModoEjecucion::FailClosed, None),
        _ => (ModoEjecucion::FailClosed, Some("CASTOR_MCP_EJECUTOR inválido; el MCP está en fail_closed.")),
    }
}

type ControlWorker = Arc<(Mutex<u64>, Condvar)>;
type Cancelaciones = Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>;
type Solicitudes = Arc<Mutex<Vec<JoinHandle<()>>>>;

#[derive(Clone)]
struct ServidorMcp {
    ejecutor: Arc<dyn EjecutorMision>,
    activos: Arc<MisionesActivas>,
    trabajadores: Arc<Mutex<HashMap<String, ControlWorker>>>,
}
impl ServidorMcp {
    fn nuevo(ejecutor: Arc<dyn EjecutorMision>) -> Self {
        Self { ejecutor, activos: Arc::new(MisionesActivas::nueva(1)), trabajadores: Arc::new(Mutex::new(HashMap::new())) }
    }
    fn configurado() -> Self {
        let ejecutor: Arc<dyn EjecutorMision> = if modo_ejecucion().0 == ModoEjecucion::Real {
            Arc::new(ejecutor_real::EjecutorReal::nuevo(std::env::var_os("CASTOR_DATA_DIR").or_else(|| std::env::var_os("ORCHESTOR_DATA_DIR")).unwrap_or_default().into()))
        } else { Arc::new(EjecutorFailClosed) };
        Self::nuevo(ejecutor)
    }
}

pub fn ejecutar_stdio() -> Result<(), String> {
    let data = std::env::var_os("CASTOR_DATA_DIR")
        .or_else(|| std::env::var_os("ORCHESTOR_DATA_DIR"))
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or("Falta CASTOR_DATA_DIR (o ORCHESTOR_DATA_DIR)")?;
    ejecutar_stdio_con_servidor(data, ServidorMcp::configurado())
}

fn ejecutar_stdio_con_servidor(data: PathBuf, servidor: ServidorMcp) -> Result<(), String> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let cancelaciones: Cancelaciones = Arc::new(Mutex::new(HashMap::new()));
    let solicitudes: Solicitudes = Arc::new(Mutex::new(Vec::new()));
    let stdout = Arc::new(Mutex::new(()));
    let senal = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    {
        let s = senal.clone();
        unsafe { libc::signal(libc::SIGTERM, manejar_senal as *const () as libc::sighandler_t); libc::signal(libc::SIGINT, manejar_senal as *const () as libc::sighandler_t); }
        SIGNAL.store(Arc::as_ptr(&s) as *mut AtomicBool, Ordering::SeqCst);
    }
    loop {
        if senal.load(Ordering::SeqCst) { break; }
        let mut bytes = Vec::with_capacity(1024);
        let mut grande = false;
        let mut eof = false;
        loop {
            let chunk = match input.fill_buf() {
                Ok(c) => c,
                // Una señal interrumpe la lectura: se sale por la ruta normal para cancelar y esperar a los hilos.
                Err(e) if e.kind() == io::ErrorKind::Interrupted && senal.load(Ordering::SeqCst) => {
                    eof = true;
                    break;
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e.to_string()),
            };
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
            let _guard = stdout.lock().unwrap_or_else(|e| e.into_inner());
            let mut out = io::stdout().lock();
            serde_json::to_writer(&mut out, &value).map_err(|e| e.to_string())?;
            out.write_all(b"\n").map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
            continue;
        }
        let request: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        if request.get("method").and_then(Value::as_str) == Some("notifications/initialized") {
            continue;
        }
        if request.get("method").and_then(Value::as_str) == Some("notifications/cancelled") {
            if let Some(id) = request.pointer("/params/requestId").map(Value::to_string) {
                if let Some(cancel) = cancelaciones
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .get(&id)
                {
                    cancel.store(true, std::sync::atomic::Ordering::SeqCst);
                }
            }
            continue;
        }
        if request.pointer("/params/name").and_then(Value::as_str) != Some("objetivo_esperar") {
            let value = procesar_con_servidor(&data, &line, None, &servidor);
            let _guard = stdout.lock().unwrap_or_else(|e| e.into_inner());
            let mut writer = io::stdout().lock();
            serde_json::to_writer(&mut writer, &value).map_err(|e| e.to_string())?;
            writer.write_all(b"\n").map_err(|e| e.to_string())?;
            writer.flush().map_err(|e| e.to_string())?;
            continue;
        }
        let id = request.get("id").map(|v| v.to_string()).unwrap_or_default();
        let cancelada = Arc::new(std::sync::atomic::AtomicBool::new(false));
        cancelaciones
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id.clone(), cancelada.clone());
        let thread_output = stdout.clone();
        let thread_cancels = cancelaciones.clone();
        let thread_data = data.clone();
        let thread_server = servidor.clone();
        let line = line.into_owned();
        let handle = thread::spawn(move || {
            let value = procesar_con_servidor(&thread_data, &line, Some(&cancelada), &thread_server);
            let _guard = thread_output.lock().unwrap_or_else(|e| e.into_inner());
            let mut writer = io::stdout().lock();
            let _ = serde_json::to_writer(&mut writer, &value);
            let _ = writer.write_all(b"\n");
            let _ = writer.flush();
            thread_cancels
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&id);
        });
        solicitudes
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(handle);
    }
    #[cfg(unix)]
    {
        SIGNAL.store(std::ptr::null_mut(), Ordering::SeqCst);
        unsafe { libc::signal(libc::SIGTERM, libc::SIG_DFL); libc::signal(libc::SIGINT, libc::SIG_DFL); }
    }
    let cancels = cancelaciones.lock().unwrap_or_else(|e| e.into_inner());
    for cancel in cancels.values() {
        cancel.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    drop(cancels);
    servidor.activos.cerrar();
    for handle in solicitudes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .drain(..)
    {
        let _ = handle.join();
    }
    let controles: Vec<_> = servidor.trabajadores
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values()
        .cloned()
        .collect();
    for control in controles {
        let mut version = control.0.lock().unwrap_or_else(|e| e.into_inner());
        *version += 1;
        control.1.notify_all();
    }
    while !servidor.trabajadores
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_empty()
    {
        thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

#[cfg(unix)]
static SIGNAL: std::sync::atomic::AtomicPtr<AtomicBool> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());
#[cfg(unix)]
extern "C" fn manejar_senal(_: libc::c_int) {
    let p = SIGNAL.load(Ordering::SeqCst);
    if !p.is_null() { unsafe { (*p).store(true, Ordering::SeqCst); } }
}

pub fn procesar(data: &Path, raw: &str) -> Value {
    procesar_con_servidor(data, raw, None, &ServidorMcp::configurado())
}

fn procesar_con_servidor(data: &Path, raw: &str, cancelada: Option<&AtomicBool>, servidor: &ServidorMcp) -> Value {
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
            json!({"protocolVersion": params["protocolVersion"].as_str().filter(|v| conocido(v)).unwrap_or(PROTOCOL), "capabilities":{"tools":{}}, "serverInfo":{"name":"castor-mcp","version":env!("CARGO_PKG_VERSION")},"_meta":{"warning":modo_ejecucion().1}}),
        ),
        "notifications/initialized" => return Value::Null,
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": herramientas(),"_meta":{"warning":modo_ejecucion().1}})),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match llamar_con_servidor(data, name, args, cancelada, servidor) {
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
        herramienta("objetivo_esperar", "Espera un cambio de estado o hasta timeout_s (1..=120; predeterminado 30).", obj(json!({"id":{"type":"string"},"timeout_s":{"type":"integer","minimum":1,"maximum":120}}), &["id"])),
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
            "Crea objetivo pausado (contrato NuevoObjetivo). Ejemplo: {\"solicitud_id\":\"<uuid v4>\",\"titulo\":\"T\",\"tareas\":[{\"id\":\"principal\",\"criterio\":\"texto\",\"revision_manual\":true,\"variantes\":[{\"agente\":\"codex\",\"manifiesto\":{\"schema\":\"orchestor.mission/v1\",\"project\":{\"id\":\"p\",\"repo\":\"/ruta/abs/repo\",\"base_commit\":\"<sha HEAD de 40 hex>\",\"test_command\":\"python3 -m unittest\"},\"objective\":\"texto\",\"assignments\":[{\"id\":\"a\",\"agent\":\"codex\",\"write_scope\":[\"src/saludo.py\"]}],\"authorized_files\":[\"src/saludo.py\"],\"budget\":{\"max_provider_invocations\":3,\"max_repairs\":0}}}]}]}. Los archivos de write_scope deben empezar por src/, tests/, workflows/ o docs/. El repo debe ser git y base_commit su HEAD.",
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
        herramienta("ui_snapshot", "Lee título, URL y elementos interactivos visibles de la ventana de Castor; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({}), &[])),
        herramienta("ui_click", "Activa un elemento del último ui_snapshot; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"ref":{"type":"string","minLength":1,"maxLength":32}}), &["ref"])),
        herramienta("ui_escribir", "Escribe en un campo por referencia; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"ref":{"type":"string","minLength":1,"maxLength":32},"texto":{"type":"string","maxLength":10000},"enviar":{"type":"boolean"}}), &["ref","texto"])),
        herramienta("ui_tecla", "Envía una tecla a la ventana; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"tecla":{"type":"string","minLength":1,"maxLength":32}}), &["tecla"])),
        herramienta("ui_esperar", "Espera texto visible hasta timeout_ms (1..=30000); requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"texto":{"type":"string","minLength":1,"maxLength":1000},"timeout_ms":{"type":"integer","minimum":1,"maximum":30000}}), &["texto"])),
        herramienta("ui_texto", "Lee el texto visible de la ventana; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({}), &[])),
    ]
}

fn llamar_con_servidor(data: &Path, name: &str, args: Value, cancelada: Option<&AtomicBool>, servidor: &ServidorMcp) -> Result<Value, String> {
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
        "objetivo_esperar" => esperar(data, &args, cancelada, servidor),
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
        "objetivo_crear" => {
            if modo_ejecucion().0 == ModoEjecucion::Real {
                validar_repo_nuevo(&args)?;
            }
            escribir(data, "crear", args)
        }
        "objetivo_continuar" => {
            confirmar(&args)?;
            if servidor.trabajadores.lock().unwrap_or_else(|e| e.into_inner()).contains_key(string(&args, "id")?) {
                let objetivo = leer_objetivos(data)?.into_iter().find(|o| o.id == string(&args, "id").unwrap()).ok_or_else(|| "Objetivo no encontrado".to_string())?;
                return Ok(con_aviso_ejecucion(resumen(&objetivo)));
            }
            let result = modificar(data, "continuar", &args, None)?;
            if modo_ejecucion().0 == ModoEjecucion::Real {
                lanzar(data, string(&args, "id")?, servidor)?;
            }
            Ok(con_aviso_ejecucion(result))
        }
        "objetivo_pausar" => modificar(data, "pausar", &args, None),
        "objetivo_cancelar" => {
            let result = modificar(data, "cancelar", &args, None)?;
            cancelar_objetivo(data, string(&args, "id")?, servidor);
            Ok(con_aviso_ejecucion(result))
        }
        "tarea_aprobar" => {
            confirmar(&args)?;
            let result = modificar(data, "aprobar_tarea", &args, Some("tarea"))?;
            if modo_ejecucion().0 == ModoEjecucion::Real {
                lanzar(data, string(&args, "id")?, servidor)?;
            }
            Ok(con_aviso_ejecucion(result))
        }
        "integracion_confirmar" => modificar(data, "confirmar_integracion", &args, Some("tarea")),
        "tarea_recuperar_ultima" => {
            let result = modificar(data, "recuperar_ultima", &args, Some("tarea"))?;
            if modo_ejecucion().0 == ModoEjecucion::Real {
                lanzar(data, string(&args, "id")?, servidor)?;
            }
            Ok(con_aviso_ejecucion(result))
        }
        "captura_pantalla" => capturar(data, &args),
        "ui_snapshot" | "ui_click" | "ui_escribir" | "ui_tecla" | "ui_esperar" | "ui_texto" => ui_llamar(data, name, &args),
        _ => Err(format!("Herramienta desconocida: {name}")),
    }
}

const UI_MAX_RESPUESTA: usize = 128 * 1024;

fn ui_llamar(data: &Path, name: &str, args: &Value) -> Result<Value, String> {
    if std::env::var("CASTOR_MCP_PERMITIR_UI").as_deref() != Ok("1") {
        return Err("Acceso a UI denegado. Configure CASTOR_MCP_PERMITIR_UI=1 para habilitarlo".into());
    }
    let accion = match name {
        "ui_snapshot" => json!({"accion":"snapshot"}),
        "ui_click" => json!({"accion":"click","ref":ui_ref(args)?}),
        "ui_escribir" => {
            let texto = args.get("texto").and_then(Value::as_str).ok_or("Falta argumento válido 'texto'")?;
            if texto.len() > 10_000 { return Err("texto supera 10000 bytes".into()); }
            json!({"accion":"escribir","ref":ui_ref(args)?,"texto":texto,"enviar":args.get("enviar").and_then(Value::as_bool).unwrap_or(false)})
        }
        "ui_tecla" => {
            let tecla=string(args,"tecla")?;
            if tecla.len()>32 || !tecla.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') { return Err("tecla inválida".into()); }
            json!({"accion":"tecla","tecla":tecla})
        }
        "ui_esperar" => {
            let texto=string(args,"texto")?;
            if texto.len()>1000 { return Err("texto supera 1000 bytes".into()); }
            let timeout=args.get("timeout_ms").and_then(Value::as_u64).unwrap_or(5000);
            if !(1..=30_000).contains(&timeout) { return Err("timeout_ms debe estar entre 1 y 30000".into()); }
            json!({"accion":"esperar","texto":texto,"timeout_ms":timeout})
        }
        "ui_texto" => json!({"accion":"texto"}),
        _ => unreachable!(),
    };
    let config = data.join("ui-bridge.json");
    let metadata=fs::metadata(&config).map_err(|e| format!("No se encontró el puente de UI (ui-bridge.json): {e}"))?;
    if metadata.len()>4096 { return Err("ui-bridge.json supera 4096 bytes".into()); }
    let cfg: Value=serde_json::from_slice(&fs::read(&config).map_err(|e|e.to_string())?).map_err(|e|format!("ui-bridge.json inválido: {e}"))?;
    let port=cfg.get("puerto").and_then(Value::as_u64).filter(|p| (1..=65535).contains(p)).ok_or("Puerto inválido en ui-bridge.json")? as u16;
    let token=cfg.get("token").and_then(Value::as_str).filter(|s|s.len()==32 && s.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("Token inválido en ui-bridge.json")?;
    let socket=("127.0.0.1",port).to_socket_addrs().map_err(|e|e.to_string())?.next().ok_or("No se pudo resolver localhost")?;
    if !socket.ip().is_loopback() { return Err("El puente UI solo admite localhost".into()); }
    let mut stream=TcpStream::connect_timeout(&socket,Duration::from_secs(2)).map_err(|e|format!("No se pudo conectar al puente de UI en localhost:{port}: {e}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e|e.to_string())?;
    stream.set_write_timeout(Some(Duration::from_secs(2))).map_err(|e|e.to_string())?;
    let body=serde_json::to_vec(&accion).map_err(|e|e.to_string())?;
    write!(stream,"POST /ui HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).and_then(|_|stream.write_all(&body)).map_err(|e|e.to_string())?;
    let mut response=Vec::new();
    (&mut stream).take((UI_MAX_RESPUESTA+8192) as u64).read_to_end(&mut response).map_err(|e|format!("Error leyendo puente UI: {e}"))?;
    if response.len()>=UI_MAX_RESPUESTA+8192 { return Err("Respuesta del puente UI demasiado grande".into()); }
    let split=response.windows(4).position(|w|w==b"\r\n\r\n").ok_or("Respuesta HTTP inválida del puente UI")?;
    let head=std::str::from_utf8(&response[..split]).map_err(|_|"Cabecera HTTP inválida")?;
    let status=head.lines().next().unwrap_or("");
    if status.contains(" 401 ") { return Err("El puente UI rechazó el token (HTTP 401)".into()); }
    if !status.contains(" 200 ") { return Err(format!("El puente UI respondió HTTP {}",status.split_whitespace().nth(1).unwrap_or("inválido"))); }
    let raw_payload=&response[split+4..];
    let payload=if head.to_ascii_lowercase().contains("transfer-encoding: chunked") { ui_dechunk(raw_payload)? } else { raw_payload.to_vec() };
    if payload.len()>UI_MAX_RESPUESTA { return Err("Respuesta del puente UI supera 128 KiB".into()); }
    let result:Value=serde_json::from_slice(&payload).map_err(|e|format!("JSON inválido del puente UI: {e}"))?;
    if result.get("ok") != Some(&Value::Bool(true)) { return Err(result.get("error").and_then(Value::as_str).unwrap_or("El puente UI indicó un error").to_owned()); }
    Ok(result)
}

    fn ui_dechunk(mut bytes: &[u8]) -> Result<Vec<u8>,String> {
    let mut out=Vec::new();
    loop {
        let end=bytes.windows(2).position(|w|w==b"\r\n").ok_or("Respuesta HTTP chunked inválida")?;
        let line=std::str::from_utf8(&bytes[..end]).map_err(|_|"Respuesta HTTP chunked inválida")?;
        let size=usize::from_str_radix(line.split(';').next().unwrap_or(""),16).map_err(|_|"Tamaño chunk inválido")?;
        bytes=&bytes[end+2..];
        if size==0 { return Ok(out); }
        if out.len().saturating_add(size)>UI_MAX_RESPUESTA || bytes.len()<size+2 || &bytes[size..size+2]!=b"\r\n" { return Err("Respuesta del puente UI demasiado grande o incompleta".into()); }
        out.extend_from_slice(&bytes[..size]); bytes=&bytes[size+2..];
    }
}

fn ui_ref(args: &Value) -> Result<&str,String> {
    let r=string(args,"ref")?;
    if r.len()>32 || !r.starts_with('e') || !r[1..].bytes().all(|b| b.is_ascii_alphanumeric()) { return Err("ref debe ser una referencia válida de ui_snapshot".into()); }
    Ok(r)
}

#[cfg(test)]
fn llamar(data: &Path, name: &str, args: Value) -> Result<Value, String> {
    llamar_con_servidor(data, name, args, None, &ServidorMcp::configurado())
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

fn validar_repo_nuevo(args: &Value) -> Result<(), String> {
    let permitidos = std::env::var("CASTOR_MCP_REPOS_PERMITIDOS").unwrap_or_default();
    let solicitud: crate::objetivos::NuevoObjetivo =
        serde_json::from_value(args.clone()).map_err(|e| format!("NuevoObjetivo inválido: {e}"))?;
    solicitud.validar()?;
    for tarea in &solicitud.tareas {
        for variante in &tarea.variantes {
            let repo = variante
                .manifiesto
                .pointer("/project/repo")
                .and_then(Value::as_str)
                .ok_or("La tarea no declara project.repo")?;
            let ruta = fs::canonicalize(repo)
                .map_err(|e| format!("No se pudo resolver el repo permitido: {e}"))?;
            let permitido = permitidos
                .split(':')
                .filter(|p| Path::new(p).is_absolute())
                .filter_map(|p| fs::canonicalize(p).ok())
                .any(|p| ruta.starts_with(p));
            if !permitido {
                return Err(format!("Repo no permitido para modo real: {repo}"));
            }
        }
    }
    Ok(())
}

fn lanzar(data: &Path, id: &str, servidor: &ServidorMcp) -> Result<(), String> {
    let control = {
        let mut activos = servidor.trabajadores.lock().unwrap_or_else(|e| e.into_inner());
        if activos.contains_key(id) {
            return Ok(());
        }
        let control = Arc::new((Mutex::new(0), Condvar::new()));
        activos.insert(id.to_owned(), control.clone());
        control
    };
    let data = data.to_path_buf();
    let id = id.to_owned();
    let id_thread = id.clone();
    let servidor = servidor.clone();
    let registro = servidor.trabajadores.clone();
    let registro_thread = registro.clone();
    if let Err(e) = thread::Builder::new()
        .name("castor-mcp-objetivo".into())
        .spawn(move || {
            let mut store = StorePorOperacion::nuevo(data.clone());
            let ejecutor = servidor.ejecutor.clone();
            let misiones = &servidor.activos;
            while let Ok(previo) = store.obtener(&id_thread) {
                if previo.pausado
                    || previo.cancelado
                    || previo.vencido
                    || matches!(
                        previo.estado(),
                        crate::objetivos::EstadoObjetivo::Verificado
                            | crate::objetivos::EstadoObjetivo::Bloqueado
                    )
                {
                    break;
                }
                match crate::autonomia::paso_objetivo(
                    &mut store, ejecutor.as_ref(), &data, misiones, &id_thread,
                ) {
                    Ok(true) => {
                        let mut version = control.0.lock().unwrap_or_else(|e| e.into_inner());
                        *version += 1;
                        control.1.notify_all();
                        drop(version);
                        thread::sleep(Duration::from_millis(100));
                    }
                    Ok(false) => break,
                    Err(error) => {
                        let _ = store.cambiar(&id_thread, "fallo_despacho", &mut |o| {
                            o.pausado = true;
                            if o.avisos.len() < 100 {
                                o.avisos.push(format!("Despacho detenido: {error}"));
                            }
                            Ok(())
                        });
                        break;
                    }
                }
            }
            registro_thread
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&id_thread);
            let mut version = control.0.lock().unwrap_or_else(|e| e.into_inner());
            *version += 1;
            control.1.notify_all();
        })
    {
        registro
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&id);
        return Err(format!("No se pudo iniciar el trabajador: {e}"));
    }
    Ok(())
}

fn cancelar_objetivo(data: &Path, id: &str, servidor: &ServidorMcp) {
    if let Ok(o) = StorePorOperacion::nuevo(data.to_path_buf()).obtener(id) {
        for tarea in o.tareas {
            if let Some(mision) = tarea.mision {
                servidor.activos.cancelar(&mision);
            }
        }
    }
    let control = servidor.trabajadores
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(id)
        .cloned();
    if let Some(control) = control {
        let mut v = control.0.lock().unwrap_or_else(|e| e.into_inner());
        *v += 1;
        control.1.notify_all();
    }
}

fn esperar(
    data: &Path,
    args: &Value,
    cancelada: Option<&std::sync::atomic::AtomicBool>,
    servidor: &ServidorMcp,
) -> Result<Value, String> {
    let id = string(args, "id")?;
    validar_id_obj(id)?;
    let inicial = leer_objetivos(data)?
        .into_iter()
        .find(|o| o.id == id)
        .ok_or_else(|| format!("Objetivo '{id}' no encontrado"))?;
    let timeout = args.get("timeout_s").and_then(Value::as_u64).unwrap_or(30);
    if !(1..=120).contains(&timeout) {
        return Err("timeout_s debe estar entre 1 y 120".into());
    }
    let control = servidor.trabajadores
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(id)
        .cloned();
    let fin = std::time::Instant::now() + Duration::from_secs(timeout);
    let mut inicial = inicial;
    let mut version = control.as_ref().map(|c| c.0.lock().unwrap_or_else(|e| e.into_inner()));
    loop {
        if cancelada.is_some_and(|c| c.load(std::sync::atomic::Ordering::SeqCst)) {
            return Err("Espera cancelada por el cliente".into());
        }
        let actual = leer_objetivos(data)?.into_iter().find(|o| o.id == id).ok_or_else(|| format!("Objetivo '{id}' no encontrado"))?;
        if actual.estado() != inicial.estado() || actual.tareas != inicial.tareas || actual.avisos != inicial.avisos { inicial = actual; break; }
        let queda = fin.saturating_duration_since(std::time::Instant::now());
        if queda.is_zero() {
            break;
        }
        if let Some(control) = &control {
            let guard = version.take().unwrap();
            let (v, _) = control.1.wait_timeout(guard, queda.min(Duration::from_millis(100))).unwrap_or_else(|e| e.into_inner());
            version = Some(v);
        } else { thread::sleep(queda.min(Duration::from_millis(100))); }
    }
    Ok(resumen(&leer_objetivos(data)?.into_iter().find(|o| o.id == id).unwrap_or(inicial)))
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
fn con_aviso_ejecucion(mut resultado: Value) -> Value {
    if let Some(obj) = resultado.as_object_mut() {
        obj.insert(
            "aviso".into(),
            Value::String(
                "El objetivo está ejecutándose en segundo plano; consulte objetivo_esperar.".into(),
            ),
        );
    }
    resultado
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
                .arg("--no-proxy-server")
                .arg("--no-first-run")
                .arg("--no-default-browser-check")
                // El perfil es temporal: no hay nada que cifrar, y sin esto macOS abre el aviso
                // «No se encuentra un llavero para guardar el navegador».
                .arg("--use-mock-keychain")
                .arg("--password-store=basic");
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
                    break Some(status);
                }
                if fs::metadata(&path).is_ok_and(|m| m.len() > 8) {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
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
            if let Some(status) = status.filter(|s| !s.success()) {
                return Err(format!("El navegador terminó con código {}", status));
            }
            let png = fs::read(&path).map_err(|e| format!("No se pudo leer la captura: {e}"))?;
            if !png.starts_with(b"\x89PNG\r\n\x1a\n") {
                return Err("El navegador no generó una captura PNG válida".into());
            }
        }
        Some("ventana") => {
            #[cfg(target_os = "macos")]
            {
                let app = string(objetivo, "app")?;
                let script = format!("var APP={};ObjC.import('CoreGraphics'); var ws=ObjC.deepUnwrap(ObjC.castRefToObject($.CGWindowListCopyWindowInfo(1,0))); var a=ws.filter(x=>x.kCGWindowOwnerName===APP && x.kCGWindowIsOnscreen && x.kCGWindowLayer===0).map(x=>({{id:x.kCGWindowNumber,area:(x.kCGWindowBounds.Width||0)*(x.kCGWindowBounds.Height||0)}})).sort((a,b)=>b.area-a.area); JSON.stringify(a[0]||null)", serde_json::to_string(&app).unwrap_or_default());
                let output = Command::new("/usr/bin/osascript")
                    .args(["-l", "JavaScript", "-e", &script])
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
    use crate::mission::{
        AsignacionMision, ManifiestoMision, PresupuestoManifiesto, MISSION_SCHEMA,
    };
    use std::sync::{MutexGuard, OnceLock};

    static ENTORNO: OnceLock<Mutex<()>> = OnceLock::new();

    fn entorno() -> MutexGuard<'static, ()> {
        ENTORNO
            .get_or_init(|| Mutex::new(()))
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    fn puente_falso(data: &Path, status: u16, registro: Arc<Mutex<Vec<Value>>>) -> u16 {
        use std::net::TcpListener;
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let port=listener.local_addr().unwrap().port();
        fs::write(data.join("ui-bridge.json"),json!({"puerto":port,"token":"0123456789abcdef0123456789abcdef"}).to_string()).unwrap();
        let requests=if status==200 {6} else {1};
        thread::spawn(move || { for _ in 0..requests {
            let (mut stream,_)=listener.accept().unwrap();
            let mut req=Vec::new(); let mut buf=[0;1024]; let mut header_end=None; let mut content_len=0usize;
            loop { let n=stream.read(&mut buf).unwrap(); if n==0 {break} req.extend_from_slice(&buf[..n]);
                if header_end.is_none() { if let Some(i)=req.windows(4).position(|w|w==b"\r\n\r\n") { header_end=Some(i+4); let h=String::from_utf8_lossy(&req[..i]); content_len=h.lines().find_map(|l|l.to_ascii_lowercase().strip_prefix("content-length: ").and_then(|v|v.parse().ok())).unwrap_or(0); } }
                if header_end.is_some_and(|i|req.len()>=i+content_len){break}
            }
            let i=header_end.unwrap(); let auth=String::from_utf8_lossy(&req[..i]).contains("Bearer 0123456789abcdef0123456789abcdef");
            let body:Value=serde_json::from_slice(&req[i..i+content_len]).unwrap(); registro.lock().unwrap().push(body.clone());
            let (code,payload)=if !auth {(401,json!({"ok":false,"error":"no autorizado"}))} else {(status,json!({"ok":true,"accion":body["accion"],"titulo":"Castor","url":"http://localhost/","elementos":[],"texto":"visible"}))};
            let payload=payload.to_string(); write!(stream,"HTTP/1.1 {code} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",if code==200{"OK"}else{"Unauthorized"},payload.len()).unwrap();
        }}); port
    }

    #[test]
    fn herramientas_ui_envian_acciones_y_validan_permiso_y_puente() {
        let _guard=entorno(); let data=std::env::temp_dir().join(format!("mcp-ui-{}",Uuid::new_v4())); fs::create_dir_all(&data).unwrap();
        let registro=Arc::new(Mutex::new(Vec::new())); puente_falso(&data,200,registro.clone());
        std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
        assert!(llamar(&data,"ui_texto",json!({})).unwrap_err().contains("CASTOR_MCP_PERMITIR_UI=1"));
        std::env::set_var("CASTOR_MCP_PERMITIR_UI","1");
        for (name,args) in [
            ("ui_snapshot",json!({})),
            ("ui_click",json!({"ref":"e1"})),
            ("ui_escribir",json!({"ref":"e2","texto":"hola","enviar":true})),
            ("ui_tecla",json!({"tecla":"Enter"})),
            ("ui_esperar",json!({"texto":"listo","timeout_ms":100})),
            ("ui_texto",json!({})),
        ] { assert!(llamar(&data,name,args).unwrap()["ok"].as_bool().unwrap()); }
        assert_eq!(*registro.lock().unwrap(),vec![json!({"accion":"snapshot"}),json!({"accion":"click","ref":"e1"}),json!({"accion":"escribir","ref":"e2","texto":"hola","enviar":true}),json!({"accion":"tecla","tecla":"Enter"}),json!({"accion":"esperar","texto":"listo","timeout_ms":100}),json!({"accion":"texto"})]);
        let auth=Arc::new(Mutex::new(Vec::new())); let mut cfg:Value=serde_json::from_slice(&fs::read(data.join("ui-bridge.json")).unwrap()).unwrap(); let port=puente_falso(&data,401,auth);
        cfg["puerto"]=json!(port); cfg["token"]=json!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"); fs::write(data.join("ui-bridge.json"),cfg.to_string()).unwrap();
        assert!(llamar(&data,"ui_texto",json!({})).unwrap_err().contains("401"));
        fs::remove_file(data.join("ui-bridge.json")).unwrap();
        assert!(llamar(&data,"ui_texto",json!({})).unwrap_err().contains("ui-bridge.json"));
        assert!(llamar(&data,"ui_click",json!({"ref":"../../x"})).is_err());
        std::env::remove_var("CASTOR_MCP_PERMITIR_UI"); let _=fs::remove_dir_all(data);
    }

    fn solicitud_repo(repo: &Path) -> Value {
        let manifiesto = ManifiestoMision {
            schema: MISSION_SCHEMA.into(),
            name: None,
            project: crate::mission::ProyectoManifiesto {
                id: "p".into(),
                repo: repo.to_string_lossy().into_owned(),
                base_commit: crate::safe_git::head_sha(repo).unwrap_or_else(|_| "0123456789abcdef0123456789abcdef01234567".into()),
                test_command: Some("true".into()),
            },
            objective: "prueba".into(),
            plantilla: None,
            datos_proyecto: None,
            assignments: vec![AsignacionMision {
                id: "a".into(),
                agent: "codex".into(),
                write_scope: vec!["src/a.rs".into()],
                config: None,
            }],
            authorized_files: vec!["src/a.rs".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 1,
                max_repairs: Some(0),
                timeout_per_invocation_ms: None,
            }),
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
        };
        json!({"solicitud_id":Uuid::new_v4().to_string(),"titulo":"test","tareas":[{"id":"principal","criterio":"cambio","variantes":[{"agente":"codex","manifiesto":manifiesto}]}]})
    }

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
        let listado=procesar(&d, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)["result"]["tools"].clone();
        assert!(listado.is_array());
        for name in ["ui_snapshot","ui_click","ui_escribir","ui_tecla","ui_esperar","ui_texto"] {
            assert!(listado.as_array().unwrap().iter().any(|tool|tool["name"]==name),"falta {name} en tools/list");
        }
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
    fn modo_real_sin_permiso_baja_a_fail_closed_y_avisa() {
        let _guard = entorno();
        std::env::set_var("CASTOR_MCP_EJECUTOR", "real");
        std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA");
        let data = std::env::temp_dir();
        assert!(
            procesar(&data, r#"{"id":1,"method":"initialize"}"#)["result"]["_meta"]["warning"]
                .as_str()
                .unwrap()
                .contains("fail_closed")
        );
        assert!(
            procesar(&data, r#"{"id":2,"method":"tools/list"}"#)["result"]["_meta"]["warning"]
                .as_str()
                .unwrap()
                .contains("fail_closed")
        );
        std::env::remove_var("CASTOR_MCP_EJECUTOR");
    }

    #[test]
    fn repo_real_exige_ruta_permitida_exacta_y_resuelta() {
        let _guard = entorno();
        let root = std::env::temp_dir().join(format!("mcp-repos-{}", Uuid::new_v4()));
        let repo = root.join("repo");
        let externo = root.join("otro");
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&externo).unwrap();
        std::env::set_var(
            "CASTOR_MCP_REPOS_PERMITIDOS",
            repo.to_string_lossy().as_ref(),
        );
        assert!(validar_repo_nuevo(&solicitud_repo(&repo)).is_ok());
        assert!(validar_repo_nuevo(&solicitud_repo(&externo)).is_err());
        let subrepo = repo.join("subrepo");
        fs::create_dir_all(&subrepo).unwrap();
        assert!(validar_repo_nuevo(&solicitud_repo(&subrepo)).is_ok());
        let traversal = repo.join("..").join("otro");
        assert!(validar_repo_nuevo(&solicitud_repo(&traversal)).is_err());
        #[cfg(unix)]
        {
            let enlace = root.join("enlace");
            std::os::unix::fs::symlink(&externo, &enlace).unwrap();
            assert!(validar_repo_nuevo(&solicitud_repo(&enlace)).is_err());
        }
        std::env::remove_var("CASTOR_MCP_REPOS_PERMITIDOS");
        assert!(validar_repo_nuevo(&solicitud_repo(&repo)).is_err());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn objetivo_esperar_devuelve_estado_actual_y_valida_timeout() {
        let dir = std::env::temp_dir().join(format!("mcp-esperar-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let id = Uuid::new_v4().to_string();
        let manifiesto = json!({"schema":MISSION_SCHEMA,"project":{"id":"p","repo":"/tmp/repo","base_commit":"0123456789abcdef0123456789abcdef01234567","test_command":"true"},"objective":"test","assignments":[{"id":"a","agent":"codex","write_scope":["src/a.rs"]}],"authorized_files":["src/a.rs"],"budget":{"max_provider_invocations":1,"max_repairs":0}});
        let entrada: crate::objetivos::NuevoObjetivo = serde_json::from_value(json!({"solicitud_id":id,"titulo":"espera","tareas":[{"id":"principal","criterio":"test","variantes":[{"agente":"codex","manifiesto":manifiesto}]}]})).unwrap();
        StorePorOperacion::nuevo(dir.clone())
            .crear(&entrada.construir())
            .unwrap();
        let estado = llamar(&dir, "objetivo_esperar", json!({"id":id,"timeout_s":1})).unwrap();
        assert_eq!(estado["estado"], "pausado");
        assert!(llamar(&dir, "objetivo_esperar", json!({"id":id,"timeout_s":0})).is_err());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn objetivo_esperar_sondea_estado_persistido_sin_worker() {
        let dir=std::env::temp_dir().join(format!("mcp-poll-{}",Uuid::new_v4())); fs::create_dir_all(&dir).unwrap();
        let repo=std::env::current_dir().unwrap(); let id=crear_objetivo(&dir,&repo);
        let d=dir.clone(); let oid=id.clone();
        let cambio=thread::spawn(move || { thread::sleep(Duration::from_millis(120)); let mut s=StorePorOperacion::nuevo(d); s.cambiar(&oid,"prueba",&mut |o| {o.avisos.push("avance persistido".into());Ok(())}).unwrap(); });
        let resultado=llamar(&dir,"objetivo_esperar",json!({"id":id,"timeout_s":2})).unwrap();
        cambio.join().unwrap(); assert!(resultado["avisos"].as_array().unwrap().iter().any(|x|x=="avance persistido"));
        let _=fs::remove_dir_all(dir);
    }

    struct EjecutorSimulado { cancelar: Option<Arc<Mutex<Option<Arc<AtomicBool>>>>> }
    impl EjecutorMision for EjecutorSimulado {
        fn ejecutar(&self, run_id: &str, project_id: &str, objective: &str, cancelado: &Arc<AtomicBool>) -> Result<crate::evidence::EvidenciaCorrida, String> {
            if let Some(slot) = &self.cancelar { *slot.lock().unwrap() = Some(cancelado.clone()); }
            for _ in 0..200 {
                if cancelado.load(Ordering::SeqCst) { return Err("RUN_CANCELLED".into()); }
                thread::sleep(Duration::from_millis(5));
            }
            Ok(crate::evidence::EvidenciaCorrida { file_diffs:vec![], before_capture_id:None, after_capture_id:None, run_id:run_id.into(), project_id:project_id.into(), mode:"mission".into(), status:"VERIFIED".into(), objective:objective.into(), changed_files:vec![], provider_invocations:0, receipts:vec![], audit_verdict:Some("PASS".into()), reason:None, error:None, extra:json!({}) })
        }
    }

    fn crear_objetivo(dir: &Path, repo: &Path) -> String {
        let args=solicitud_repo(repo);
        let solicitud: crate::objetivos::NuevoObjetivo=serde_json::from_value(args).unwrap();
        let id=solicitud.solicitud_id.clone();
        StorePorOperacion::nuevo(dir.to_path_buf()).crear(&solicitud.construir()).unwrap(); id
    }

    #[test]
    fn servidor_inyecta_ejecutor_y_unifica_doble_continuar() {
        let _guard=entorno();
        std::env::set_var("CASTOR_MCP_PERMITIR_ESCRITURA","1");
        std::env::set_var("CASTOR_MCP_EJECUTOR","real");
        let dir=std::env::temp_dir().join(format!("mcp-inyectado-{}",Uuid::new_v4())); fs::create_dir_all(&dir).unwrap();
        let repo=std::env::current_dir().unwrap(); let id=crear_objetivo(&dir,&repo);
        let servidor=ServidorMcp::nuevo(Arc::new(EjecutorSimulado{cancelar:None}));
        let args=json!({"id":id,"confirmado":true});
        llamar_con_servidor(&dir,"objetivo_continuar",args.clone(),None,&servidor).unwrap();
        llamar_con_servidor(&dir,"objetivo_continuar",args,None,&servidor).unwrap();
        let estado=llamar_con_servidor(&dir,"objetivo_esperar",json!({"id":id,"timeout_s":2}),None,&servidor).unwrap();
        assert!(matches!(estado["tareas"][0]["estado"].as_str(),Some("en_curso"|"verificada")));
        assert_eq!(servidor.trabajadores.lock().unwrap().len(),1);
        while !servidor.trabajadores.lock().unwrap().is_empty(){thread::sleep(Duration::from_millis(10));}
        let estado=llamar_con_servidor(&dir,"objetivo_estado",json!({"id":id}),None,&servidor).unwrap();
        assert_eq!(estado["tareas"][0]["estado"],"verificada");
        servidor.activos.cerrar();
        while !servidor.trabajadores.lock().unwrap().is_empty(){thread::sleep(Duration::from_millis(10));}
        std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA"); std::env::remove_var("CASTOR_MCP_EJECUTOR"); let _=fs::remove_dir_all(dir);
    }

    #[test]
    fn cancelar_mision_activa_llega_al_ejecutor_inyectado() {
        let _guard=entorno(); std::env::set_var("CASTOR_MCP_PERMITIR_ESCRITURA","1"); std::env::set_var("CASTOR_MCP_EJECUTOR","real");
        let dir=std::env::temp_dir().join(format!("mcp-cancel-{}",Uuid::new_v4())); fs::create_dir_all(&dir).unwrap();
        let repo=std::env::current_dir().unwrap(); let id=crear_objetivo(&dir,&repo); let slot=Arc::new(Mutex::new(None));
        let servidor=ServidorMcp::nuevo(Arc::new(EjecutorSimulado{cancelar:Some(slot.clone())}));
        llamar_con_servidor(&dir,"objetivo_continuar",json!({"id":id,"confirmado":true}),None,&servidor).unwrap();
        for _ in 0..100 { if slot.lock().unwrap().is_some(){break} thread::sleep(Duration::from_millis(10)); }
        llamar_con_servidor(&dir,"objetivo_cancelar",json!({"id":id}),None,&servidor).unwrap();
        cancelar_objetivo(&dir,&id,&servidor);
        assert!(slot.lock().unwrap().as_ref().unwrap().load(Ordering::SeqCst));
        servidor.activos.cerrar(); while !servidor.trabajadores.lock().unwrap().is_empty(){thread::sleep(Duration::from_millis(10));}
        std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA"); std::env::remove_var("CASTOR_MCP_EJECUTOR"); let _=fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn senales_sigterm_y_sigint_cierran_stdio() {
        use std::process::{Command,Stdio};
        let exe=std::env::current_exe().unwrap();
        for signal in [libc::SIGTERM,libc::SIGINT] {
            let ready=std::env::temp_dir().join(format!("mcp-signal-{}",Uuid::new_v4()));
            let mut child=Command::new(&exe).arg("--nocapture").arg("signal_child_stdio").env("CASTOR_DATA_DIR",std::env::temp_dir()).env("CASTOR_MCP_SIGNAL_CHILD",&ready).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
            for _ in 0..200 { if ready.exists(){break} thread::sleep(Duration::from_millis(10)); }
            assert!(ready.exists());
            unsafe { libc::kill(child.id() as i32,signal); }
            assert!(child.wait().unwrap().success());
            let _=fs::remove_file(ready);
        }
    }

    #[test]
    fn signal_child_stdio() { if let Some(ready)=std::env::var_os("CASTOR_MCP_SIGNAL_CHILD") { let ready=PathBuf::from(ready); thread::spawn(move || { thread::sleep(Duration::from_millis(150)); let _=fs::write(ready,b"ready"); }); let _=ejecutar_stdio(); } }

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
