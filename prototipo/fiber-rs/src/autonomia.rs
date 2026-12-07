//! Orquestación de objetivos persistentes y despacho de tareas.
//!
//! El trabajador ejecuta las tareas autorizadas reutilizando el trait `EjecutorMision`,
//! aplica estrictamente la política de intentos y nunca acepta veredictos ni cambios de permisos
//! provenientes de una IA.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use serde_json::{json, Value};
use uuid::Uuid;

use crate::contracts::sha256_hex;
use crate::evidence::EvidenciaCorrida;
use crate::misiones_activas::MisionesActivas;
use crate::mission::{validar_manifiesto, ManifiestoMision};
use crate::objetivo_reinicio::identidad_arranque;
use crate::objetivo_resultado::guardar_resultado;
use crate::objetivos::*;
use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use crate::runner::EjecutorMision;

/// Procesa comandos del contrato de objetivos.
pub fn comando(
    data: &Path,
    _ejecutor: Arc<dyn EjecutorMision>,
    accion: &str,
    datos: Value,
) -> Result<Value, String> {
    // No necesita el almacén: se atiende antes de abrirlo para no esperar su bloqueo.
    if accion == "comprobar_proveedores" {
        return consultas::comprobar_proveedores();
    }

    if let Some(resultado) = crate::fases_integracion::comando_de_fase(data, accion, &datos) {
        return resultado;
    }

    match accion {
        "estado_carpeta" | "preparar_carpeta" => consultas::carpeta(accion, &datos),
        "listar" | "listar_si_cambio" => consultas::listar(data, accion, &datos),
        "listar_plantillas" => JsonObjetivosStore::listar_plantillas_solo_lectura(data),
        "eventos" => consultas::eventos(data, &datos),
        "reporte" => consultas::reporte(data, &datos),
        "volver_a_auditar" => reauditoria::comando(data, &datos),
        _ => comando_con_escritura(data, accion, datos),
    }
}

fn comando_con_escritura(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    let mut store = JsonObjetivosStore::abrir_escritura(data)?;
    match accion {
        "guardar_plantilla" => creacion::guardar_plantilla(&mut store, &datos),
        "crear" | "previsualizar" => creacion::crear_o_previsualizar(data, &mut store, accion, datos),
        "memoria" => consultas::memoria(&store, &datos),
        "comprobar_plan_host" => consultas::comprobar_plan_host(&store, &datos),
        "proponer_division" => creacion::proponer_division(&store, &datos),
        _ => mutaciones::ejecutar(data, store, accion, datos),
    }
}

mod consultas;
mod creacion;
mod mutaciones;

#[cfg(test)]
#[path = "autonomia/pruebas_aprobacion.rs"]
mod pruebas_aprobacion;

mod concurrente;
mod despacho;
pub(crate) mod intento;
mod reauditoria;
pub use despacho::{paso, paso_objetivo};

mod trabajador;
pub use trabajador::{iniciar, Trabajador};
