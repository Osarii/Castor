use std::{
    collections::HashMap,
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
    time::Duration,
};

use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    objetivos::Objetivo,
    runner::{EjecutorFailClosed, EjecutorMision},
};

mod captura;
mod ejecutor_real;
mod herramientas;
mod repos;
mod ui;
#[cfg(test)]
mod tests;
use captura::*;
use herramientas::*;
use ui::*;
pub use ui::{analizar_tecla, normaliza_tecla};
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
    if std::env::var("CASTOR_MCP_PERMITIR_ESCRITURA").as_deref() == Ok("1") {
        let mut store = StorePorOperacion::nuevo(data.clone());
        if let Err(error) = crate::fases_reconciliar::recuperar_fases_muertas(&mut store, &data) {
            eprintln!("No se pudieron recuperar fases con dueño terminado: {error}");
        }
    }
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let cancelaciones: Cancelaciones = Arc::new(Mutex::new(HashMap::new()));
    let solicitudes: Solicitudes = Arc::new(Mutex::new(Vec::new()));
    let stdout = Arc::new(Mutex::new(()));
    let senal = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    {
        SIGNAL.store(Arc::as_ptr(&senal) as *mut AtomicBool, Ordering::SeqCst);
        unsafe {
            let mut accion: libc::sigaction = std::mem::zeroed();
            accion.sa_sigaction = manejar_senal as *const () as libc::sighandler_t;
            libc::sigemptyset(&mut accion.sa_mask);
            // Sin SA_RESTART: SIGTERM debe interrumpir la lectura de stdin.
            accion.sa_flags = 0;
            for signal in [libc::SIGTERM, libc::SIGINT] {
                if libc::sigaction(signal, &accion, std::ptr::null_mut()) != 0 {
                    SIGNAL.store(std::ptr::null_mut(), Ordering::SeqCst);
                    return Err(io::Error::last_os_error().to_string());
                }
            }
        }
    }
    loop {
        recoger_solicitudes(&solicitudes);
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
        "fallos_resumen" => crate::registro_fallos::resumen(data, &args),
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
            let datos = compilar_plan_creacion(args)?;
            if modo_ejecucion().0 == ModoEjecucion::Real {
                validar_repo_nuevo(&datos)?;
            }
            escribir(data, "crear", datos)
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
        "objetivo_pausar" => {
            let result = modificar(data, "pausar", &args, None)?;
            cancelar_objetivo(data, string(&args, "id")?, servidor);
            Ok(result)
        }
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
        "fase_cancelar" => cancelar_fase(data, string(&args, "id")?, string(&args, "tarea")?, servidor),
        "tarea_volver_a_auditar" => {
            confirmar(&args)?;
            if modo_ejecucion().0 != ModoEjecucion::Real {
                return Err("Volver a auditar requiere el modo de ejecución real".into());
            }
            let objetivo = crate::objetivos_store::JsonObjetivosStore::obtener_solo_lectura(data, string(&args, "id")?)?;
            repos::validar_objetivo(&objetivo)?;
            modificar(data, "volver_a_auditar", &args, Some("tarea"))
        }
        "fase_reejecutar" => {
            confirmar(&args)?;
            let result = modificar(data, "reejecutar_fase", &args, Some("tarea"))?;
            if modo_ejecucion().0 == ModoEjecucion::Real {
                lanzar(data, string(&args, "id")?, servidor)?;
            }
            Ok(con_aviso_ejecucion(result))
        }
        "tarea_recuperar_ultima" => {
            confirmar(&args)?;
            let result = modificar(data, "recuperar_ultima", &args, Some("tarea"))?;
            if modo_ejecucion().0 == ModoEjecucion::Real {
                lanzar(data, string(&args, "id")?, servidor)?;
            }
            Ok(con_aviso_ejecucion(result))
        }
        "captura_pantalla" => capturar(data, &args),
        "ui_snapshot" | "ui_click" | "ui_escribir" | "ui_tecla" | "ui_esperar" | "ui_texto" => ui_llamar(data, name, &args),
        _ => crate::contratos::mcp::llamar(data, name, args)
            .unwrap_or_else(|| Err(format!("Herramienta desconocida: {name}"))),
    }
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
    crate::autonomia::comando(data,executor,accion,datos).map_err(|e| if e.contains("STORE_LOCKED") { "Quimera tiene la carpeta de datos abierta por la app u otro trabajador; cierre la ejecución y vuelva a intentar.".into() } else { e })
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

