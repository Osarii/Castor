//! Dos lecturas de reloj cada cinco segundos; sin consultas de disco ni procesos.
use std::{sync::mpsc::{self, Sender, RecvTimeoutError}, time::{Duration, Instant, SystemTime}};
use tauri::Emitter;

/// Retrocesos o ajustes pequeños del reloj no se consideran suspensión.
pub fn hubo_suspension(pared: Duration, monotono: Duration) -> bool {
    pared.saturating_sub(monotono) > Duration::from_secs(60)
}

pub struct Vigilante(Sender<()>);
impl Vigilante {
    pub fn detener(&self) { let _ = self.0.send(()); }
}
impl Drop for Vigilante {
    fn drop(&mut self) { self.detener(); }
}

pub fn iniciar(app: tauri::AppHandle) -> std::io::Result<Vigilante> {
    let (fin, esperar) = mpsc::channel();
    std::thread::Builder::new().name("quimera-despertar".into()).stack_size(256 * 1024).spawn(move || {
        let (mut pared, mut monotono) = (SystemTime::now(), Instant::now());
        while matches!(esperar.recv_timeout(Duration::from_secs(5)), Err(RecvTimeoutError::Timeout)) {
            let (nueva_pared, nuevo_monotono) = (SystemTime::now(), Instant::now());
            if hubo_suspension(nueva_pared.duration_since(pared).unwrap_or_default(), nuevo_monotono.duration_since(monotono)) {
                if let Err(e) = app.emit("corridas-despertar", ()) { log::warn!("No se pudo avisar del despertar: {e}"); }
            }
            (pared, monotono) = (nueva_pared, nuevo_monotono);
        }
    })?;
    Ok(Vigilante(fin))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relojes_simulados_detectan_suspension_sin_confundir_latencia() {
        let s = Duration::from_secs;
        assert!(hubo_suspension(s(3605), s(5)));
        assert!(!hubo_suspension(s(5), s(5)));
        assert!(!hubo_suspension(s(120), s(120)));
        assert!(!hubo_suspension(s(65), s(5)));
        assert!(!hubo_suspension(s(0), s(5)));
    }
}
