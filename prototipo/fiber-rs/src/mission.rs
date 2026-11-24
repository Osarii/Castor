//! Contratos de misión S0, manifiestos, preflight, presupuesto y veredictos
//! (port de `server/mission-orchestration.mjs`).

use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::contracts::{es_ruta_protegida, sha256_hex};

pub const MISSION_SCHEMA: &str = "orchestor.mission/v1";
pub const MAX_REPAIRS: u32 = 2;
pub const MAX_OBJECTIVE_CHARS: usize = 1200;
/// Agentes que pueden escribir su `write_scope` como implementadores.
pub const MISSION_IMPLEMENTERS: &[&str] = &["claude", "codex", "antigravity"];
/// Agentes que pueden supervisar o auditar en solo lectura.
pub const MISSION_REVIEWERS: &[&str] = &["claude", "codex", "antigravity"];
/// Supervisor y auditor por omisión cuando el manifiesto no los indica.
pub const SUPERVISOR_POR_DEFECTO: &str = "claude";
pub const AUDITOR_POR_DEFECTO: &str = "claude";
pub const MISSION_ROOTS: &[&str] = &["src/", "tests/", "workflows/", "docs/"];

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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AsignacionMision {
    pub id: String,
    pub agent: String,
    pub write_scope: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PresupuestoManifiesto {
    pub max_provider_invocations: u32,
    #[serde(default)]
    pub max_repairs: Option<u32>,
    #[serde(default)]
    pub timeout_per_invocation_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManifiestoMision {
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
    /// Agente que hace de auditor (`claude` si falta). Nunca puede ser un implementador.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auditor: Option<String>,
}

impl ManifiestoMision {
    pub fn agente_supervisor(&self) -> &str {
        self.supervisor.as_deref().unwrap_or(SUPERVISOR_POR_DEFECTO)
    }
    pub fn agente_auditor(&self) -> &str {
        self.auditor.as_deref().unwrap_or(AUDITOR_POR_DEFECTO)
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

/// Valida los roles de revisión: agentes soportados y auditor independiente de los implementadores.
pub fn validar_roles(m: &ManifiestoMision) -> Result<(), String> {
    for (rol, agente) in [("supervisor", m.agente_supervisor()), ("auditor", m.agente_auditor())] {
        if !MISSION_REVIEWERS.contains(&agente) {
            return Err(format!(
                "MANIFEST_ROLE_AGENT_INVALID: el {rol} '{agente}' no está soportado; usa uno de: {}",
                MISSION_REVIEWERS.join(", ")
            ));
        }
    }
    let auditor = m.agente_auditor();
    if m.assignments.iter().any(|a| a.agent == auditor) {
        return Err(format!(
            "AUDITOR_NOT_INDEPENDENT: el auditor '{auditor}' también implementa; elige otro agente para auditar"
        ));
    }
    Ok(())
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
            if es_ruta_protegida(archivo) || archivo.contains("..") {
                return Err(format!("MANIFEST_PROTECTED_FILE: '{archivo}'"));
            }
            if !MISSION_ROOTS.iter().any(|r| archivo.starts_with(r)) {
                return Err(format!(
                    "MANIFEST_ROOT_INVALID: '{archivo}' fuera de raíces permitidas"
                ));
            }
            if !archivos_asignados.insert(archivo.clone()) {
                return Err(format!(
                    "MANIFEST_SCOPE_OVERLAP: archivo '{archivo}' duplicado entre agentes"
                ));
            }
        }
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
        ManifiestoMision {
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
            assignments: vec![
                AsignacionMision {
                    id: "codex-1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/a.js".into(), "tests/a.test.js".into()],
                },
                AsignacionMision {
                    id: "agy-1".into(),
                    agent: "antigravity".into(),
                    write_scope: vec!["src/b.js".into(), "tests/b.test.js".into()],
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
                timeout_per_invocation_ms: Some(900_000),
            }),
        }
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
