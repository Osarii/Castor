use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub mision: String,
    pub compuerta: String,
    pub estado: String,
    pub decision: String,
}

pub trait EnviadorAvisos {
    fn enviar(&self, aviso: &Aviso) -> Result<(), String>;
}

#[derive(Default)]
pub struct ControlAvisos {
    estados: HashMap<(String, String), String>,
}

impl ControlAvisos {
    pub fn observar(
        &mut self,
        aviso: Aviso,
        enviador: &dyn EnviadorAvisos,
    ) -> Result<bool, String> {
        let key = (aviso.mision.clone(), aviso.compuerta.clone());
        if self.estados.get(&key) == Some(&aviso.estado) {
            return Ok(false);
        }
        enviador.enviar(&aviso)?;
        self.estados.insert(key, aviso.estado);
        Ok(true)
    }
}

pub struct AvisadorLocal;

impl EnviadorAvisos for AvisadorLocal {
    fn enviar(&self, aviso: &Aviso) -> Result<(), String> {
        #[cfg(target_os = "macos")]
        {
            let title = "Weir: decisión pendiente";
            let body = format!(
                "Misión {} · {} · {}",
                aviso.mision, aviso.compuerta, aviso.decision
            );
            let escape = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            let script = format!(
                "display notification \"{}\" with title \"{}\"",
                escape(&body),
                escape(title)
            );
            let status = std::process::Command::new("/usr/bin/osascript")
                .args(["-e", &script])
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err("No se pudo mostrar la notificación local".into());
            }
        }
        if let Ok(url) = std::env::var("WEIR_AVISOS_WEBHOOK_URL") {
            let parsed = reqwest::Url::parse(&url).map_err(|e| e.to_string())?;
            if !matches!(parsed.scheme(), "https" | "http") || parsed.host_str().is_none() {
                return Err("URL de webhook inválida".into());
            }
            let payload = serde_json::json!({"mision": aviso.mision, "compuerta": aviso.compuerta, "texto": aviso.decision});
            reqwest::blocking::Client::new()
                .post(parsed)
                .timeout(std::time::Duration::from_secs(3))
                .json(&payload)
                .send()
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    struct Doble(Cell<usize>);
    impl EnviadorAvisos for Doble {
        fn enviar(&self, _: &Aviso) -> Result<(), String> {
            self.0.set(self.0.get() + 1);
            Ok(())
        }
    }
    #[test]
    fn una_vez_por_estado_de_compuerta() {
        let sender = Doble(Cell::new(0));
        let mut control = ControlAvisos::default();
        let mut aviso = Aviso {
            mision: "m1".into(),
            compuerta: "aprobación".into(),
            estado: "espera".into(),
            decision: "Aprobar tarea".into(),
        };
        assert_eq!(control.observar(aviso.clone(), &sender), Ok(true));
        assert_eq!(control.observar(aviso.clone(), &sender), Ok(false));
        aviso.estado = "error".into();
        assert_eq!(control.observar(aviso, &sender), Ok(true));
        assert_eq!(sender.0.get(), 2);
    }
}
