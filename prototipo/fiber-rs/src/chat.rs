//! Planificador determinista del chat.
use crate::{
    objetivo_fases::crear_por_fases,
    objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante},
    planificacion_fases::FasePrevista,
};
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
    if texto.trim() == "?" {
        return Intencion::Ayuda;
    }
    let normalizado: String = texto
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            _ => c,
        })
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let s = normalizado.split_whitespace().collect::<Vec<_>>().join(" ");
    match s.as_str() {
        "estado" | "estado actual" | "estado del objetivo" => Intencion::Estado,
        "informe" | "informe del objetivo" | "reporte" => Intencion::Informe,
        "pausa" | "pausar" => Intencion::Pausar,
        "sigue" | "continuar" | "continua" | "reanudar" => Intencion::Continuar,
        "cancela" | "cancelar" => Intencion::Cancelar,
        "ayuda" => Intencion::Ayuda,
        _ => Intencion::Construir,
    }
}

pub struct ContextoChat {
    pub proyecto_id: String,
    pub repo: String,
    pub base_commit: String,
    pub test_command: Option<String>,
    pub archivos_codigo: Vec<String>,
    pub archivos_pruebas: Vec<String>,
    pub carpeta_docs: Option<String>,
    pub agente_primario: String,
    pub agente_reemplazo: String,
}

