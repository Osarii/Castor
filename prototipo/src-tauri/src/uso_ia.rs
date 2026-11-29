use fiber_rs::objetivo_proveedores::resolver_binario;
use serde::Serialize;
use serde_json::Value;
use std::{io::Read, process::{Command, Stdio}, sync::{atomic::{AtomicBool, Ordering}, mpsc, Mutex}, time::Duration};

static CLAUDE_LOCK: Mutex<()> = Mutex::new(());
static AGY_LOCK: Mutex<()> = Mutex::new(());
static CLAUDE_DISABLED: AtomicBool = AtomicBool::new(false);
static AGY_DISABLED: AtomicBool = AtomicBool::new(false);
const MAX_OUTPUT: usize = 65_536;

pub(crate) fn motivo_sin_cuenta(proveedor: &str) -> Option<&'static str> {
    match proveedor {
        "claude" => Some("El CLI de Claude no acredita la cuenta de su respuesta de uso; su sesión puede compartirse mediante el llavero. No se consulta ni se atribuye a este perfil."),
        "agy" => Some("Gravity no garantiza aislamiento de sesión ni identidad de cuenta en su respuesta de uso. No se consulta ni se atribuye a este perfil."),
        _ => None,
    }
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Ventana { used_percent: Option<f64>, window_duration_mins: u64, resets_at: Option<u64>, reset_text: Option<String> }

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Grupo { name: String, primary: Option<Ventana>, secondary: Option<Ventana> }

fn version_valida(texto: &str, minimo: [u32; 3]) -> bool {
    let Some(inicio) = texto.find(|c: char| c.is_ascii_digit()) else { return false };
    let partes: Vec<_> = texto[inicio..].split(|c: char| !c.is_ascii_digit() && c != '.').next().unwrap_or("").split('.').collect();
    if partes.len() != 3 { return false }
    let Ok(numeros) = partes.iter().map(|p| p.parse::<u32>()).collect::<Result<Vec<_>, _>>() else { return false };
    numeros.as_slice() >= minimo.as_slice()
}

fn ejecutar(mut comando: Command) -> Result<String, String> {
    #[cfg(unix)] {
        use std::os::unix::process::CommandExt;
        comando.process_group(0);
    }
    let mut hijo = comando.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "No se pudo iniciar el CLI".to_string())?;
    let stdout = hijo.stdout.take().ok_or("No se pudo leer el CLI")?;
    let (tx, rx) = mpsc::channel();
    let lector = std::thread::spawn(move || {
        let mut datos = Vec::new();
        let resultado = stdout.take((MAX_OUTPUT + 1) as u64).read_to_end(&mut datos)
            .map(|_| datos).map_err(|_| "Salida ilegible".to_string());
        let _ = tx.send(resultado);
    });
    let salida = rx.recv_timeout(Duration::from_secs(12)).map_err(|_| "Consulta agotó el tiempo".to_string());
    #[cfg(unix)] unsafe {
        unsafe extern "C" { fn kill(pid: i32, sig: i32) -> i32; }
        let _ = kill(-(hijo.id() as i32), 9);
    }
    #[cfg(not(unix))] { let _ = hijo.kill(); }
    let estado = hijo.wait().map_err(|_| "No se pudo esperar al CLI")?;
    let _ = lector.join();
    let salida = salida??;
    if salida.len() > MAX_OUTPUT || !estado.success() { return Err("El CLI no devolvió datos válidos".into()) }
    String::from_utf8(salida).map_err(|_| "Salida ilegible".into())
}

fn consultar(id: &str, minimo: [u32; 3], bloqueado: &AtomicBool) -> Result<String, String> {
    if bloqueado.load(Ordering::Relaxed) { return Err("Proveedor desactivado por seguridad".into()) }
    let bin = resolver_binario(id, None).ok_or("CLI no instalado")?;
    let mut version = Command::new(&bin);
    version.arg("--version").current_dir(std::env::temp_dir());
    if !version_valida(&ejecutar(version)?, minimo) { return Err("Versión del CLI no verificada".into()) }
    let mut uso = Command::new(bin);
    uso.current_dir(std::env::temp_dir()).args(["-p", "/usage", "--output-format", "json"]);
    if id == "claude" {
        uso.args(["--no-session-persistence", "--safe-mode", "--strict-mcp-config", "--tools", "", "--permission-prompts", "none"]);
    }
    ejecutar(uso)
}

fn claude_ventana(linea: &str, duracion: u64) -> Option<Ventana> {
    let (_, resto) = linea.split_once(':')?;
    let (numero, _) = resto.trim().split_once("% used")?;
    let porcentaje = numero.trim().parse::<f64>().ok()?;
    if !(0.0..=100.0).contains(&porcentaje) { return None }
    let reset_text = resto.split_once("resets ").map(|(_, s)| s.trim().chars().take(80).collect::<String>()).filter(|s| !s.is_empty());
    Some(Ventana { used_percent: Some(porcentaje), window_duration_mins: duracion, resets_at: None, reset_text })
}

