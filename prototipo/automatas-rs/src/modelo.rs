use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Automatizacion {
    pub id: String,
    pub proyecto_id: String,
    pub nombre: String,
    pub disparador: Disparador,
    pub pasos: Vec<Paso>,
    pub salida: Salida,
    pub pausada: bool,
    pub creada: i64,
    pub proxima: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntradaAutomatizacion {
    pub id: Option<String>,
    pub proyecto_id: String,
    pub nombre: String,
    pub disparador: Disparador,
    pub pasos: Vec<Paso>,
    pub salida: Salida,
    pub pausada: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Disparador {
    Manual,
    Diario { hora: String },
    Semanal { dias: Vec<i64>, hora: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Paso {
    Agente {
        agente: String,
        cuenta: Option<String>,
        instruccion: String,
        carpeta: PathBuf,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Salida {
    pub aviso: bool,
    pub chat_proyecto: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Corrida {
    pub id: String,
    pub automatizacion_id: String,
    pub proyecto_id: String,
    pub inicio: i64,
    pub fin: Option<i64>,
    pub estado: Estado,
    pub motivo: Motivo,
    pub resumen: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Corriendo,
    Lista,
    Error,
    Cancelada,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motivo {
    Horario,
    Manual,
    Atrasada,
}

impl Corrida {
    pub(crate) fn nueva(automatizacion: &Automatizacion, motivo: Motivo, ahora: i64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            automatizacion_id: automatizacion.id.clone(),
            proyecto_id: automatizacion.proyecto_id.clone(),
            inicio: ahora,
            fin: None,
            estado: Estado::Corriendo,
            motivo,
            resumen: None,
            error: None,
        }
    }
}

pub fn validar_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || id.len() > 100
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("El identificador debe tener entre 1 y 100 caracteres y usar solo letras ASCII, números, guion o guion bajo.".into());
    }
    Ok(())
}

pub(crate) fn hora_local(hora: &str) -> Option<NaiveTime> {
    let [a, b, b':', c, d] = *hora.as_bytes() else {
        return None;
    };
    [a, b, c, d]
        .iter()
        .all(u8::is_ascii_digit)
        .then(|| NaiveTime::parse_from_str(hora, "%H:%M").ok())
        .flatten()
}

impl EntradaAutomatizacion {
    pub fn validar(&self) -> Result<(), String> {
        validar_id(&self.proyecto_id)?;
        if let Some(id) = &self.id {
            validar_id(id)?;
        }
        if self.nombre.trim().is_empty() || self.nombre.chars().count() > 120 {
            return Err("El nombre debe tener entre 1 y 120 caracteres.".into());
        }
        match &self.disparador {
            Disparador::Manual => {}
            Disparador::Diario { hora } | Disparador::Semanal { hora, .. } => {
                if hora_local(hora).is_none() {
                    return Err("La hora debe tener el formato HH:MM de 24 horas.".into());
                }
            }
        }
        if let Disparador::Semanal { dias, .. } = &self.disparador {
            let mut vistos = [false; 7];
            if dias.is_empty()
                || dias.iter().any(|&dia| {
                    !(1..=7).contains(&dia)
                        || std::mem::replace(&mut vistos[(dia - 1) as usize], true)
                })
            {
                return Err(
                    "Elige uno o más días del 1 (lunes) al 7 (domingo), sin repetir.".into(),
                );
            }
        }
        if !(1..=5).contains(&self.pasos.len()) {
            return Err("La automatización debe tener entre 1 y 5 pasos.".into());
        }
        self.pasos.iter().try_for_each(Paso::validar)
    }
}

impl Paso {
    pub fn validar(&self) -> Result<(), String> {
        match self {
            Self::Agente {
                agente,
                cuenta,
                instruccion,
                carpeta,
            } => {
                if agente != "codex" {
                    return Err("El único agente disponible para automatizaciones es Codex.".into());
                }
                if let Some(cuenta) = cuenta {
                    validar_id(cuenta)?;
                }
                if instruccion.trim().is_empty() || instruccion.chars().count() > 8000 {
                    return Err("La instrucción debe tener entre 1 y 8000 caracteres.".into());
                }
                if !carpeta.is_absolute() || !carpeta.is_dir() {
                    return Err(
                        "La carpeta debe ser una ruta absoluta a un directorio existente.".into(),
                    );
                }
            }
        }
        Ok(())
    }
}
