//! Protocolo de lectura de límites de Codex y su entorno de cuenta.
use serde::Serialize;
use serde_json::Value;
use std::{io::{BufRead, BufReader, Read, Write}, path::Path, process::{Command, Stdio}, sync::mpsc, time::{Duration, Instant}};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Ventana {
    used_percent: Option<f64>,
    window_duration_mins: Option<u64>,
    resets_at: Option<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LimitesCodex {
    plan_type: Option<String>,
    primary: Option<Ventana>,
    secondary: Option<Ventana>,
}

impl Ventana {
    pub(super) fn nueva(usado: f64, minutos: u64, reinicio: Option<u64>) -> Self {
        Self { used_percent: Some(usado).filter(|n| n.is_finite() && (0.0..=100.0).contains(n)), window_duration_mins: Some(minutos), resets_at: reinicio.filter(|n| *n > 0) }
    }

    pub(super) fn used_percent(&self) -> Option<f64> {
        self.used_percent
    }

    pub(super) fn window_duration_mins(&self) -> Option<u64> {
        self.window_duration_mins
    }

    pub(super) fn resets_at(&self) -> Option<u64> {
        self.resets_at
    }
}

impl LimitesCodex {
    pub(super) fn con_ventanas(primary: Option<Ventana>, secondary: Option<Ventana>) -> Self {
        Self { plan_type: None, primary, secondary }
    }

    pub(super) fn primary(&self) -> Option<&Ventana> {
        self.primary.as_ref()
    }

    pub(super) fn secondary(&self) -> Option<&Ventana> {
        self.secondary.as_ref()
    }
}

fn ventana(v: Option<&Value>) -> Option<Ventana> {
    let v = v?;
    Some(Ventana {
        used_percent: v.get("usedPercent").and_then(Value::as_f64).filter(|n| n.is_finite() && (0.0..=100.0).contains(n)),
        window_duration_mins: v.get("windowDurationMins").and_then(Value::as_u64),
        resets_at: v.get("resetsAt").and_then(Value::as_u64).filter(|n| *n > 0),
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

pub(crate) fn consultar(mut comando: Command, limite: Duration) -> Result<LimitesCodex, String> {
    comando.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut hijo = crate::asistente_proceso::iniciar(&mut comando, None)?;
    let child = &mut hijo.0;
    let stdout = child.stdout.take().ok_or("No se pudo leer la salida de Codex")?;
    let (tx, rx) = mpsc::sync_channel(1);
    let lector = std::thread::spawn(move || {
        for linea in BufReader::new(stdout.take(65_536)).lines() {
            if tx.send(linea).is_err() { break }
        }
    });
    let resultado = (|| {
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
    drop(hijo);
    drop(rx);
    let _ = lector.join();
    resultado
}

pub(crate) fn comando_cuenta(bin: &Path, ruta: &Path) -> Command {
    let mut comando = Command::new(bin);
    comando.arg("app-server").env("CODEX_HOME", ruta)
        .env("PATH", fiber_rs::objetivo_proveedores::path_para_cli(Some(bin), std::env::var_os("PATH").as_deref()))
        .env_remove("OPENAI_API_KEY").env_remove("CODEX_API_KEY")
        .current_dir(std::env::temp_dir());
    comando
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn perfil_explicito_y_valores_invalidos() {
        let comando = comando_cuenta(Path::new("/doble/codex"), Path::new("/doble/cuenta trabajo"));
        assert_eq!(comando.get_args().collect::<Vec<_>>(), ["app-server"]);
        let entorno: std::collections::HashMap<_, _> = comando.get_envs().collect();
        assert_eq!(entorno[std::ffi::OsStr::new("CODEX_HOME")], Some(std::ffi::OsStr::new("/doble/cuenta trabajo")));
        assert_eq!(entorno[std::ffi::OsStr::new("OPENAI_API_KEY")], None);
        let l = parsear(&serde_json::json!({"result":{"rateLimits":{"primary":{"usedPercent":101,"resetsAt":0}}}})).unwrap();
        assert_eq!(l.primary.unwrap(), Ventana { used_percent: None, window_duration_mins: None, resets_at: None });
    }
    #[cfg(unix)]
    #[test]
    fn el_plazo_termina_descendientes_con_stdout_heredado() {
        let carpeta = std::env::temp_dir().join(format!("quimera-cuota-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&carpeta).unwrap();
        let marca = carpeta.join("sobrevivio");
        let mut cmd = Command::new("/bin/sh");
        cmd.env("MARCA", &marca).args(["-c", "(sleep 0.3; echo vivo > \"$MARCA\") & wait"]);
        assert!(consultar(cmd, Duration::from_millis(50)).is_err());
        std::thread::sleep(Duration::from_millis(450));
        let sobrevivio = marca.exists();
        std::fs::remove_dir_all(carpeta).unwrap();
        assert!(!sobrevivio, "El descendiente siguió vivo después del plazo");
    }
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
