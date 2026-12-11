use crate::{
    evidencia_fase,
    isolation::{Aislamiento, ModoAislamiento, SolicitudAislada},
    planificacion_fases::ruta_local,
};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::atomic::AtomicBool};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Accion {
    Navegar,
    Clic,
    Escribir,
    Seleccionar,
    Get,
    Cli,
    Cargo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paso {
    pub titulo: String,
    pub explicacion: String,
    pub ruta: String,
    pub accion: Accion,
    pub selector: Option<String>,
    pub texto: Option<String>,
    pub esperado: Option<String>,
}

impl Paso {
    pub(super) fn valido_web(&self) -> bool {
        let selector_valido =
            |s: &str| !s.trim().is_empty() && s.len() <= 240 && !s.chars().any(char::is_control);
        ruta_local(&self.ruta)
            && !self.titulo.trim().is_empty()
            && !self.explicacion.trim().is_empty()
            && self.esperado.as_deref().is_none_or(selector_valido)
            && match self.accion {
                Accion::Navegar => self.selector.is_none() && self.texto.is_none(),
                Accion::Clic => {
                    self.selector.as_deref().is_some_and(selector_valido) && self.texto.is_none()
                }
                Accion::Escribir | Accion::Seleccionar => {
                    self.selector.as_deref().is_some_and(selector_valido)
                        && self.texto.as_ref().is_some_and(|s| {
                            !s.is_empty() && s.len() <= 120 && !s.chars().any(char::is_control)
                        })
                }
                _ => false,
            }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoPaso {
    Funciono,
    Fallido,
    NoEjecutado,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResultadoPaso {
    pub titulo: String,
    pub explicacion: String,
    pub ruta: String,
    pub estado: EstadoPaso,
    pub captura: Option<String>,
    pub respuesta: Option<String>,
    pub error: Option<String>,
}

pub enum EvidenciaPaso {
    Captura(String),
    Respuesta {
        texto: String,
        error: Option<String>,
    },
}

impl ResultadoPaso {
    fn desde(paso: &Paso, estado: EstadoPaso) -> Self {
        Self {
            titulo: paso.titulo.clone(),
            explicacion: paso.explicacion.clone(),
            ruta: paso.ruta.clone(),
            estado,
            captura: None,
            respuesta: None,
            error: None,
        }
    }

    pub fn omitido(paso: &Paso, error: &str) -> Self {
        Self {
            error: Some(crate::secretos::redactar(error)),
            ..Self::desde(paso, EstadoPaso::NoEjecutado)
        }
    }
}

pub fn ejecutar(
    pasos: &[Paso],
    progreso: &mut dyn FnMut(usize) -> Result<(), String>,
    mut ejecutar_paso: impl FnMut(usize, &Paso) -> Result<EvidenciaPaso, String>,
) -> Result<Vec<ResultadoPaso>, String> {
    pasos
        .iter()
        .enumerate()
        .map(|(i, paso)| {
            progreso(i + 1)?;
            let mut resultado = ResultadoPaso::desde(paso, EstadoPaso::Funciono);
            match ejecutar_paso(i, paso) {
                Ok(EvidenciaPaso::Captura(id)) => resultado.captura = Some(id),
                Ok(EvidenciaPaso::Respuesta { texto, error }) => {
                    resultado.respuesta = Some(crate::secretos::redactar(&texto));
                    resultado.error = error.map(|e| crate::secretos::redactar(&e));
                    if resultado.error.is_some() {
                        resultado.estado = EstadoPaso::Fallido;
                    }
                }
                Err(error) => {
                    resultado.estado = EstadoPaso::Fallido;
                    resultado.error = Some(crate::secretos::redactar(&error));
                }
            }
            Ok(resultado)
        })
        .collect()
}

pub fn consultar(origen: &str, paso: &Paso) -> Result<EvidenciaPaso, String> {
    if !ruta_local(&paso.ruta) {
        return Err("La ruta del endpoint no es local.".into());
    }
    let ev = evidencia_fase::pedir(origen, &paso.ruta);
    let estado = ev["estado"].as_u64().ok_or_else(|| {
        ev["aviso"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("El servidor local no devolvió un estado HTTP.")
            .to_owned()
    })?;
    let texto = ev["respuesta"].as_str().unwrap_or_default();
    Ok(EvidenciaPaso::Respuesta {
        texto: format!("HTTP {estado}\n{texto}"),
        error: (!(200..300).contains(&estado))
            .then(|| format!("El servidor respondió HTTP {estado}.")),
    })
}

pub fn cli(
    repo: &Path,
    paso: &Paso,
    aislamiento: &dyn Aislamiento,
    cancelar: &AtomicBool,
) -> Result<EvidenciaPaso, String> {
    let bin = crate::scope_audit::ruta_segura(repo, &paso.ruta)?;
    let opcion = paso
        .texto
        .as_deref()
        .filter(|op| matches!(*op, "--help" | "--version"))
        .ok_or("El comando informativo no está admitido.")?;
    if !bin.is_file() {
        return Err("El ejecutable declarado en package.json no existe en la copia.".into());
    }
    let temporal = (paso.accion == Accion::Cargo)
        .then(super::contexto::CarpetaTemporal::nueva)
        .transpose()?;
    let (programa, args, escritura, tiempo) = if let Some(carpeta) = &temporal {
        let salida = carpeta.0.canonicalize().map_err(|e| e.to_string())?;
        (
            "cargo",
            vec![
                "run".into(),
                "--offline".into(),
                "--locked".into(),
                "--target-dir".into(),
                salida.to_string_lossy().into_owned(),
                "--".into(),
                opcion.into(),
            ],
            vec![salida],
            25_000,
        )
    } else {
        (
            "bun",
            vec![
                "--bun".into(),
                "run".into(),
                bin.to_string_lossy().into_owned(),
                opcion.into(),
            ],
            vec![],
            8_000,
        )
    };
    let sol = SolicitudAislada {
        limpiar_descendientes: false,
        programa: programa.into(),
        args,
        cwd: repo.into(),
        lectura_rx: vec![repo.into()],
        escritura_rw: escritura,
        denegadas: vec![],
        permitir_red: false,
        modo: ModoAislamiento::ContenedorEstricto,
        permitir_llavero_agy: false,
        env: vec![],
        timeout_ms: Some(tiempo),
        silence_timeout_ms: None,
    };
    let salida = aislamiento.ejecutar_cancelable(&sol, cancelar)?;
    let texto = format!(
        "Código de salida {}\n{}\n{}",
        salida.exit_code,
        crate::runner::diagnostic_text(&salida.stdout, 4000),
        crate::runner::diagnostic_text(&salida.stderr, 2000)
    );
    Ok(EvidenciaPaso::Respuesta {
        texto,
        error: (salida.exit_code != 0)
            .then(|| format!("El comando terminó con código {}.", salida.exit_code)),
    })
}

pub fn con_servidor<T>(
    repo: &Path,
    commit: &str,
    cancelar: &AtomicBool,
    tiempo_ms: u64,
    usar: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    let paquete = evidencia_fase::leer_paquete(repo)
        .ok_or("No se encontró package.json con un script dev para levantar el servidor.")?;
    let script = evidencia_fase::script_dev(&paquete)
        .ok_or("No hay un script dev para levantar el servidor.")?;
    let aislamiento = crate::isolation::aislamiento_nativo();
    if evidencia_fase::usa_dependencias(&paquete) {
        let plan = crate::preparacion::plan_automatico(repo, commit)?
            .ok_or("No hay una preparación de dependencias compatible para la copia.")?;
        // Se reutiliza la instalación bloqueada y sin scripts de fases; la red de la app sigue limitada al puerto local.
        crate::preparacion::envolver(
            Some(&plan),
            repo,
            &*aislamiento,
            cancelar,
            &|_, _| Ok(()),
            true,
            || evidencia_fase::con_servidor(repo, script, &*aislamiento, cancelar, tiempo_ms, usar),
        )
        .map(|(valor, _)| valor)
    } else {
        evidencia_fase::con_servidor(repo, script, &*aislamiento, cancelar, tiempo_ms, usar)
    }
}