fn parsear_claude(texto: &str) -> Option<Grupo> {
    let v: Value = serde_json::from_str(texto).ok()?;
    if v.get("num_turns")?.as_u64()? != 0 || v.get("local_command")?.as_str()? != "usage" { return None }
    let resultado = v.get("result")?.as_str()?;
    let primary = resultado.lines().find(|s| s.starts_with("Current session:")).and_then(|s| claude_ventana(s, 300));
    let secondary = resultado.lines().find(|s| s.starts_with("Current week (all models):")).and_then(|s| claude_ventana(s, 10080));
    Some(Grupo { name: "Claude".into(), primary, secondary })
}

fn agy_ventana(v: &Value, ventana: &str) -> Option<Ventana> {
    let bucket = v.as_array()?.iter().find(|b| b.get("window").and_then(Value::as_str) == Some(ventana))?;
    let restante = bucket.get("remaining_fraction")?.as_f64()?;
    if !(0.0..=1.0).contains(&restante) { return None }
    let resets_at = bucket.get("reset_time").and_then(Value::as_str).and_then(|s| {
        if s.starts_with("1970-") { return None }
        // ISO 8601 se conserva para que la interfaz lo formatee en la zona local.
        Some(s.to_string())
    });
    Some(Ventana { used_percent: Some(((1.0 - restante) * 10000.0).round() / 100.0), window_duration_mins: if ventana == "5h" { 300 } else { 10080 }, resets_at: None, reset_text: resets_at })
}

fn parsear_agy(texto: &str) -> Option<Vec<Grupo>> {
    let v: Value = serde_json::from_str(texto).ok()?;
    if v.get("status")?.as_str()? != "SUCCESS" || v.get("num_turns")?.as_u64()? != 0 || v.pointer("/command/name")?.as_str()? != "usage" { return None }
    let grupos = v.pointer("/command/data/groups")?.as_array()?;
    Some([("Gemini Models", "Antigravity · Gemini"), ("Claude and GPT models", "Antigravity · Claude y GPT")].into_iter().map(|(id, name)| {
        let buckets = grupos.iter().find(|g| g.get("name").and_then(Value::as_str) == Some(id)).and_then(|g| g.get("buckets"));
        Grupo { name: name.into(), primary: buckets.and_then(|b| agy_ventana(b, "5h")), secondary: buckets.and_then(|b| agy_ventana(b, "weekly")) }
    }).collect())
}

#[tauri::command]
pub async fn uso_claude() -> Result<Grupo, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let _guard = CLAUDE_LOCK.lock().map_err(|_| "Consulta bloqueada")?;
        let texto = consultar("claude", [2, 1, 312], &CLAUDE_DISABLED)?;
        parsear_claude(&texto).ok_or_else(|| { CLAUDE_DISABLED.store(true, Ordering::Relaxed); "Respuesta de Claude no verificada".into() })
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn uso_antigravity() -> Result<Vec<Grupo>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let _guard = AGY_LOCK.lock().map_err(|_| "Consulta bloqueada")?;
        let texto = consultar("agy", [1, 5, 18], &AGY_DISABLED)?;
        parsear_agy(&texto).ok_or_else(|| { AGY_DISABLED.store(true, Ordering::Relaxed); "Respuesta de Antigravity no verificada".into() })
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versiones_y_claude() {
        assert!(version_valida("2.1.312 (Claude Code)", [2,1,312]));
        assert!(!version_valida("2.1.311", [2,1,312]));
        assert!(!version_valida("desconocida", [2,1,312]));
        let muestra = serde_json::json!({"num_turns":0,"duration_api_ms":0,"total_cost_usd":0,"local_command":"usage","result":"Current session: 35% used · resets Nov 27 at 12:40pm (America/Costa_Rica)\nCurrent week (all models): 85% used · resets Nov 30 at 1pm (America/Costa_Rica)"});
        let grupo = parsear_claude(&muestra.to_string()).unwrap();
        assert_eq!(grupo.primary.unwrap().used_percent, Some(35.0));
        assert_eq!(grupo.secondary.unwrap().used_percent, Some(85.0));
        let mut rota = muestra;
        rota["num_turns"] = 1.into();
        assert!(parsear_claude(&rota.to_string()).is_none());
        rota["num_turns"] = 0.into(); rota["local_command"] = "otro".into();
        assert!(parsear_claude(&rota.to_string()).is_none());
    }
    #[test]
    fn antigravity_restante_y_sin_reinicio() {
        let muestra = serde_json::json!({"status":"SUCCESS","num_turns":0,"usage":{"total_tokens":0},"command":{"name":"usage","data":{"groups":[{"name":"Gemini Models","buckets":[{"window":"weekly","remaining_fraction":0.9914,"reset_time":"2026-12-03T15:35:30Z"},{"window":"5h","remaining_fraction":1,"reset_time":"2026-11-27T20:23:53Z"}]},{"name":"Claude and GPT models","buckets":[{"window":"weekly","remaining_fraction":1,"reset_time":"1970-01-01T00:00:00Z"},{"window":"5h","remaining_fraction":1,"reset_time":"1970-01-01T00:00:00Z"}]}]}}});
        let grupos = parsear_agy(&muestra.to_string()).unwrap();
        assert_eq!(grupos[0].secondary.as_ref().unwrap().used_percent, Some(0.86));
        assert_eq!(grupos[1].primary.as_ref().unwrap().reset_text, None);
        let mut rota = muestra;
        rota["command"]["name"] = "otro".into();
        assert!(parsear_agy(&rota.to_string()).is_none());
    }
}
