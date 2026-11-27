use fiber_rs::{cuentas_codex::AlmacenCuentas, objetivo_proveedores::resolver_binario};
use serde::Serialize;
use serde_json::Value;
use std::{io::{BufRead, BufReader, Write}, path::Path, process::{Command, Stdio}, sync::mpsc, time::{Duration, Instant}};
use tauri::Manager;

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Ventana {
    used_percent: Option<f64>,
    window_duration_mins: Option<u64>,
    resets_at: Option<u64>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LimitesCodex {
    plan_type: Option<String>,
    primary: Option<Ventana>,
    secondary: Option<Ventana>,
}

fn ventana(v: Option<&Value>) -> Option<Ventana> {
    let v = v?;
    Some(Ventana {
        used_percent: v.get("usedPercent").and_then(Value::as_f64),
        window_duration_mins: v.get("windowDurationMins").and_then(Value::as_u64),
        resets_at: v.get("resetsAt").and_then(Value::as_u64),
    })
}

fn parsear(v: &Value) -> Option<LimitesCodex> {
    let rates = v.pointer("/result/rateLimits")?;
    Some(LimitesCodex {
        plan_type: rates.get("planType").and_then(Value::as_str).map(str::to_owned),
        primary: ventana(rates.get("primary")),
        secondary: ventana(rates.get("secondary")),
    })
}

fn consultar(mut comando: Command, limite: Duration) -> Result<LimitesCodex, String> {
    let mut child = comando.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "No se pudo abrir Codex app-server")?;
    let resultado = (|| {
        let stdout = child.stdout.take().ok_or("No se pudo leer la salida de Codex")?;
        let (tx, rx) = mpsc::sync_channel(1);
        let _lector = std::thread::spawn(move || {
            for linea in BufReader::new(stdout).lines() {
                if tx.send(linea).is_err() { break }
            }
        });
        let stdin = child.stdin.as_mut().ok_or("No se pudo escribir a Codex")?;
        writeln!(stdin, "{}", serde_json::json!({"id":1,"method":"initialize","params":{"clientInfo":{"name":"quimera","title":"Quimera","version":"0.1.0"}}})).map_err(|_| "No se pudo inicializar Codex")?;
        stdin.flush().map_err(|_| "No se pudo inicializar Codex")?;
        let inicio = Instant::now();
        let mut inicializado = false;
        loop {
            let restante = limite.checked_sub(inicio.elapsed()).ok_or("Consulta de límites agotó el tiempo")?;
            let linea = rx.recv_timeout(restante).map_err(|_| "Consulta de límites agotó el tiempo")?
                .map_err(|_| "Respuesta ilegible de Codex")?;
            let Ok(v) = serde_json::from_str::<Value>(&linea) else { continue };
            if v.get("id").and_then(Value::as_u64) == Some(1) && !inicializado {
                writeln!(stdin, "{}", serde_json::json!({"method":"initialized"})).map_err(|_| "No se pudo inicializar Codex")?;
                writeln!(stdin, "{}", serde_json::json!({"id":2,"method":"account/rateLimits/read"})).map_err(|_| "No se pudo consultar Codex")?;
                stdin.flush().map_err(|_| "No se pudo consultar Codex")?;
                inicializado = true;
            } else if v.get("id").and_then(Value::as_u64) == Some(2) {
                return parsear(&v).ok_or_else(|| "Codex no devolvió límites".into());
            }
        }
    })();
    let _ = child.kill();
    let _ = child.wait();
    resultado
}

#[tauri::command]
pub async fn limites_codex(app: tauri::AppHandle) -> Result<LimitesCodex, String> {
    let bin = resolver_binario("codex", None).ok_or("Codex no está instalado")?;
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(std::path::PathBuf::from))
        .unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber"));
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("No se pudo resolver HOME")?;
    tauri::async_runtime::spawn_blocking(move || {
        let cuentas = AlmacenCuentas::nuevo(&data, Path::new(&home));
        let elegida = cuentas.elegida()?.unwrap_or_else(|| "predeterminada".into());
        let ruta = cuentas.ruta(&elegida)?;
        let mut comando = Command::new(bin);
        comando.arg("app-server").env("CODEX_HOME", ruta);
        consultar(comando, Duration::from_secs(20))
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filtra_identidad_y_agota_tiempo() {
        let v: Value = serde_json::json!({"id":2,"result":{"accountId":"privado","rateLimits":{"planType":"plus","primary":{"usedPercent":20,"windowDurationMins":300,"resetsAt":123}}}});
        let l = parsear(&v).unwrap();
        assert!(!serde_json::to_string(&l).unwrap().contains("privado"));
        let mut falso = Command::new("/bin/sh");
        falso.args(["-c", "read linea; echo '{\"id\":1,\"result\":{}}'; read linea; read linea; echo '{\"method\":\"remoteControl/status/changed\"}'; echo '{\"id\":2,\"result\":{\"accountId\":\"privado\",\"rateLimits\":{\"planType\":\"plus\"}}}'"]);
        assert_eq!(consultar(falso, Duration::from_secs(2)).unwrap().plan_type.as_deref(), Some("plus"));
        let mut comando = Command::new("/bin/sh");
        comando.args(["-c", "sleep 2"]);
        assert!(consultar(comando, Duration::from_millis(50)).is_err());
    }
}
