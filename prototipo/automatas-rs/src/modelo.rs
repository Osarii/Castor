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
        #[serde(flatten)]
        fallos: Fallos,
    },
    Archivo {
        #[serde(default)]
        id: String,
        #[serde(default)]
        titulo: Option<String>,
        carpeta: PathBuf,
        nombre: String,
        contenido: String,
        #[serde(default)]
        reemplazar: bool,
        #[serde(flatten)]
        fallos: Fallos,
    },
    Condicion {
        id: String,
        #[serde(default)]
        nombre: Option<String>,
        reglas: Vec<Regla>,
        #[serde(default)]
        union: Union,
        si: Vec<Paso>,
        no: Vec<Paso>,
        #[serde(flatten)]
        fallos: Fallos,
    },
    Repetir {
        id: String,
        #[serde(default)]
        nombre: Option<String>,
        lista: String,
        #[serde(default = "tope_predeterminado")]
        tope: u32,
        pasos: Vec<Paso>,
        #[serde(flatten)]
        fallos: Fallos,
    },
    #[serde(untagged)]
    Desconocido(serde_json::Value),
}

fn tope_predeterminado() -> u32 {
    20
}
fn espera_predeterminada() -> u32 {
    5
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fallos {
    #[serde(default)]
    pub reintentos: u32,
    #[serde(default = "espera_predeterminada")]
    pub espera_segundos: u32,
    #[serde(default)]
    pub si_falla: SiFalla,
}
impl Default for Fallos {
    fn default() -> Self {
        Self {
            reintentos: 0,
            espera_segundos: 5,
            si_falla: SiFalla::Detener,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiFalla {
    #[default]
    Detener,
    Seguir,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Union {
    #[default]
    Todas,
    Alguna,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regla {
    pub valor: String,
    pub operador: Operador,
    #[serde(default)]
    pub comparar: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operador {
    Igual,
    Distinto,
    Contiene,
    NoContiene,
    Vacio,
    NoVacio,
    Mayor,
    Menor,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solicitud: Option<crate::Solicitud>,
    #[serde(default)]
    pub tiempo_activo: i64,
    #[serde(default)]
    pub reanudada: bool,
    #[serde(default)]
    pub revision: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistroPaso {
    pub id: String,
    pub nombre: Option<String>,
    pub estado: Estado,
    pub inicio: i64,
    pub fin: Option<i64>,
    #[serde(default)]
    pub ruta: String,
    #[serde(default)]
    pub intento: u32,
    #[serde(default)]
    pub reintentos: u32,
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
    ListaConAvisos,
    Omitida,
    EsperaAprobacion,
    Rechazada,
    Ejecutando,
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
            solicitud: None,
            tiempo_activo: 0,
            reanudada: false,
            revision: 0,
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
        let mut pasos = self.pasos.clone();
        Paso::normalizar(&mut pasos);
        let paso = pasos.get(indice).ok_or("No se encontró el paso.")?;
        crate::control::preparar_prueba(&pasos, &paso.id(indice)).map(|_| ())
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
        crate::control::validar_pasos(&self.pasos)
    }
}

impl Paso {
    pub fn id(&self, indice: usize) -> String {
        let id = match self {
            Self::Archivo { id, .. }
            | Self::Agente { id, .. }
            | Self::Condicion { id, .. }
            | Self::Repetir { id, .. } => id.as_str(),
            Self::Desconocido(v) => v["id"].as_str().unwrap_or(""),
        };
        if id.is_empty() {
            format!("paso_{}", indice + 1)
        } else {
            id.into()
        }
    }
    pub fn nombre(&self) -> Option<String> {
        match self {
            Self::Agente { nombre, .. }
            | Self::Condicion { nombre, .. }
            | Self::Repetir { nombre, .. } => nombre.clone(),
            Self::Archivo { titulo, .. } => titulo.clone(),
            Self::Desconocido(v) => v["nombre"].as_str().map(str::to_owned),
        }
    }
    pub fn fallos(&self) -> Fallos {
        match self {
            Self::Archivo { fallos, .. }
            | Self::Agente { fallos, .. }
            | Self::Condicion { fallos, .. }
            | Self::Repetir { fallos, .. } => fallos.clone(),
            Self::Desconocido(_) => Fallos::default(),
        }
    }
    pub fn normalizar(pasos: &mut [Self]) {
        for (i, paso) in pasos.iter_mut().enumerate() {
            let nuevo = paso.id(i);
            match paso {
                Self::Archivo { id, .. } | Self::Agente { id, .. } => *id = nuevo,
                Self::Condicion { id, si, no, .. } => {
                    *id = nuevo;
                    Self::normalizar(si);
                    Self::normalizar(no);
                }
                Self::Repetir { id, pasos, .. } => {
                    *id = nuevo;
                    Self::normalizar(pasos);
                }
                Self::Desconocido(_) => {}
            }
        }
    }
    pub fn cambia(&self) -> bool {
        match self {
            Self::Archivo { .. } => true,
            Self::Condicion { si, no, .. } => si.iter().chain(no).any(Self::cambia),
            Self::Repetir { pasos, .. } => pasos.iter().any(Self::cambia),
            _ => false,
        }
    }
    pub fn validar(&self) -> Result<(), String> {
        let fallos = self.fallos();
        if self.cambia() && fallos.reintentos != 0 {
            return Err("Los pasos que hacen cambios no admiten reintentos.".into());
        }
        if fallos.reintentos > 3 || !(5..=600).contains(&fallos.espera_segundos) {
            return Err("Revisá los reintentos y la espera (5 a 600 segundos).".into());
        }
        if self.nombre().is_some_and(|n| n.chars().count() > 120) {
            return Err("El nombre del paso admite hasta 120 caracteres.".into());
        }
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
            Self::Archivo {
                carpeta, nombre, ..
            } => {
                if !carpeta.is_absolute()
                    || !carpeta.is_dir()
                    || carpeta.to_string_lossy().contains("{{")
                {
                    return Err("Elegí una carpeta fija existente.".into());
                }
                let mut literal = nombre.clone();
                for (referencia, _) in crate::datos::referencias(nombre)? {
                    literal = literal.replacen(referencia, "dato", 1);
                }
                if crate::cambios::contiene_texto_invisible(nombre) {
                    return Err("El nombre del archivo no es válido.".into());
                }
                crate::validar_nombre_archivo(&literal)?;
            }
            Self::Condicion { reglas, .. } if reglas.is_empty() => {
                return Err("Agregá una regla a la condición.".into());
            }
            Self::Repetir { tope, .. } if !(1..=100).contains(tope) => {
                return Err("El tope debe ser de 1 a 100.".into());
            }
            Self::Desconocido(v)
                if matches!(
                    v["tipo"].as_str(),
                    Some("agente" | "condicion" | "repetir" | "archivo") | None
                ) =>
            {
                return Err("El paso tiene datos inválidos.".into());
            }
            _ => {}
        }
        Ok(())
    }
}
