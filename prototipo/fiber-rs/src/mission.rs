//! Contratos de misión S0, manifiestos, preflight, presupuesto y veredictos
//! (port de `server/mission-orchestration.mjs`).

use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::contracts::sha256_hex;

pub const MISSION_SCHEMA: &str = "orchestor.mission/v1";
pub const MAX_REPAIRS: u32 = 2;
pub const MAX_OBJECTIVE_CHARS: usize = 1200;
/// Agentes que pueden escribir su `write_scope` como implementadores.
pub const MISSION_IMPLEMENTERS: &[&str] = &["claude", "codex", "antigravity", "gemini", "personalizado"];
/// Agentes que pueden supervisar o auditar en solo lectura.
pub const MISSION_REVIEWERS: &[&str] = &["claude", "codex", "antigravity", "gemini", "personalizado", "deepseek", "openrouter"];
/// Supervisor y auditor por omisión cuando el manifiesto no los indica.
pub const SUPERVISOR_POR_DEFECTO: &str = "claude";
pub const AUDITOR_POR_DEFECTO: &str = "claude";

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum VeredictoAuditoria {
    Pass,
    Repair,
    Block,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProyectoManifiesto {
    pub id: String,
    pub repo: String,
    pub base_commit: String,
    #[serde(default)]
    pub test_command: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfigModelo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub esfuerzo: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AsignacionMision {
    pub id: String,
    pub agent: String,
    pub write_scope: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<ConfigModelo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PresupuestoManifiesto {
    pub max_provider_invocations: u32,
    #[serde(default)]
    pub max_repairs: Option<u32>,
    #[serde(default)]
    pub timeout_per_invocation_ms: Option<u64>,
    /// Ausente: 20 minutos sin bytes por stdout/stderr.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub silence_timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManifiestoMision {
    #[serde(skip)]
    pub turno: crate::turno_operador::TurnoOperador,
    pub schema: String,
    #[serde(default)]
    pub name: Option<String>,
    pub project: ProyectoManifiesto,
    pub objective: String,
    #[serde(default)]
    pub plantilla: Option<String>,
    #[serde(default)]
    pub datos_proyecto: Option<Value>,
    pub assignments: Vec<AsignacionMision>,
    pub authorized_files: Vec<String>,
    #[serde(default)]
    pub budget: Option<PresupuestoManifiesto>,
    /// Agente que hace de supervisor (`claude` si falta).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervisor: Option<String>,
    /// Agente que hace de auditor (`claude` si falta).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auditor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervisor_config: Option<ConfigModelo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auditor_config: Option<ConfigModelo>,
}

impl ManifiestoMision {
    pub fn agente_supervisor(&self) -> &str {
        self.supervisor.as_deref().unwrap_or(SUPERVISOR_POR_DEFECTO)
    }
    pub fn agente_auditor(&self) -> &str {
        self.auditor.as_deref().unwrap_or(AUDITOR_POR_DEFECTO)
    }
    pub fn auditor_mismo_proveedor(&self) -> bool {
        self.assignments.iter().any(|a| a.agent == self.agente_auditor())
    }

    pub fn modelo_auditoria(&self) -> Option<ConfigModelo> {
        let mut cfg = self.auditor_config.clone().unwrap_or_default();
        if self.auditor_mismo_proveedor() && cfg.esfuerzo.is_none() && cfg.modelo.is_none()
            && matches!(self.agente_auditor(), "codex" | "claude" | "antigravity")
        {
            let esfuerzos = ["low", "medium", "high", "xhigh", "max"];
            let mayor = self.assignments.iter().filter(|a| a.agent == self.agente_auditor())
                .filter_map(|a| a.config.as_ref()?.esfuerzo.as_deref())
                .filter_map(|e| esfuerzos.iter().position(|v| *v == e)).max().unwrap_or(1);
            cfg.esfuerzo = Some(esfuerzos[(mayor + 1).clamp(2, 4)].into());
        }
        Some(cfg)
    }

    /// Todos los agentes que la misión va a invocar, sin repetir.
    pub fn agentes_usados(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![self.agente_supervisor().into(), self.agente_auditor().into()];
        v.extend(self.assignments.iter().map(|a| a.agent.clone()));
        v.sort();
        v.dedup();
        v
    }
}

/// Valida los roles de revisión: agentes soportados y parámetros de modelo.
pub fn validar_roles(m: &ManifiestoMision) -> Result<(), String> {
    for (agente, cfg) in [
        (m.agente_supervisor(), m.supervisor_config.as_ref()),
        (m.agente_auditor(), m.auditor_config.as_ref()),
    ] {
        if crate::revision_api::admite(agente) && cfg.and_then(|c| c.modelo.as_ref()).is_none() {
            return Err(format!("Selecciona el modelo que usará {agente} para revisar por API."));
        }
    }
    let configs = [m.supervisor_config.as_ref(), m.auditor_config.as_ref()]
        .into_iter()
        .chain(m.assignments.iter().map(|a| a.config.as_ref()));
    for cfg in configs.flatten() {
        for modelo in cfg.modelo.iter() {
            if !valor_modelo_valido(modelo) {
                return Err("MANIFEST_MODEL_INVALID: modelo vacío, demasiado largo o con caracteres no permitidos".into());
            }
        }
        for esfuerzo in cfg.esfuerzo.iter() {
            if !["low", "medium", "high", "xhigh", "max"].contains(&esfuerzo.as_str()) {
                return Err("MANIFEST_EFFORT_INVALID: esfuerzo debe ser low, medium, high, xhigh o max".into());
            }
        }
    }
    for (rol, agente) in [("supervisor", m.agente_supervisor()), ("auditor", m.agente_auditor())] {
        if !MISSION_REVIEWERS.contains(&agente) {
            return Err(format!(
                "MANIFEST_ROLE_AGENT_INVALID: el {rol} '{agente}' no está soportado; usa uno de: {}",
                MISSION_REVIEWERS.join(", ")
            ));
        }
    }
    Ok(())
}

pub(crate) fn valor_modelo_valido(v: &str) -> bool {
    !v.is_empty() && !v.starts_with('-') && v.len() <= 64 && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:/-".contains(&b))
}

/// Presupuesto de invocaciones para una misión S0:
/// 1 Supervisor + (1 + max_repairs) * (implementadores + 1 Auditor).
pub fn invocation_budget(implementers: &[&str], max_repairs: u32) -> u32 {
    let n = implementers.len() as u32;
    1 + (1 + max_repairs) * (n + 1)
}

/// Lee y valida un manifiesto de misión S0 (preflight).
pub fn cargar_y_validar_manifiesto(ruta: &Path) -> Result<(ManifiestoMision, String), String> {
    let texto = std::fs::read_to_string(ruta)
        .map_err(|e| format!("MANIFEST_READ_FAILED: no se pudo leer manifiesto: {e}"))?;
    let sha = sha256_hex(&texto);
    let manifiesto: ManifiestoMision =
        serde_json::from_str(&texto).map_err(|e| format!("MANIFEST_INVALID_JSON: {e}"))?;
    validar_manifiesto(&manifiesto)?;
    Ok((manifiesto, sha))
}

/// Valida las invariantes de S0 de un manifiesto de misión.
pub fn validar_manifiesto(m: &ManifiestoMision) -> Result<(), String> {
    if m.budget.as_ref().is_some_and(|b| b.silence_timeout_ms == Some(0)) {
        return Err("MANIFEST_SILENCE_INVALID: silence_timeout_ms debe ser mayor que cero".into());
    }
    let obj = m.objective.trim();
    if obj.is_empty() || obj.chars().count() > MAX_OBJECTIVE_CHARS {
        return Err(format!(
            "MANIFEST_OBJECTIVE_LIMIT: el objetivo debe tener entre 1 y {MAX_OBJECTIVE_CHARS} caracteres"
        ));
    }
    if m.project.id.trim().is_empty() || m.project.base_commit.trim().is_empty() {
        return Err(
            "MANIFEST_PROJECT_INVALID: project.id y project.base_commit son obligatorios".into(),
        );
    }
    if m.assignments.is_empty() {
        return Err("MANIFEST_ASSIGNMENTS_EMPTY: se requiere al menos una asignación".into());
    }
    let mut archivos_asignados = HashSet::new();
    for a in &m.assignments {
        if !MISSION_IMPLEMENTERS.contains(&a.agent.as_str()) {
            return Err(format!(
                "MANIFEST_AGENT_INVALID: agente no soportado '{}'; usa uno de: {}",
                a.agent,
                MISSION_IMPLEMENTERS.join(", ")
            ));
        }
        if a.write_scope.is_empty() {
            return Err(format!(
                "MANIFEST_SCOPE_EMPTY: asignación '{}' sin write_scope",
                a.id
            ));
        }
        for archivo in &a.write_scope {
            if !crate::scope_audit::patron_valido(archivo) {
                return Err(format!("MANIFEST_PROTECTED_FILE: '{archivo}'"));
            }
            if !archivos_asignados.insert(archivo.clone()) {
                return Err(format!(
                    "MANIFEST_SCOPE_OVERLAP: archivo '{archivo}' duplicado entre agentes"
                ));
            }
        }
    }
    if m.assignments.len() > 1 && archivos_asignados.contains("**") {
        return Err("MANIFEST_SCOPE_OVERLAP: todo el proyecto se solapa con los demás agentes".into());
    }
    let autorizados: HashSet<String> = m.authorized_files.iter().cloned().collect();
    if autorizados != archivos_asignados {
        return Err("MANIFEST_AUTHORIZED_MISMATCH: authorized_files debe coincidir exactamente con la unión de write_scope".into());
    }
    validar_roles(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifiesto_valido() -> ManifiestoMision {
        ManifiestoMision { turno: Default::default(),
            schema: "orchestor.e2e-manifest/v1".into(),
            name: Some("Prueba S0".into()),
            project: ProyectoManifiesto {
                id: "project-1".into(),
                repo: "/tmp/repo".into(),
                base_commit: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
                test_command: Some("cargo test".into()),
            },
            objective: "Construir módulo de pruebas con alcance acotado.".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
            assignments: vec![
                AsignacionMision {
                    id: "codex-1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/a.js".into(), "tests/a.test.js".into()],
                    config: None,
                },
                AsignacionMision {
                    id: "agy-1".into(),
                    agent: "antigravity".into(),
                    write_scope: vec!["src/b.js".into(), "tests/b.test.js".into()],
                    config: None,
                },
            ],
            authorized_files: vec![
                "src/a.js".into(),
                "tests/a.test.js".into(),
                "src/b.js".into(),
                "tests/b.test.js".into(),
            ],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 10,
                max_repairs: Some(2),
                timeout_per_invocation_ms: Some(900_000), silence_timeout_ms: None,
            }),
        }
    }

    #[test]
    fn admite_raiz_y_todo_el_proyecto_sin_aceptar_patrones_ambiguos() {
        for alcance in [vec!["**"], vec!["index.html", "package.json", "assets/**"]] {
            let mut m = manifiesto_valido();
            m.assignments.truncate(1);
            m.assignments[0].write_scope = alcance.iter().map(|p| (*p).into()).collect();
            m.authorized_files = m.assignments[0].write_scope.clone();
            assert!(validar_manifiesto(&m).is_ok());
        }
        for ruta in ["*", "***", "**/src", "../**", ".env", ".git/**", "key.pem", "C:/fuera", "/tmp/otro", "src//**"] {
            let mut m = manifiesto_valido();
            m.assignments.truncate(1);
            m.assignments[0].write_scope = vec![ruta.into()];
            m.authorized_files = vec![ruta.into()];
            assert!(validar_manifiesto(&m).is_err(), "{ruta}");
        }
        let mut m = manifiesto_valido();
        m.assignments[0].write_scope = vec!["**".into()];
        m.authorized_files = m.assignments.iter().flat_map(|a| a.write_scope.clone()).collect();
        assert!(validar_manifiesto(&m).unwrap_err().contains("OVERLAP"));
    }

    #[test]
    fn silencio_lee_presupuestos_anteriores_y_respeta_configuracion() {
        let previo = serde_json::json!({"max_provider_invocations":3});
        let b: PresupuestoManifiesto = serde_json::from_value(previo.clone()).unwrap();
        assert_eq!(b.silence_timeout_ms, None);
        let mut configurado = previo;
        configurado["silence_timeout_ms"] = serde_json::json!(12345);
        let b: PresupuestoManifiesto = serde_json::from_value(configurado).unwrap();
        assert_eq!(b.silence_timeout_ms, Some(12345));
        assert_eq!(serde_json::to_value(b).unwrap()["silence_timeout_ms"], 12345);
    }

    #[test]
    fn calcula_presupuesto_de_invocaciones() {
        assert_eq!(
            invocation_budget(&["codex", "antigravity"], MAX_REPAIRS),
            10
        );
        assert_eq!(invocation_budget(&["codex"], 1), 5);
    }

    #[test]
    fn valida_modelo_y_esfuerzo_antes_de_invocar_agentes() {
        let mut m = manifiesto_valido();
        m.supervisor_config = Some(ConfigModelo { modelo: Some("--evil".into()), esfuerzo: None });
        assert!(validar_roles(&m).unwrap_err().starts_with("MANIFEST_MODEL_INVALID:"));
        m.supervisor_config = Some(ConfigModelo { modelo: None, esfuerzo: Some("turbo".into()) });
        assert!(validar_roles(&m).unwrap_err().starts_with("MANIFEST_EFFORT_INVALID:"));
    }

    #[test]
    fn valida_manifiesto_y_rechaza_objetivo_largo_o_solapamiento() {
        let mut m = manifiesto_valido();
        assert!(validar_manifiesto(&m).is_ok());

        m.objective = "a".repeat(MAX_OBJECTIVE_CHARS + 1);
        assert!(validar_manifiesto(&m)
            .unwrap_err()
            .contains("OBJECTIVE_LIMIT"));

        let mut m2 = manifiesto_valido();
        m2.assignments[1].write_scope.push("src/a.js".into());
        assert!(validar_manifiesto(&m2)
            .unwrap_err()
            .contains("SCOPE_OVERLAP"));
    }
}
