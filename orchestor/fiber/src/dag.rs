use crate::contracts::{validate_plan, validate_plan_struct, ContractError, Plan, PlanTask};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub fn validate_dag(plan: &Plan) -> Result<Vec<Vec<String>>, ContractError> {
    let checked = validate_plan_struct(plan)?;
    let mut remaining: Vec<PlanTask> = checked.tasks;
    let mut complete: HashSet<String> = HashSet::new();
    let mut waves: Vec<Vec<String>> = Vec::new();

    while !remaining.is_empty() {
        let wave: Vec<String> = remaining
            .iter()
            .filter(|task| task.depends_on.iter().all(|id| complete.contains(id)))
            .map(|task| task.id.clone())
            .collect();

        if wave.is_empty() {
            return Err(ContractError::plan("DEPENDENCY_CYCLE"));
        }

        let wave_set: HashSet<&String> = wave.iter().collect();
        remaining.retain(|task| !wave_set.contains(&task.id));
        for id in &wave {
            complete.insert(id.clone());
        }
        waves.push(wave);
    }

    Ok(waves)
}

pub fn validate_dag_value(plan: &Value) -> Result<Vec<Vec<String>>, ContractError> {
    let checked = validate_plan(plan)?;
    validate_dag(&checked)
}

pub fn next_ready(
    plan: &Plan,
    task_states: &HashMap<String, String>,
) -> Result<Option<PlanTask>, ContractError> {
    let checked = validate_plan_struct(plan)?;
    validate_dag(&checked)?;
    let ready = checked.tasks.into_iter().find(|task| {
        task_states.get(&task.id).map(String::as_str) == Some("PENDING")
            && task
                .depends_on
                .iter()
                .all(|id| task_states.get(id).map(String::as_str) == Some("APPLIED"))
    });
    Ok(ready)
}

pub fn next_ready_value(
    plan: &Value,
    task_states: &HashMap<String, String>,
) -> Result<Option<PlanTask>, ContractError> {
    let checked = validate_plan(plan)?;
    next_ready(&checked, task_states)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_plan() -> Value {
        json!({
            "schema": "orchestor.plan/v2",
            "objective": "Build a generic approved disposable demonstration.",
            "disposable_only": true,
            "tasks": [
                {
                    "id": "first-task",
                    "owner": "worker-a",
                    "write_scope": ["src/first/**"],
                    "depends_on": [],
                    "acceptance_criteria": ["The bounded task has a declared acceptance condition."],
                    "provider": {
                        "name": "codex",
                        "model": "offline-test-model",
                        "budget": { "timeout_ms": 1000, "context_bytes": 4096, "output_bytes": 16384 }
                    },
                    "verification_commands": [["node", "--version"]]
                },
                {
                    "id": "second-task",
                    "owner": "worker-b",
                    "write_scope": ["src/second/**"],
                    "depends_on": ["first-task"],
                    "acceptance_criteria": ["The bounded task has a declared acceptance condition."],
                    "provider": {
                        "name": "claude",
                        "model": "offline-test-model",
                        "budget": { "timeout_ms": 1000, "context_bytes": 4096, "output_bytes": 16384 }
                    },
                    "verification_commands": [["node", "--version"]]
                }
            ]
        })
    }

    #[test]
    fn rejects_dependency_cycles_and_missing_references() {
        let mut plan = sample_plan();
        plan["tasks"][0]["depends_on"] = json!(["second-task"]);
        let err = validate_dag_value(&plan).expect_err("cycle should fail");
        assert_eq!(err.code, "ORCH_M05B1_DEPENDENCY_CYCLE");

        plan["tasks"][0]["depends_on"] = json!(["gone"]);
        let err = validate_plan(&plan).expect_err("missing reference should fail");
        assert_eq!(err.code, "ORCH_M05B1_MISSING_DEPENDENCY");
    }

    #[test]
    fn dependent_readiness_requires_applied_while_independent_tasks_continue() {
        let mut plan = sample_plan();
        plan["tasks"].as_array_mut().unwrap().push(json!({
            "id": "third-task",
            "owner": "worker-c",
            "write_scope": ["src/third/**"],
            "depends_on": [],
            "acceptance_criteria": ["The independent task continues when another path is blocked."],
            "provider": {
                "name": "codex",
                "model": "offline-test-model",
                "budget": { "timeout_ms": 1000, "context_bytes": 4096, "output_bytes": 16384 }
            },
            "verification_commands": [["node", "--version"]]
        }));

        let states1 = HashMap::from([
            ("first-task".to_string(), "APPROVED".to_string()),
            ("second-task".to_string(), "PENDING".to_string()),
            ("third-task".to_string(), "PENDING".to_string()),
        ]);
        assert_eq!(
            next_ready_value(&plan, &states1).unwrap().unwrap().id,
            "third-task"
        );

        let states2 = HashMap::from([
            ("first-task".to_string(), "APPROVED".to_string()),
            ("second-task".to_string(), "PENDING".to_string()),
            ("third-task".to_string(), "BLOCKED_RECOVERY".to_string()),
        ]);
        assert!(next_ready_value(&plan, &states2).unwrap().is_none());

        let states3 = HashMap::from([
            ("first-task".to_string(), "APPLIED".to_string()),
            ("second-task".to_string(), "PENDING".to_string()),
            ("third-task".to_string(), "BLOCKED_RECOVERY".to_string()),
        ]);
        assert_eq!(
            next_ready_value(&plan, &states3).unwrap().unwrap().id,
            "second-task"
        );
    }
}
