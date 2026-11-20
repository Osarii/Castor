use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Comprobacion {
    Continuidad,
    Recuperacion,
    Sustitucion,
    Paralelismo,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ObservacionInput {
    pub comprobacion: Comprobacion,
    pub aprobada: bool,
    pub notas: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ObservacionHost {
    #[serde(flatten)]
    pub entrada: ObservacionInput,
    pub fecha: String,
}

impl ObservacionInput {
    pub(crate) fn registrar(self) -> Result<ObservacionHost, String> {
        if self.notas.trim().is_empty() || self.notas.chars().count() > 1000 {
            return Err("Describa lo observado en 1 a 1000 caracteres".into());
        }
        Ok(ObservacionHost {
            entrada: self,
            fecha: chrono::Utc::now().to_rfc3339(),
        })
    }
}
