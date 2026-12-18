//! Revisión por API con el prompt y los lotes que prepara el auditor. El transporte no recibe herramientas.
use crate::{api_cli::{Informe, Registro}, isolation::{ModoAislamiento, SalidaAislada, SolicitudAislada}, provider_usage::UsoProveedor};
use std::{path::Path, sync::{OnceLock, atomic::{AtomicBool, Ordering}}};

type Consultar = dyn Fn(&str, &str, &str) -> Result<(String, UsoProveedor), String> + Send + Sync;
pub fn admite(agente: &str) -> bool { matches!(agente, "deepseek" | "openrouter") }
static CONSULTAR: OnceLock<Box<Consultar>> = OnceLock::new();
static DISPONIBLE: OnceLock<fn(&str) -> bool> = OnceLock::new();

pub fn conectar(disponible: fn(&str) -> bool, consultar: impl Fn(&str, &str, &str) -> Result<(String, UsoProveedor), String> + Send + Sync + 'static) {
    let _ = DISPONIBLE.set(disponible);
    let _ = CONSULTAR.set(Box::new(consultar));
}

pub fn disponible(agente: &str) -> bool { DISPONIBLE.get().is_some_and(|f| f(agente)) }

pub(crate) fn solicitud(agente: &str, cwd: &Path, prompt: &str) -> SolicitudAislada {
    SolicitudAislada {
        limpiar_descendientes: false,
        programa: agente.into(), args: vec!["-p".into(), prompt.into()], cwd: cwd.into(),
        lectura_rx: vec![], escritura_rw: vec![], denegadas: vec![], permitir_red: true,
        modo: ModoAislamiento::ContenedorEstricto, permitir_llavero_agy: false, env: vec![],
        timeout_ms: None, silence_timeout_ms: None,
    }
}

pub(crate) fn ejecutar(
    sol: &SolicitudAislada, agente: &str, registro: Option<Registro<'_>>, cancelado: &AtomicBool,
) -> Result<SalidaAislada, String> {
    if cancelado.load(Ordering::SeqCst) { return Err("RUN_CANCELLED: corrida cancelada".into()); }
    let mut args = sol.args.chunks_exact(2);
    let modelo = args.find(|a| a[0] == "--model").map(|a| a[1].as_str())
        .ok_or("Indica un identificador de modelo para el rol de revisión por API.")?;
    let prompt = args.find(|a| a[0] == "-p").map(|a| a[1].as_str()).ok_or("Falta el prompt de revisión.")?;
    let consulta = CONSULTAR.get().ok_or("La revisión por API requiere Quimera de escritorio.")?;
    let cuenta = registro.as_ref().map(|r| crate::api_costos::Cuenta::abrir(r.datos, r.proyecto)).transpose()?;
    let resultado = consulta(agente, modelo, prompt);
    if let (Some(cuenta), Some(Registro { informe, .. })) = (cuenta, registro) {
        let Informe { costo, detener, .. } = informe;
        let calculado = cuenta.calcular(Some(modelo), resultado.as_ref().ok().map(|(_, uso)| uso));
        *detener = cuenta.registrar(&calculado)?;
        *costo = Some(calculado);
    }
    if cancelado.load(Ordering::SeqCst) { return Err("RUN_CANCELLED: corrida cancelada".into()); }
    let (texto, uso) = resultado?;
    Ok(SalidaAislada { exit_code: 0, stdout: serde_json::json!({"result":texto, "uso":uso}).to_string(), stderr: String::new() })
}
