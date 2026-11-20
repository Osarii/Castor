//! Límite B5-A del Director generativo (port de `src/generative-director.mjs`).
//! Nunca invoca modelos reales: la generación se abstrae detrás de `trait ProveedorPlanificacion`.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::contracts::{plan_hash, sha256_hex, validate_plan, Budget, PlanTask, PlanV2, ProviderSpec, PLAN_SCHEMA};
use crate::dag::validate_dag;

pub const GENERATIVE_DIRECTOR_SCHEMA: &str = "orchestor.generative-director/v1";
pub const OFFLINE_FIXTURE_AUTHORIZATION: &str = "I_AUTHORIZE_ORCHESTOR_OFFLINE_PLANNING_FIXTURE";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolicitudPlanificacion {
    pub schema: String,
    pub request_id: String,
    pub objective: String,
    pub specification_sha: String,
    pub provider: String,
    pub model: String,
    pub budget: Budget,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RespuestaPlanificacion {
    pub request_id: String,
    pub plan: PlanV2,
}

/// Contrato de proveedor de planificación (en producción o pruebas con doble offline).
pub trait ProveedorPlanificacion: Send + Sync {
    fn generar_plan(&self, solicitud: &SolicitudPlanificacion) -> Result<RespuestaPlanificacion, String>;
}

/// Crea una solicitud validada de planificación B5-A.
pub fn create_planning_request(
    objective: &str,
    specification: &str,
    provider: &str,
    model: &str,
    budget: Budget,
) -> Result<SolicitudPlanificacion, String> {
    let obj = objective.trim();
    if obj.chars().count() < 12 || obj.chars().count() > 1200 {
        return Err("GD_OBJECTIVE_INVALID: el objetivo debe tener entre 12 y 1200 caracteres".into());
    }
    if provider.trim().is_empty() || model.trim().is_empty() {
        return Err("GD_PROVIDER_INVALID: provider y model son obligatorios".into());
    }
    Ok(SolicitudPlanificacion {
        schema: GENERATIVE_DIRECTOR_SCHEMA.into(),
        request_id: Uuid::new_v4().to_string(),
        objective: obj.to_string(),
        specification_sha: sha256_hex(specification),
        provider: provider.trim().to_string(),
        model: model.trim().to_string(),
        budget,
    })
}

/// Valida que el plan devuelto corresponda a la solicitud y cumpla PlanV2 + DAG.
pub fn validate_generated_plan(
    solicitud: &SolicitudPlanificacion,
    respuesta: &RespuestaPlanificacion,
) -> Result<String, String> {
    if respuesta.request_id != solicitud.request_id {
        return Err("GD_REQUEST_MISMATCH: el request_id no coincide".into());
    }
    validate_plan(&respuesta.plan)?;
    validate_dag(&respuesta.plan)?;
    let val = serde_json::to_value(&respuesta.plan).map_err(|e| e.to_string())?;
    Ok(plan_hash(&val))
}

/// Doble offline determinista para pruebas (requiere token explícito de fixture).
pub struct ProveedorOfflineFixture {
    pub autorizacion: String,
}

impl ProveedorPlanificacion for ProveedorOfflineFixture {
    fn generar_plan(&self, solicitud: &SolicitudPlanificacion) -> Result<RespuestaPlanificacion, String> {
        if self.autorizacion != OFFLINE_FIXTURE_AUTHORIZATION {
            return Err("GD_OFFLINE_AUTH_REQUIRED".into());
        }
        Ok(RespuestaPlanificacion {
            request_id: solicitud.request_id.clone(),
            plan: PlanV2 {
                schema: PLAN_SCHEMA.into(),
                objective: solicitud.objective.clone(),
                disposable_only: true,
                tasks: vec![PlanTask {
                    id: "fixture-task".into(),
                    owner: solicitud.provider.clone(),
                    write_scope: vec!["src/fixture.js".into()],
                    depends_on: vec![],
                    acceptance_criteria: vec!["pruebas en verde".into()],
                    provider: ProviderSpec {
                        name: solicitud.provider.clone(),
                        model: solicitud.model.clone(),
                        budget: solicitud.budget.clone(),
                    },
                    verification_commands: vec![vec!["true".into()]],
                }],
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genera_y_valida_plan_con_doble_offline_y_rechaza_sin_autorizacion() {
        let req = create_planning_request(
            "Automatizar conciliación de facturas",
            "Especificación de prueba",
            "codex",
            "default",
            Budget {
                timeout_ms: 60_000,
                context_bytes: 4096,
                output_bytes: 4096,
            },
        )
        .unwrap();

        let sin_auth = ProveedorOfflineFixture {
            autorizacion: "INVALIDO".into(),
        };
        assert!(sin_auth.generar_plan(&req).is_err());

        let con_auth = ProveedorOfflineFixture {
            autorizacion: OFFLINE_FIXTURE_AUTHORIZATION.into(),
        };
        let resp = con_auth.generar_plan(&req).unwrap();
        let sha = validate_generated_plan(&req, &resp).unwrap();
        assert_eq!(sha.len(), 64);
    }
}
