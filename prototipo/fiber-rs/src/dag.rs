//! Validación de grafo acíclico dirigido (DAG) y selección de tareas listas.

use std::collections::{HashMap, HashSet};

use crate::contracts::{validate_plan, PlanV2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoTareaDag {
    Pendiente,
    EnCurso,
    Completada,
    Fallida,
}

/// Valida que el plan no tenga ids duplicados, dependencias inexistentes ni ciclos.
pub fn validate_dag(plan: &PlanV2) -> Result<(), String> {
    validate_plan(plan)?;

    let mut ids = HashSet::new();
    for t in &plan.tasks {
        if !ids.insert(t.id.as_str()) {
            return Err(format!("ORCH_M05B1_DUPLICATE_TASK: {}", t.id));
        }
    }

    let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
    for t in &plan.tasks {
        for dep in &t.depends_on {
            if !ids.contains(dep.as_str()) {
                return Err(format!("ORCH_M05B1_UNKNOWN_DEP: {} -> {}", t.id, dep));
            }
            adj.entry(t.id.as_str()).or_default().push(dep.as_str());
        }
    }

    // Detección de ciclos con DFS de tres colores (0=no visitado, 1=en pila, 2=cerrado).
    let mut color: HashMap<&str, u8> = HashMap::new();
    fn visitar<'a>(
        u: &'a str,
        adj: &HashMap<&'a str, Vec<&'a str>>,
        color: &mut HashMap<&'a str, u8>,
    ) -> Result<(), String> {
        color.insert(u, 1);
        if let Some(vecinos) = adj.get(u) {
            for &v in vecinos {
                match color.get(v).copied().unwrap_or(0) {
                    1 => return Err(format!("ORCH_M05B1_CYCLE: {u} -> {v}")),
                    0 => visitar(v, adj, color)?,
                    _ => {}
                }
            }
        }
        color.insert(u, 2);
        Ok(())
    }

    for t in &plan.tasks {
        if color.get(t.id.as_str()).copied().unwrap_or(0) == 0 {
            visitar(t.id.as_str(), &adj, &mut color)?;
        }
    }

    Ok(())
}

/// Devuelve los ids de las tareas pendientes cuyas dependencias están todas completadas.
pub fn next_ready(plan: &PlanV2, estados: &HashMap<String, EstadoTareaDag>) -> Vec<String> {
    plan.tasks
        .iter()
        .filter(|t| {
            let est = estados
                .get(&t.id)
                .copied()
                .unwrap_or(EstadoTareaDag::Pendiente);
            est == EstadoTareaDag::Pendiente
                && t.depends_on.iter().all(|dep| {
                    estados.get(dep).copied() == Some(EstadoTareaDag::Completada)
                })
        })
        .map(|t| t.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{Budget, PlanTask, ProviderSpec, PLAN_SCHEMA};

    fn tarea(id: &str, deps: &[&str]) -> PlanTask {
        PlanTask {
            id: id.into(),
            owner: "codex".into(),
            write_scope: vec![format!("src/{id}.js")],
            depends_on: deps.iter().map(|s| (*s).into()).collect(),
            acceptance_criteria: vec!["ok".into()],
            provider: ProviderSpec {
                name: "codex".into(),
                model: "default".into(),
                budget: Budget {
                    timeout_ms: 1000,
                    context_bytes: 1024,
                    output_bytes: 1024,
                },
            },
            verification_commands: vec![vec!["true".into()]],
        }
    }

    #[test]
    fn rechaza_ciclos_y_dependencias_desconocidas() {
        let plan_ciclo = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Probar ciclo".into(),
            disposable_only: true,
            tasks: vec![tarea("a", &["b"]), tarea("b", &["a"])],
        };
        assert!(validate_dag(&plan_ciclo).unwrap_err().contains("CYCLE"));

        let plan_dep = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Probar dep".into(),
            disposable_only: true,
            tasks: vec![tarea("a", &["inexistente"])],
        };
        assert!(validate_dag(&plan_dep).unwrap_err().contains("UNKNOWN_DEP"));
    }

    #[test]
    fn calcula_tareas_listas_segun_dependencias() {
        let plan = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Flujo lineal".into(),
            disposable_only: true,
            tasks: vec![tarea("a", &[]), tarea("b", &["a"]), tarea("c", &[])],
        };
        assert!(validate_dag(&plan).is_ok());

        let mut estados = HashMap::new();
        assert_eq!(next_ready(&plan, &estados), vec!["a", "c"]);

        estados.insert("a".into(), EstadoTareaDag::Completada);
        assert_eq!(next_ready(&plan, &estados), vec!["b", "c"]);
    }

    #[test]
    fn rechaza_ids_duplicados() {
        let plan = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Duplicado".into(),
            disposable_only: true,
            tasks: vec![tarea("a", &[]), tarea("a", &[])],
        };
        assert!(validate_dag(&plan).unwrap_err().contains("DUPLICATE_TASK"));
    }
}
