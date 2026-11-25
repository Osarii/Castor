//! Convierte un plan previsto en tareas ejecutables y ordenadas.

use crate::{mission::ManifiestoMision, objetivos::NuevoObjetivo, planificacion_fases::FasePrevista};

pub fn crear_por_fases(mut plantilla: NuevoObjetivo, fases: &[FasePrevista]) -> Result<NuevoObjetivo, String> {
    if plantilla.tareas.len() != 1 || fases.is_empty() || fases.len() > 50 {
        return Err("Se requiere una tarea plantilla y entre 1 y 50 fases".into());
    }
    let base = plantilla.tareas.remove(0);
    let mut tareas = Vec::with_capacity(fases.len());
    for (i, fase) in fases.iter().enumerate() {
        if fase.archivos.is_empty() { return Err(format!("La fase {} no tiene archivos de escritura", i + 1)); }
        let mut tarea = base.clone();
        tarea.id = format!("fase-{}", i + 1);
        tarea.criterio = format!("{}: {}", fase.titulo, fase.detalle);
        tarea.depende_de = if i == 0 { vec![] } else { vec![format!("fase-{i}")] };
        tarea.revision_manual = true;
        tarea.archivos_aceptacion.clear();
        tarea.prueba_aceptacion = None;
        for variante in &mut tarea.variantes {
            let mut manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone()).map_err(|e| e.to_string())?;
            manifiesto.objective = tarea.criterio.clone();
            manifiesto.authorized_files = fase.archivos.clone();
            if manifiesto.assignments.len() != 1 { return Err("Las fases requieren una sola asignación por variante".into()); }
            manifiesto.assignments[0].write_scope = fase.archivos.clone();
            variante.manifiesto = serde_json::to_value(manifiesto).map_err(|e| e.to_string())?;
        }
        tareas.push(tarea);
    }
    plantilla.tareas = tareas;
    plantilla.validar()?;
    Ok(plantilla)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mission::{AsignacionMision, PresupuestoManifiesto, ProyectoManifiesto}, objetivos::{Modo, Politica, TareaInput, Variante}};
    use serde_json::json;

    fn plantilla() -> NuevoObjetivo {
        let manifiesto = ManifiestoMision {
            schema: "orchestor.mission/v1".into(), name: None,
            project: ProyectoManifiesto { id: "p".into(), repo: "/tmp/repo".into(), base_commit: "0123456789abcdef0123456789abcdef01234567".into(), test_command: Some("cargo test".into()) },
            objective: "base".into(), plantilla: None, datos_proyecto: None, supervisor: None, auditor: None,
            supervisor_config: None, auditor_config: None,
            assignments: vec![AsignacionMision { id: "a".into(), agent: "codex".into(), write_scope: vec!["src/lib.rs".into()], config: None }],
            authorized_files: vec!["src/lib.rs".into()],
            budget: Some(PresupuestoManifiesto { max_provider_invocations: 3, max_repairs: Some(0), timeout_per_invocation_ms: Some(1000) }),
        };
        NuevoObjetivo { cuenta_codex: None, solicitud_id: "123e4567-e89b-42d3-a456-426614174000".into(), titulo: "Plan".into(), politica: Politica { modo: Modo::Supervisado, intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1, ventanas_utc: vec![], vence_en: None, max_invocaciones: Some(3) }, tareas: vec![TareaInput { id: "plantilla".into(), criterio: "base".into(), depende_de: vec![], variantes: vec![Variante { agente: "codex".into(), manifiesto: serde_json::to_value(manifiesto).unwrap() }], revision_manual: false, archivos_aceptacion: vec![], prueba_aceptacion: None }] }
    }

    #[test]
    fn tareas_en_cadena_reemplazan_criterio_y_alcance() {
        let fases = ["backend", "frontend", "pruebas"].iter().enumerate().map(|(i, area)| FasePrevista { id: (i + 1).to_string(), titulo: (*area).into(), area: (*area).into(), detalle: "verificar".into(), archivos: vec![format!("src/{area}.rs")] }).collect::<Vec<_>>();
        let objetivo = crear_por_fases(plantilla(), &fases).unwrap();
        assert_eq!(objetivo.tareas.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["fase-1", "fase-2", "fase-3"]);
        assert_eq!(objetivo.tareas[2].depende_de, ["fase-2"]);
        for (tarea, fase) in objetivo.tareas.iter().zip(fases) {
            assert!(tarea.revision_manual);
            assert_eq!(tarea.variantes[0].manifiesto["objective"], tarea.criterio);
            assert_eq!(tarea.variantes[0].manifiesto["authorized_files"], json!(fase.archivos));
            assert_eq!(tarea.variantes[0].manifiesto["assignments"][0]["write_scope"], json!(fase.archivos));
        }
    }

    #[test]
    fn rechaza_fases_sin_alcance_y_mas_de_cincuenta() {
        let vacia = FasePrevista { id: "1".into(), titulo: "A".into(), area: "backend".into(), detalle: "x".into(), archivos: vec![] };
        assert!(crear_por_fases(plantilla(), &[vacia]).is_err());
        let muchas = (0..51).map(|i| FasePrevista { id: i.to_string(), titulo: "A".into(), area: "backend".into(), detalle: "x".into(), archivos: vec!["src/a.rs".into()] }).collect::<Vec<_>>();
        assert!(crear_por_fases(plantilla(), &muchas).is_err());
    }
}
