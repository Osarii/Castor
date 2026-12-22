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
    Diario {
        hora: String,
    },
    Semanal {
        dias: Vec<i64>,
        hora: String,
    },
    Intervalo {
        minutos: u32,
    },
    Carpeta {
        carpeta: PathBuf,
        #[serde(default)]
        extension: Option<String>,
        #[serde(default)]
        subcarpetas: bool,
    },
    Fase {
        proyecto_id: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Paso {
    Agente {
        #[serde(default)]
        id: String,
        #[serde(default)]
        nombre: Option<String>,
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
    #[serde(default)]
    pub pasos: Vec<RegistroPaso>,
    #[serde(default)]
    pub disparador: serde_json::Value,
    #[serde(default)]
    pub prueba: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistroPaso {
    pub id: String,
    pub nombre: Option<String>,
    pub estado: Estado,
    pub inicio: i64,
    pub fin: Option<i64>,
    pub entrada: String,
    pub salida: Option<String>,
    pub salida_json: Option<serde_json::Value>,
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
    Disparador,
}

impl Corrida {
    pub fn nueva(automatizacion: &Automatizacion, motivo: Motivo, ahora: i64) -> Self {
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
            pasos: Vec::new(),
            disparador: serde_json::Value::Null,
            prueba: false,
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
    pub fn validar_paso(&self, indice: usize) -> Result<(), String> {
        let paso = self.pasos.get(indice).ok_or("No se encontró el paso.")?;
        paso.validar()?;
        let mut anteriores = std::collections::HashSet::new();
        for (i, p) in self.pasos.iter().take(indice + 1).enumerate() {
            let id = p.id(i);
            validar_id(&id)?;
            if anteriores.contains(&id) {
                return Err(format!("El paso «{id}» está repetido."));
            }
            if i < indice {
                anteriores.insert(id);
            }
        }
        let Paso::Agente { instruccion, .. } = paso;
        crate::datos::validar_referencias(instruccion, &anteriores, &paso.id(indice))
    }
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
            Disparador::Intervalo { minutos } => {
                if *minutos < 5 || *minutos > 525600 {
                    return Err("El intervalo debe ser de 5 minutos a un año.".into());
                }
            }
            Disparador::Carpeta {
                carpeta, extension, ..
            } => {
                if !carpeta.is_absolute() || !carpeta.is_dir() {
                    return Err("Elegí una carpeta absoluta existente.".into());
                }
                if extension
                    .as_ref()
                    .is_some_and(|e| e.len() > 32 || !e.chars().all(|c| c.is_ascii_alphanumeric()))
                {
                    return Err(
                        "La extensión debe contener solo letras y números, sin punto.".into(),
                    );
                }
            }
            Disparador::Fase { proyecto_id } => validar_id(proyecto_id)?,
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
        let mut anteriores = std::collections::HashSet::new();
        for (i, paso) in self.pasos.iter().enumerate() {
            paso.validar()?;
            let id = paso.id(i);
            validar_id(&id)?;
            if !anteriores.insert(id.clone()) {
                return Err(format!("El paso «{id}» está repetido."));
            }
            let Paso::Agente { instruccion, .. } = paso;
            crate::datos::validar_referencias(instruccion, &anteriores, &id)?;
        }
        Ok(())
    }
}

impl Paso {
    pub fn id(&self, indice: usize) -> String {
        let Self::Agente { id, .. } = self;
        if id.is_empty() {
            format!("paso_{}", indice + 1)
        } else {
            id.clone()
        }
    }
    pub fn normalizar(pasos: &mut [Self]) {
        for (i, paso) in pasos.iter_mut().enumerate() {
            let nuevo = paso.id(i);
            let Self::Agente { id, .. } = paso;
            *id = nuevo;
        }
    }
    pub fn validar(&self) -> Result<(), String> {
        match self {
            Self::Agente {
                agente,
                cuenta,
                instruccion,
                carpeta,
                nombre,
                ..
            } => {
                if nombre.as_ref().is_some_and(|n| n.chars().count() > 120) {
                    return Err("El nombre del paso admite hasta 120 caracteres.".into());
                }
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
