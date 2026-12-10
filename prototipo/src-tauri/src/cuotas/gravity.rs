//! Cuota de Gravity a partir de `agy usage`.
//!
//! `agy usage` imprime una fila por grupo de modelos y ventana, separada por
//! tabuladores: «Gemini Models\tFive Hour Limit Remaining\t99%\t2026-12-10T19:50:08Z».
//! Para cada ventana se toma el grupo con menos cuota restante.
use super::codex::{LimitesCodex, Ventana};
use std::{io::Read, path::Path, process::{Command, Stdio}, time::{Duration, Instant}};

pub(super) fn parsear(salida: &str) -> Option<LimitesCodex> {
    let mut cinco: Option<(f64, Option<u64>)> = None;
    let mut semana: Option<(f64, Option<u64>)> = None;
    for linea in salida.lines() {
        let campos: Vec<&str> = linea.split('\t').map(str::trim).collect();
        if campos.len() < 3 { continue; }
        let etiqueta = campos[1].to_ascii_lowercase();
        let Some(restante) = campos[2].strip_suffix('%').and_then(|n| n.trim().parse::<f64>().ok()) else { continue };
        if !(0.0..=100.0).contains(&restante) { continue; }
        let reinicio = campos.get(3).filter(|t| !t.is_empty()).and_then(|t| fiber_rs::objetivos::parsear_tiempo_rfc3339(t));
        let destino = if etiqueta.contains("five hour") { &mut cinco } else if etiqueta.contains("weekly") { &mut semana } else { continue };
        if destino.is_none_or(|(r, _)| restante < r) { *destino = Some((restante, reinicio)); }
    }
    if cinco.is_none() && semana.is_none() { return None; }
    let ventana = |dato: Option<(f64, Option<u64>)>, minutos| dato.map(|(restante, reinicio)| Ventana::nueva(100.0 - restante, minutos, reinicio));
    Some(LimitesCodex::con_ventanas(ventana(cinco, 300), ventana(semana, 10080)))
}

/// Motivo que devuelve `consultar` cuando el perfil no tiene sesión.
pub(crate) const SIN_SESION: &str = "Este perfil de Gravity no tiene sesión iniciada. Pulsa «Iniciar sesión».";

fn pide_inicio_sesion(salida: &str) -> bool {
    let s = salida.to_ascii_lowercase();
    s.contains("sign in") || s.contains("not signed in") || s.contains("log in") || s.contains("login")
}

pub(crate) fn consultar(bin: &Path, home: &Path, limite: Duration) -> Result<LimitesCodex, String> {
    let mut hijo = Command::new(bin)
        .arg("usage")
        .env("HOME", home)
        .env("PATH", fiber_rs::objetivo_proveedores::path_para_cli(Some(bin), std::env::var_os("PATH").as_deref()))
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|_| "No se pudo ejecutar Gravity para leer la cuota")?;
    let inicio = Instant::now();
    loop {
        match hijo.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if inicio.elapsed() < limite => std::thread::sleep(Duration::from_millis(100)),
            _ => { let _ = hijo.kill(); let _ = hijo.wait(); return Err("Gravity tardó demasiado en responder la cuota".into()); }
        }
    }
    let mut salida = String::new();
    hijo.stdout.take().ok_or("Sin salida de Gravity")?.take(64 * 1024).read_to_string(&mut salida).map_err(|_| "Salida de Gravity ilegible")?;
    if let Some(mut err) = hijo.stderr.take() { let _ = (&mut err).take(16 * 1024).read_to_string(&mut salida); }
    parsear(&salida).ok_or_else(|| if pide_inicio_sesion(&salida) { SIN_SESION.into() } else { "Gravity no informó la cuota. Comprueba que la sesión esté iniciada.".into() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toma_el_grupo_mas_gastado_de_cada_ventana() {
        let salida = "Gemini Models\tWeekly Limit Remaining\t37%\t2026-12-14T04:03:55Z\n\
Gemini Models\tFive Hour Limit Remaining\t99%\t2026-12-10T19:50:08Z\n\
Claude and GPT models\tWeekly Limit Remaining\t100%\t\n\
Claude and GPT models\tFive Hour Limit Remaining\t80%\t\nbasura\n";
        let limites = serde_json::to_value(parsear(salida).unwrap()).unwrap();
        assert_eq!(limites["primary"]["usedPercent"], 20.0);
        assert_eq!(limites["primary"]["windowDurationMins"], 300);
        assert!(limites["primary"]["resetsAt"].is_null());
        assert_eq!(limites["secondary"]["usedPercent"], 63.0);
        assert_eq!(limites["secondary"]["resetsAt"], fiber_rs::objetivos::parsear_tiempo_rfc3339("2026-12-14T04:03:55Z").unwrap());
        assert!(parsear("Sin sesión\n").is_none());
        assert!(pide_inicio_sesion("Error: Please sign in to view account usage."));
        assert!(!pide_inicio_sesion("Gemini Models\tWeekly Limit Remaining\t37%"));
    }
}
