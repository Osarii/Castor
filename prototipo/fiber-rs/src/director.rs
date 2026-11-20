//! Director offline: compila una plantilla Markdown explícita en un candidato PlanV2.
//! Port de `src/director.mjs`: nunca ejecuta ni sigue texto libre del documento.

use serde::{Deserialize, Serialize};

use crate::contracts::{plan_hash, sha256_hex, validate_plan, Budget, PlanTask, PlanV2, ProviderSpec, PLAN_SCHEMA};
use crate::dag::validate_dag;

pub const DIRECTOR_SCHEMA: &str = "orchestor.director/v1";
pub const MAX_SPECIFICATION_BYTES: usize = 96 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RequisitoEvidencia {
    pub text: String,
    pub section: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrechaDirector {
    pub code: String,
    pub message: String,
    pub section: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoDirector {
    pub schema: String,
    pub status: String,
    pub objective: String,
    pub requirements: Vec<RequisitoEvidencia>,
    pub gaps: Vec<BrechaDirector>,
    pub plan: Option<PlanV2>,
    pub plan_sha: Option<String>,
    pub source_sha: String,
}

fn extraer_requisitos(markdown: &str) -> Vec<RequisitoEvidencia> {
    let mut found = Vec::new();
    let mut section = "Documento".to_string();
    for raw in markdown.lines() {
        let trim = raw.trim();
        if let Some(resto) = trim.strip_prefix('#') {
            let titulo = resto.trim_start_matches('#').trim();
            if !titulo.is_empty() {
                section = titulo.to_string();
                continue;
            }
        }
        let bullet = trim
            .strip_prefix("- ")
            .or_else(|| trim.strip_prefix("* "))
            .map(str::trim);
        if let Some(b) = bullet {
            if !b.is_empty() && b.chars().count() <= 500 {
                found.push(RequisitoEvidencia {
                    text: b.to_string(),
                    section: section.clone(),
                });
            }
        }
    }
    found.into_iter().take(128).collect()
}

struct BloqueTarea {
    id: String,
    lineas: Vec<String>,
    section: String,
}

fn extraer_bloques_tarea(markdown: &str) -> Vec<BloqueTarea> {
    let mut bloques: Vec<BloqueTarea> = Vec::new();
    let mut actual: Option<BloqueTarea> = None;

    for raw in markdown.lines() {
        let trim = raw.trim();
        if let Some(resto) = trim.strip_prefix("### ") {
            if let Some(b) = actual.take() {
                bloques.push(b);
            }
            let id = resto.trim().to_ascii_lowercase();
            let valido = id.len() >= 3
                && id.len() <= 64
                && id.as_bytes()[0].is_ascii_alphanumeric()
                && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-');
            if valido {
                actual = Some(BloqueTarea {
                    section: format!("Tareas / {id}"),
                    id,
                    lineas: Vec::new(),
                });
            }
            continue;
        }
        if let Some(ref mut b) = actual {
            b.lineas.push(raw.to_string());
        }
    }
    if let Some(b) = actual {
        bloques.push(b);
    }
    bloques
}

fn campo(lineas: &[String], etiqueta: &str) -> String {
    let pref = format!("{}:", etiqueta.to_ascii_lowercase());
    for l in lineas {
        let trim = l.trim().trim_start_matches('-').trim_start_matches('*').trim();
        let lower = trim.to_ascii_lowercase();
        if lower.starts_with(&pref) {
            return trim[pref.len()..].trim().to_string();
        }
    }
    String::new()
}

fn lista_campos(lineas: &[String], etiqueta: &str) -> Vec<String> {
    let pref = format!("{}:", etiqueta.to_ascii_lowercase());
    let mut out = Vec::new();
    for l in lineas {
        let trim = l.trim().trim_start_matches('-').trim_start_matches('*').trim();
        let lower = trim.to_ascii_lowercase();
        if lower.starts_with(&pref) {
            let val = trim[pref.len()..].trim();
            if !val.is_empty() {
                out.push(val.to_string());
            }
        }
    }
    out
}

fn csv(valor: &str) -> Vec<String> {
    if valor.is_empty() || valor.eq_ignore_ascii_case("none") {
        return vec![];
    }
    valor
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Compila un brief Markdown en un candidato PlanV2 validado contra contratos y DAG.
pub fn compile_brief(objective: &str, specification: &str) -> ResultadoDirector {
    let obj = objective.trim().to_string();
    let source_sha = sha256_hex(specification);
    let mut gaps = Vec::new();
    let evidence = extraer_requisitos(specification);

    if obj.chars().count() < 12 {
        gaps.push(BrechaDirector {
            code: "OBJECTIVE_REQUIRED".into(),
            message: "Indica un objetivo de al menos 12 caracteres.".into(),
            section: "Objetivo".into(),
        });
    }
    if specification.trim().is_empty() {
        gaps.push(BrechaDirector {
            code: "SPECIFICATION_REQUIRED".into(),
            message: "Pega una especificación Markdown o importa un Plan v2.".into(),
            section: "Especificación".into(),
        });
        return ResultadoDirector {
            schema: DIRECTOR_SCHEMA.into(),
            status: "NEEDS_INPUT".into(),
            objective: obj,
            requirements: vec![],
            gaps,
            plan: None,
            plan_sha: None,
            source_sha,
        };
    }
    if specification.len() > MAX_SPECIFICATION_BYTES {
        gaps.push(BrechaDirector {
            code: "SPECIFICATION_TOO_LARGE".into(),
            message: "La especificación supera el límite permitido.".into(),
            section: "Especificación".into(),
        });
        return ResultadoDirector {
            schema: DIRECTOR_SCHEMA.into(),
            status: "NEEDS_INPUT".into(),
            objective: obj,
            requirements: evidence,
            gaps,
            plan: None,
            plan_sha: None,
            source_sha,
        };
    }

    let bloques = extraer_bloques_tarea(specification);
    if bloques.is_empty() {
        gaps.push(BrechaDirector {
            code: "TASKS_REQUIRED".into(),
            message: "Usa ## Tareas y un encabezado ### id-de-tarea por tarea.".into(),
            section: "Tareas".into(),
        });
    }

    let mut tasks = Vec::new();
    for b in bloques {
        let owner = campo(&b.lineas, "Owner");
        let write_scope = csv(&campo(&b.lineas, "Write scope"));
        let depends_on = csv(&campo(&b.lineas, "Depends on"));
        let acceptance_criteria = lista_campos(&b.lineas, "Acceptance");
        let name = campo(&b.lineas, "Provider");
        let model = campo(&b.lineas, "Model");
        let timeout_ms: u64 = campo(&b.lineas, "Timeout ms").parse().unwrap_or(0);
        let context_bytes: u64 = campo(&b.lineas, "Context bytes").parse().unwrap_or(0);
        let output_bytes: u64 = campo(&b.lineas, "Output bytes").parse().unwrap_or(0);
        let verification_commands: Vec<Vec<String>> = lista_campos(&b.lineas, "Verify")
            .into_iter()
            .map(|c| c.split_whitespace().map(str::to_string).collect())
            .collect();

        if owner.is_empty()
            || write_scope.is_empty()
            || acceptance_criteria.is_empty()
            || name.is_empty()
            || model.is_empty()
            || timeout_ms == 0
            || context_bytes == 0
            || output_bytes == 0
            || verification_commands.is_empty()
        {
            gaps.push(BrechaDirector {
                code: "TASK_FIELDS_REQUIRED".into(),
                message: format!(
                    "La tarea {} necesita Owner, Write scope, Acceptance, Provider, Model, los tres presupuestos y Verify.",
                    b.id
                ),
                section: b.section,
            });
        }

        tasks.push(PlanTask {
            id: b.id,
            owner,
            write_scope,
            depends_on,
            acceptance_criteria,
            provider: ProviderSpec {
                name,
                model,
                budget: Budget {
                    timeout_ms,
                    context_bytes,
                    output_bytes,
                },
            },
            verification_commands,
        });
    }

    let mut plan = None;
    let mut plan_sha = None;
    if gaps.is_empty() {
        let candidato = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: obj.clone(),
            disposable_only: true,
            tasks,
        };
        match validate_plan(&candidato).and_then(|_| validate_dag(&candidato)) {
            Ok(()) => {
                if let Ok(val) = serde_json::to_value(&candidato) {
                    plan_sha = Some(plan_hash(&val));
                }
                plan = Some(candidato);
            }
            Err(e) => {
                gaps.push(BrechaDirector {
                    code: e,
                    message: "El contrato Plan v2 rechazó el borrador; corrige los campos indicados.".into(),
                    section: "Validación del contrato".into(),
                });
            }
        }
    }

    ResultadoDirector {
        schema: DIRECTOR_SCHEMA.into(),
        status: if gaps.is_empty() { "VALID" } else { "NEEDS_INPUT" }.into(),
        objective: obj,
        requirements: evidence,
        gaps,
        plan,
        plan_sha,
        source_sha,
    }
}

/// Valida e importa directamente un PlanV2 ya construido.
pub fn import_plan(plan: PlanV2) -> ResultadoDirector {
    let source_sha = sha256_hex(&serde_json::to_string(&plan).unwrap_or_default());
    match validate_plan(&plan).and_then(|_| validate_dag(&plan)) {
        Ok(()) => {
            let psha = serde_json::to_value(&plan).ok().map(|v| plan_hash(&v));
            ResultadoDirector {
                schema: DIRECTOR_SCHEMA.into(),
                status: "VALID".into(),
                objective: plan.objective.clone(),
                requirements: vec![],
                gaps: vec![],
                plan: Some(plan),
                plan_sha: psha,
                source_sha,
            }
        }
        Err(e) => ResultadoDirector {
            schema: DIRECTOR_SCHEMA.into(),
            status: "NEEDS_INPUT".into(),
            objective: String::new(),
            requirements: vec![],
            gaps: vec![BrechaDirector {
                code: e,
                message: "El Plan v2 importado no pasó la validación real.".into(),
                section: "Importación".into(),
            }],
            plan: None,
            plan_sha: None,
            source_sha,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BRIEF_VALIDO: &str = r#"
## Tareas

### tarea-nucleo
- Owner: codex
- Write scope: src/nucleo.js, tests/nucleo.test.js
- Depends on: none
- Acceptance: Pasa todas las pruebas unitarias
- Provider: codex
- Model: default
- Timeout ms: 60000
- Context bytes: 4096
- Output bytes: 4096
- Verify: true
"#;

    #[test]
    fn compila_brief_markdown_valido_y_detecta_brechas_si_falta_objetivo() {
        let ok = compile_brief("Construir módulo de facturación", BRIEF_VALIDO);
        assert_eq!(ok.status, "VALID");
        assert!(ok.plan.is_some());
        assert!(ok.plan_sha.is_some());

        let mal = compile_brief("Corto", BRIEF_VALIDO);
        assert_eq!(mal.status, "NEEDS_INPUT");
        assert!(mal.gaps.iter().any(|g| g.code == "OBJECTIVE_REQUIRED"));
    }
}
