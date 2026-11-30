//! Contratos de plan v2, JSON canónico determinista, hashes SHA-256 y rutas protegidas.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

pub const PLAN_SCHEMA: &str = "orchestor.plan/v2";
pub const STATE_SCHEMA: &str = "orchestor.state/v2";

pub const PROTECTED_PATHS: &[&str] = &[
    ".git",
    ".osari",
    ".orchestor",
    ".worktrees",
    "contracts",
    "orchestor.md",
    "agents.md",
    "claude.md",
    ".cursorrules",
    "docs/rules",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Budget {
    pub timeout_ms: u64,
    pub context_bytes: u64,
    pub output_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProviderSpec {
    pub name: String,
    pub model: String,
    pub budget: Budget,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanTask {
    pub id: String,
    pub owner: String,
    pub write_scope: Vec<String>,
    pub depends_on: Vec<String>,
    pub acceptance_criteria: Vec<String>,
    pub provider: ProviderSpec,
    pub verification_commands: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanV2 {
    pub schema: String,
    pub objective: String,
    pub disposable_only: bool,
    pub tasks: Vec<PlanTask>,
}

/// Ordena recursivamente las claves de objetos JSON para obtener serialización canónica.
fn ordenar_json(valor: &Value) -> Value {
    match valor {
        Value::Object(mapa) => {
            let mut claves: Vec<&String> = mapa.keys().collect();
            claves.sort();
            let mut nuevo = Map::new();
            for k in claves {
                nuevo.insert(k.clone(), ordenar_json(&mapa[k]));
            }
            Value::Object(nuevo)
        }
        Value::Array(items) => Value::Array(items.iter().map(ordenar_json).collect()),
        otro => otro.clone(),
    }
}

/// Serializa cualquier valor JSON en forma canónica (claves ordenadas, sin espacios extra).
pub fn canonical_json(valor: &Value) -> String {
    serde_json::to_string(&ordenar_json(valor)).unwrap_or_default()
}

pub fn sha256_hex(texto: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(texto.as_bytes());
    hex::encode(hasher.finalize())
}

/// Calcula el hash determinista de un plan v2 (idéntico a `planHash` en Node).
pub fn plan_hash(plan: &Value) -> String {
    sha256_hex(&format!("{PLAN_SCHEMA}\n{}\n", canonical_json(plan)))
}

/// Calcula el hash de aprobación (idéntico a `approvalHash` en Node).
pub fn approval_hash(plan_sha: &str, base_sha: &str) -> String {
    sha256_hex(&format!("orchestor.approval/v2\n{plan_sha}\n{base_sha}\n"))
}

/// Calcula el hash determinista de un recibo del puente (idéntico a `receiptHash` en Node).
pub fn receipt_hash(receipt: &Value) -> String {
    sha256_hex(&format!(
        "orchestor.bridge-receipt/v1\n{}\n",
        canonical_json(receipt)
    ))
}

/// Indica si una ruta relativa toca alguna ruta protegida del repositorio.
pub fn es_ruta_protegida(ruta: &str) -> bool {
    let norm = ruta.trim().replace('\\', "/").to_lowercase();
    let limpia = norm.trim_start_matches("./");
    if limpia.split('/').any(|p| p == ".git" || p == ".ssh" || p == ".aws" || p == ".gnupg"
        || p.starts_with(".env") || p == "id_rsa" || p == "id_ed25519" || p == "id_ecdsa" || p == "id_dsa"
        || p.ends_with(".pem") || p.ends_with(".key") || p.ends_with(".p12") || p.ends_with(".pfx")) { return true; }
    PROTECTED_PATHS.iter().any(|p| {
        let prot = p.to_lowercase();
        limpia == prot || limpia.starts_with(&format!("{prot}/"))
    })
}

/// Valida las invariantes básicas de un PlanV2.
pub fn validate_plan(plan: &PlanV2) -> Result<(), String> {
    if plan.schema != PLAN_SCHEMA {
        return Err(format!("ORCH_SCHEMA_INVALID: se esperaba {PLAN_SCHEMA}"));
    }
    if plan.objective.trim().is_empty() || plan.objective.chars().count() > 1200 {
        return Err("ORCH_OBJECTIVE_INVALID: objetivo debe tener entre 1 y 1200 caracteres".into());
    }
    if !plan.disposable_only {
        return Err("ORCH_DISPOSABLE_REQUIRED: disposable_only debe ser true".into());
    }
    if plan.tasks.is_empty() {
        return Err("ORCH_TASKS_EMPTY: el plan debe tener al menos una tarea".into());
    }
    for t in &plan.tasks {
        if t.id.trim().is_empty() {
            return Err("ORCH_TASK_ID_EMPTY: toda tarea requiere id".into());
        }
        if t.write_scope.is_empty() {
            return Err(format!(
                "ORCH_WRITE_SCOPE_EMPTY: tarea {} sin write_scope",
                t.id
            ));
        }
        for s in &t.write_scope {
            if es_ruta_protegida(s) || s.contains("..") {
                return Err(format!("ORCH_PROTECTED_PATH: alcance prohibido '{s}'"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonical_json_ordena_claves_anidadas() {
        let a = json!({"b": 1, "a": {"z": true, "m": 2}});
        let b = json!({"a": {"m": 2, "z": true}, "b": 1});
        assert_eq!(canonical_json(&a), canonical_json(&b));
        assert_eq!(plan_hash(&a), plan_hash(&b));
    }

    #[test]
    fn detecta_rutas_protegidas() {
        assert!(es_ruta_protegida(".git/config"));
        assert!(es_ruta_protegida("CLAUDE.md"));
        assert!(es_ruta_protegida("docs/rules/seguridad.md"));
        assert!(!es_ruta_protegida("src/modulo.js"));
    }

    #[test]
    fn valida_plan_y_rechaza_alcances_protegidos() {
        let mut plan = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Construir módulo de pruebas".into(),
            disposable_only: true,
            tasks: vec![PlanTask {
                id: "t1".into(),
                owner: "codex".into(),
                write_scope: vec!["src/a.js".into()],
                depends_on: vec![],
                acceptance_criteria: vec!["pasa pruebas".into()],
                provider: ProviderSpec {
                    name: "codex".into(),
                    model: "default".into(),
                    budget: Budget {
                        timeout_ms: 60_000,
                        context_bytes: 4096,
                        output_bytes: 4096,
                    },
                },
                verification_commands: vec![vec!["true".into()]],
            }],
        };
        assert!(validate_plan(&plan).is_ok());

        plan.tasks[0].write_scope = vec![".git/hooks".into()];
        assert!(validate_plan(&plan).is_err());
    }

    #[test]
    fn approval_hash_y_receipt_hash_son_deterministas() {
        let a = approval_hash("abc", "def");
        let b = approval_hash("abc", "def");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);

        let r1 = receipt_hash(&json!({"b": 2, "a": 1}));
        let r2 = receipt_hash(&json!({"a": 1, "b": 2}));
        assert_eq!(r1, r2);
    }
}