fn compilar_plan_creacion(args: Value) -> Result<Value, String> {
    if args["plan_confirmado"] != true {
        return Err("Revisa el pedido y confirma el plan de fases antes de crear el objetivo.".into());
    }
    let pedido = args["pedido_aceptado"].as_str().map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 16000).ok_or("Falta el pedido aceptado.")?;
    let json = serde_json::to_string(&args["fases"]).map_err(|e| e.to_string())?;
    let fases = crate::planificacion_fases::validar_fases(&json)?;
    crate::planificacion_fases::validar_detalle(&fases)?;
    let mut base: crate::objetivos::NuevoObjetivo = serde_json::from_value(args.clone())
        .map_err(|e| format!("Plantilla inválida: {e}"))?;
    for variante in base.tareas.iter_mut().flat_map(|t| &mut t.variantes) {
        let manifiesto = variante.manifiesto.as_object_mut().ok_or("El manifiesto debe ser un objeto.")?;
        let datos = manifiesto.entry("datos_proyecto").or_insert(Value::Null);
        if datos.is_null() { *datos = json!({}); }
        let objeto = datos.as_object_mut().ok_or("datos_proyecto debe ser un objeto")?;
        objeto.insert("pedido_aceptado".into(), json!(pedido));
    }
    let objetivo = crate::objetivo_fases::crear_por_fases(base, &fases)?;
    let mut datos = serde_json::to_value(objetivo).map_err(|e| e.to_string())?;
    datos["permisos_confirmados"] = args["permisos_confirmados"].clone();
    Ok(datos)
}

fn validar_repo_nuevo(args: &Value) -> Result<(), String> {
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
            repos::validar_repo(repo)?;
        }
    }
    Ok(())
}

fn lanzar(data: &Path, id: &str, servidor: &ServidorMcp) -> Result<(), String> {
    let objetivo = StorePorOperacion::nuevo(data.to_path_buf()).obtener(id)?;
    repos::validar_objetivo(&objetivo)?;
    let control = {
        let mut activos = servidor.trabajadores.lock().unwrap_or_else(|e| e.into_inner());
        if activos.contains_key(id) {
            return Ok(());
        }
        let control = Arc::new((Mutex::new(0), Condvar::new()));
        // El límite se relee al despertar al primer trabajador, igual que el ajuste de la app.
        if activos.is_empty() {
            servidor.activos.fijar_limite(crate::fase_concurrencia::limite_global(data));
        }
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
        .name("quimera-mcp-objetivo".into())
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
                        let _ = crate::objetivo_reinicio::recuperar_objetivo(&mut store, &data, &id_thread);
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

/// Cancela solo la fase en curso indicada; las demás del objetivo siguen.
fn cancelar_fase(data: &Path, id: &str, tarea: &str, servidor: &ServidorMcp) -> Result<Value, String> {
    if std::env::var("CASTOR_MCP_PERMITIR_ESCRITURA").as_deref() != Ok("1") {
        return Err("Servidor de solo lectura. Para permitir cambios, configure CASTOR_MCP_PERMITIR_ESCRITURA=1".into());
    }
    validar_id_obj(id)?;
    crate::despacho_real::cancelar_fase_activa(&servidor.activos, data, id, tarea)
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
    json!({"id":o.id,"titulo":o.titulo,"estado":o.estado(),"politica":o.politica,"tareas":o.tareas.iter().map(|t|json!({"id":t.entrada.id,"criterio":t.entrada.criterio,"estado":t.estado,"depende_de":t.entrada.depende_de,"intentos":t.intentos,"intentos_agente":t.intentos_agente,"motivo":t.motivo,"mision":t.mision,"checkpoint":t.checkpoint,"rama_fase":t.rama_fase,"commit_fase":t.commit_fase,"integrada_en":t.integrada_en})).collect::<Vec<_>>(),"avisos":o.avisos,"pausado":o.pausado,"cancelado":o.cancelado})
}

fn leer_objetivos(data: &Path) -> Result<Vec<Objetivo>, String> {
    crate::objetivos_store::JsonObjetivosStore::listar_solo_lectura(data)
}

fn recoger_solicitudes(solicitudes: &Mutex<Vec<JoinHandle<()>>>) {
    let mut pendientes = solicitudes.lock().unwrap_or_else(|e| e.into_inner());
    let mut i = 0;
    while i < pendientes.len() {
        if pendientes[i].is_finished() {
            let _ = pendientes.swap_remove(i).join();
        } else { i += 1; }
    }
}
