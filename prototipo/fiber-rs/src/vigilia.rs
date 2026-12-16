//! Evita que la Mac entre en reposo mientras haya fases corriendo (`caffeinate`).
//! En otros sistemas no hace nada.

use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

/// Respaldo por si algo quedara colgado; la siguiente fase vuelve a lanzarlo.
const TOPE_SEGUNDOS: &str = "28800";

#[derive(Default)]
struct Estado {
    fases: usize,
    proceso: Option<Child>,
}

#[derive(Default)]
pub struct Vigilia(Mutex<Estado>);

/// Mientras exista una, el equipo se mantiene despierto.
pub struct Desvelo<'a>(&'a Vigilia);

pub static GLOBAL: Vigilia = Vigilia(Mutex::new(Estado { fases: 0, proceso: None }));

impl Vigilia {
    pub fn tomar(&self) -> Desvelo<'_> {
        let mut estado = self.0.lock().unwrap_or_else(|e| e.into_inner());
        estado.fases += 1;
        let vivo = estado.proceso.as_mut().is_some_and(|p| matches!(p.try_wait(), Ok(None)));
        if cfg!(target_os = "macos") && !vivo {
            // `-w` lo apaga solo si Quimera se cierra o se cae. Si no arranca, la fase sigue igual.
            estado.proceso = Command::new("/usr/bin/caffeinate")
                .args(["-i", "-t", TOPE_SEGUNDOS, "-w", &std::process::id().to_string()])
                .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
                .spawn().ok();
        }
        Desvelo(self)
    }

    #[cfg(test)]
    pub(crate) fn pid(&self) -> Option<u32> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).proceso.as_ref().map(Child::id)
    }
}

impl Drop for Desvelo<'_> {
    fn drop(&mut self) {
        let mut estado = self.0.0.lock().unwrap_or_else(|e| e.into_inner());
        estado.fases -= 1;
        if estado.fases == 0 {
            if let Some(mut proceso) = estado.proceso.take() {
                let _ = proceso.kill();
                let _ = proceso.wait();
            }
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn un_solo_caffeinate_mientras_quede_alguna_fase() {
        let vigilia = Vigilia::default();
        let primera = vigilia.tomar();
        let pid = vigilia.pid().expect("caffeinate arrancó");
        let segunda = vigilia.tomar();
        assert_eq!(vigilia.pid(), Some(pid));
        drop(primera);
        assert!(crate::proceso::vivo(pid));
        drop(segunda);
        assert_eq!(vigilia.pid(), None);
        assert!(!crate::proceso::vivo(pid), "no debe quedar el proceso ni como zombi");
    }

    #[test]
    fn si_el_tope_lo_apago_la_siguiente_fase_lo_vuelve_a_lanzar() {
        let vigilia = Vigilia::default();
        let _primera = vigilia.tomar();
        let viejo = vigilia.pid().unwrap();
        {
            let mut estado = vigilia.0.lock().unwrap();
            estado.proceso.as_mut().unwrap().kill().unwrap();
            estado.proceso.as_mut().unwrap().wait().unwrap();
        }
        let _segunda = vigilia.tomar();
        assert_ne!(vigilia.pid(), Some(viejo));
        assert!(crate::proceso::vivo(vigilia.pid().unwrap()));
    }
}
