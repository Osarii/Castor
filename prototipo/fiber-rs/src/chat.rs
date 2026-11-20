//! Planificador determinista del chat.
use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intencion {
    Construir,
    Estado,
    Informe,
    Pausar,
    Continuar,
    Cancelar,
    Ayuda,
}

pub fn clasificar(texto: &str) -> Intencion {
    let s = texto.trim().to_lowercase();
    let primera = s
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_end_matches(|c: char| !c.is_alphabetic());
    match primera {
        "estado" | "status" => Intencion::Estado,
        "informe" | "reporte" => Intencion::Informe,
        "pausa" | "pausar" | "detener" => Intencion::Pausar,
        "sigue" | "continuar" | "continúa" | "reanudar" => Intencion::Continuar,
        "cancela" | "cancelar" => Intencion::Cancelar,
        "ayuda" | "help" => Intencion::Ayuda,
        _ if s == "?" => Intencion::Ayuda,
        _ => Intencion::Construir,
    }
}

pub struct ContextoChat {
    pub proyecto_id: String,
    pub repo: String,
    pub base_commit: String,
    pub test_command: Option<String>,
    pub agente_primario: String,
    pub agente_reemplazo: String,
}

pub fn plan_por_fases(mensaje: &str, contexto: &ContextoChat) -> Result<NuevoObjetivo, String> {
    let pedido = mensaje.trim();
    if pedido.is_empty() || pedido.chars().count() > 600 {
        return Err("El mensaje debe tener entre 1 y 600 caracteres".into());
    }
    // shortcut: el alcance usa rutas convencionales fijas; ajustar el plan antes de crear si el proyecto usa otras rutas.
    let fases = [
        (
            "analisis",
            "docs/fases/analisis.md",
            "Requisitos y límites documentados.",
        ),
        (
            "plan",
            "docs/fases/plan.md",
            "Diseño técnico y criterios de aceptación documentados.",
        ),
        (
            "implementacion",
            "src/main.rs",
            "Código funcional para el alcance aprobado.",
        ),
        (
            "pruebas",
            "tests/aceptacion.rs",
            "Pruebas de aceptación del comportamiento implementado.",
        ),
        (
            "auditoria",
            "docs/fases/auditoria.md",
            "Hallazgos y riesgos técnicos documentados.",
        ),
        (
            "entrega",
            "docs/fases/entrega.md",
            "Guía de uso y resultados documentados.",
        ),
    ];
    let mut tareas = Vec::with_capacity(fases.len());
    for (i, (id, archivo, resultado)) in fases.iter().enumerate() {
        let anterior = if i == 0 {
            "No hay fase previa.".to_string()
        } else {
            format!(
                "Resultado esperado de la fase previa ({}): {}",
                fases[i - 1].0,
                fases[i - 1].2
            )
        };
        let prompt = format!("Petición original: {pedido}\nFase {id}. {anterior}\nResultado esperado: {resultado} Guarda el resultado en {archivo}. El motor Fiber ejecuta pruebas y auditoría; entrega cambios para verificación externa.");
        if prompt.chars().count() > 1200 {
            return Err(format!("El prompt de {id} excede 1200 caracteres"));
        }
        let variantes = [&contexto.agente_primario, &contexto.agente_reemplazo].iter().map(|agente| Variante {
            agente: (*agente).clone(),
            manifiesto: json!({
                "schema": "orchestor.mission/v1", "name": format!("Fase {id}"),
                "project": {"id": contexto.proyecto_id, "repo": contexto.repo,
                    "base_commit": contexto.base_commit,
                    "test_command": contexto.test_command.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or("cargo test")},
                "objective": prompt,
                "assignments": [{"id": format!("{id}-agente"), "agent": agente, "write_scope": [archivo]}],
                "authorized_files": [archivo],
                "budget": {"max_provider_invocations": 3, "max_repairs": 0, "timeout_per_invocation_ms": 60000}
            }),
        }).collect();
        tareas.push(TareaInput {
            id: (*id).into(),
            criterio: format!(
                "{resultado} Archivo {archivo} presente; pruebas y auditoría de Fiber en PASS."
            ),
            depende_de: if i == 0 {
                vec![]
            } else {
                vec![fases[i - 1].0.into()]
            },
            variantes,
            revision_manual: *id == "entrega",
            archivos_aceptacion: vec![],
        });
    }
    let plan = NuevoObjetivo {
        solicitud_id: Uuid::new_v4().to_string(),
        titulo: pedido.chars().take(200).collect(),
        politica: Politica {
            modo: Modo::AutonomoControlado,
            ..Politica::default()
        },
        tareas,
    };
    plan.validar()?;
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn contexto() -> ContextoChat {
        ContextoChat {
            proyecto_id: "proyecto".into(),
            repo: "/tmp/repo".into(),
            base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
            test_command: None,
            agente_primario: "codex".into(),
            agente_reemplazo: "antigravity".into(),
        }
    }
    #[test]
    fn clasifica_intenciones_basicas_sin_modelo() {
        for (s, esperado) in [
            ("estado actual", Intencion::Estado),
            ("informe del objetivo", Intencion::Informe),
            ("pausa", Intencion::Pausar),
            ("sigue", Intencion::Continuar),
            ("continúa", Intencion::Continuar),
            ("cancela", Intencion::Cancelar),
            ("ayuda", Intencion::Ayuda),
            ("Construir módulo de caja", Intencion::Construir),
        ] {
            assert_eq!(clasificar(s), esperado);
        }
    }
    #[test]
    fn plan_valido_con_compuertas_y_alcance() {
        let pedido = "crm para tienda de empanadas";
        let plan = plan_por_fases(pedido, &contexto()).unwrap();
        plan.validar().unwrap();
        assert_eq!(
            plan.tareas
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            [
                "analisis",
                "plan",
                "implementacion",
                "pruebas",
                "auditoria",
                "entrega"
            ]
        );
        assert!(plan.tareas[0].depende_de.is_empty());
        for (i, tarea) in plan.tareas.iter().enumerate() {
            if i > 0 {
                assert_eq!(tarea.depende_de, [plan.tareas[i - 1].id.clone()]);
            }
            for variante in &tarea.variantes {
                let m = &variante.manifiesto;
                let prompt = m["objective"].as_str().unwrap();
                assert!(prompt.chars().count() <= 1200 && prompt.contains(pedido));
                assert!(!prompt.contains("autoaprueb") && !prompt.contains("autoaprob"));
                assert_eq!(m["assignments"][0]["write_scope"], m["authorized_files"]);
                assert!(m["project"]["test_command"].as_str().is_some());
                assert_eq!(m["budget"]["max_repairs"], 0);
            }
        }
        assert!(plan.tareas[5].revision_manual);
        assert!(plan_por_fases("", &contexto()).is_err());
        assert!(plan_por_fases(&"x".repeat(601), &contexto()).is_err());
    }
}