pub fn plan_por_fases(mensaje: &str, contexto: &ContextoChat) -> Result<NuevoObjetivo, String> {
    let pedido = mensaje.trim();
    if pedido.is_empty() || pedido.chars().count() > 600 {
        return Err("El mensaje debe tener entre 1 y 600 caracteres".into());
    }
    if contexto.archivos_codigo.is_empty()
        || contexto.archivos_codigo.iter().any(|s| s.trim().is_empty())
    {
        return Err("Indica archivos_codigo con las rutas exactas de código del proyecto".into());
    }
    if contexto.archivos_pruebas.is_empty()
        || contexto
            .archivos_pruebas
            .iter()
            .any(|s| s.trim().is_empty())
    {
        return Err("Indica archivos_pruebas con las rutas exactas de pruebas del proyecto".into());
    }
    let docs = contexto
        .carpeta_docs
        .as_deref()
        .unwrap_or("docs/fases")
        .trim_end_matches('/');
    if !docs.starts_with("docs/")
        || docs
            .split('/')
            .any(|s| s.is_empty() || s == ".." || s == ".")
    {
        return Err("carpeta_docs debe ser una carpeta relativa dentro de docs/".into());
    }
    let documento = |nombre: &str| format!("{docs}/{nombre}.md");
    let fases = [
        ("analisis", "Requisitos, usuarios, límites y supuestos. No escribas código."),
        ("plan", "Diseño técnico, lista de archivos y criterios de aceptación medibles. No escribas código."),
        ("implementacion", "Implementa solo lo aprobado en el plan y solo en los archivos de código autorizados. No modifiques pruebas ni documentos."),
        ("pruebas", "Escribe pruebas de aceptación que verifiquen los criterios del plan. No modifiques código de producción ni documentos."),
        ("auditoria", "Revisa el código contra el plan; documenta hallazgos y riesgos. No cambies código ni pruebas."),
        ("entrega", "Redacta guía de uso, cómo ejecutar y verificar, y limitaciones conocidas. No cambies código ni pruebas."),
    ];
    let mut previstas = Vec::with_capacity(fases.len());
    let mut variantes_por_fase = Vec::with_capacity(fases.len());
    for (i, (id, instruccion)) in fases.iter().enumerate() {
        let archivos = match *id {
            "implementacion" => contexto.archivos_codigo.clone(),
            "pruebas" => contexto.archivos_pruebas.clone(),
            _ => vec![documento(id)],
        };
        let lectura = match *id {
            "analisis" => "Lee la petición original y el contexto del proyecto.".to_string(),
            "auditoria" => format!("Lee {} y el código autorizado.", documento("plan")),
            "entrega" => format!("Lee {}.", documento("auditoria")),
            "pruebas" => format!("Lee {} y el código autorizado.", documento("plan")),
            _ => format!("Lee {}.", documento(fases[i - 1].0)),
        };
        let prompt = format!("Petición original: {pedido}\nFase {id}. {lectura} {instruccion} Produce el resultado en: {}. Fiber ejecuta las pruebas y la auditoría; el agente no se autoaprueba.", archivos.join(", "));
        if prompt.chars().count() > 1200 {
            return Err(format!("El prompt de {id} excede 1200 caracteres"));
        }
        let variantes: Vec<Variante> = [&contexto.agente_primario, &contexto.agente_reemplazo].iter().map(|agente| Variante {
            agente: (*agente).clone(),
            manifiesto: json!({
                "schema": "orchestor.mission/v1", "name": format!("Fase {id}"),
                "project": {"id": contexto.proyecto_id, "repo": contexto.repo,
                    "base_commit": contexto.base_commit,
                    "test_command": contexto.test_command.as_deref().filter(|s| !s.trim().is_empty())},
                "objective": prompt,
                "assignments": [{"id": format!("{id}-agente"), "agent": agente, "write_scope": archivos}],
                "authorized_files": archivos,
                "budget": {"max_provider_invocations": 3, "max_repairs": 0, "timeout_per_invocation_ms": 60000}
            }),
        }).collect();
        previstas.push(FasePrevista {
            id: (*id).into(), titulo: format!("Fase {id}"), area: "otro".into(),
            detalle: format!("{} Produce el resultado en: {}. Fiber ejecuta las pruebas y la auditoría; el agente no se autoaprueba.", instruccion, archivos.join(", ")),
            archivos: archivos.clone(), depende_de: None, cuenta: None, ..FasePrevista::default()
        });
        variantes_por_fase.push((variantes, *id, archivos));
    }
    let plantilla = NuevoObjetivo {
        cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
        solicitud_id: Uuid::new_v4().to_string(),
        titulo: pedido.chars().take(200).collect(),
        politica: Politica {
            modo: Modo::AutonomoControlado,
            ..Politica::default()
        },
        tareas: vec![TareaInput {
            id: "plantilla".into(),
            criterio: "base".into(),
            depende_de: vec![],
            variantes: variantes_por_fase[0].0.clone(),
            revision_manual: false,
            archivos_aceptacion: vec![],
            prueba_aceptacion: None,
            cuenta: None,
        }],
    };
    let mut plan = crear_por_fases(plantilla, &previstas)?;
    for ((tarea, (mut variantes, id, _)), fase) in plan.tareas.iter_mut().zip(variantes_por_fase).zip(previstas) {
        let detalle = serde_json::to_value(fase).map_err(|e| e.to_string())?;
        for variante in &mut variantes {
            variante.manifiesto["datos_proyecto"]["plan_fase"] = detalle.clone();
        }
        tarea.id = id.into();
        tarea.variantes = variantes;
        tarea.criterio = format!(
            "Fase {id} entregada en {}; pruebas y auditoría de Fiber en PASS.",
            tarea.variantes[0].manifiesto["authorized_files"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect::<Vec<_>>()
                .join(", ")
        );
        tarea.archivos_aceptacion = if id == "implementacion" {
            contexto.archivos_pruebas.clone()
        } else {
            vec![]
    };
    }
    for (i, tarea) in plan.tareas.iter_mut().enumerate() {
        tarea.depende_de = if i == 0 {
            vec![]
        } else {
            vec![fases[i - 1].0.into()]
        };
    }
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
            archivos_codigo: vec!["src/main.rs".into(), "src/lib.rs".into()],
            archivos_pruebas: vec!["tests/aceptacion.rs".into(), "tests/flujo.rs".into()],
            carpeta_docs: None,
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
            ("¿ESTADO DEL OBJETIVO?", Intencion::Estado),
            ("reporte.", Intencion::Informe),
            ("pausar", Intencion::Pausar),
            ("reanudar", Intencion::Continuar),
            ("cancelar", Intencion::Cancelar),
            ("?", Intencion::Ayuda),
            ("estado de cuenta para clientes", Intencion::Construir),
            ("informe de ventas por mes", Intencion::Construir),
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
        let docs = |id: &str| json!([format!("docs/fases/{id}.md")]);
        let alcances = [
            docs("analisis"),
            docs("plan"),
            json!(["src/main.rs", "src/lib.rs"]),
            json!(["tests/aceptacion.rs", "tests/flujo.rs"]),
            docs("auditoria"),
            docs("entrega"),
        ];
        for (i, tarea) in plan.tareas.iter().enumerate() {
            if i > 0 {
                assert_eq!(tarea.depende_de, [plan.tareas[i - 1].id.clone()]);
            }
            for variante in &tarea.variantes {
                let m = &variante.manifiesto;
                let prompt = m["objective"].as_str().unwrap();
                assert!(prompt.chars().count() <= 1200 && prompt.contains(pedido));
                assert!(prompt.contains("el agente no se autoaprueba"));
                assert_eq!(m["assignments"][0]["write_scope"], m["authorized_files"]);
                assert_eq!(m["authorized_files"], alcances[i]);
                assert!(prompt.contains("Fiber ejecuta las pruebas y la auditoría"));
                assert!(prompt.contains(&format!(
                    "Produce el resultado en: {}",
                    m["authorized_files"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(", ")
                )));
                assert!(m["project"]["test_command"].as_str().is_none());
                assert_eq!(m["budget"]["max_repairs"], 0);
            }
        }
        assert!(plan.tareas.iter().all(|t| !t.revision_manual && t.es_fase_prevista()));
        assert_eq!(
            plan.tareas[2].archivos_aceptacion,
            contexto().archivos_pruebas
        );
        assert!(
            plan.tareas
                .iter()
                .map(|t| t.variantes[0].manifiesto["objective"].as_str().unwrap())
                .collect::<std::collections::HashSet<_>>()
                .len()
                == 6
        );
        let mut sin_codigo = contexto();
        sin_codigo.archivos_codigo.clear();
        assert!(plan_por_fases(pedido, &sin_codigo)
            .unwrap_err()
            .contains("archivos_codigo"));
        let mut sin_pruebas = contexto();
        sin_pruebas.archivos_pruebas.clear();
        assert!(plan_por_fases(pedido, &sin_pruebas)
            .unwrap_err()
            .contains("archivos_pruebas"));
        let mut docs_propios = contexto();
        docs_propios.carpeta_docs = Some("docs/proyecto/fases".into());
        assert_eq!(
            plan_por_fases(pedido, &docs_propios).unwrap().tareas[0].variantes[0].manifiesto
                ["authorized_files"],
            json!(["docs/proyecto/fases/analisis.md"])
        );
        assert!(plan_por_fases("", &contexto()).is_err());
        assert!(plan_por_fases(&"x".repeat(601), &contexto()).is_err());
    }
}
