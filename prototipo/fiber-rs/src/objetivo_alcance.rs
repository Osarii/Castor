//! Cambio explícito de permisos guardados sin iniciar ni aprobar un intento.
use crate::{mission::{validar_manifiesto, ManifiestoMision}, objetivos::{EstadoTarea, Objetivo}};

pub fn ampliar(o: &mut Objetivo, tarea: &str, confirmado: bool) -> Result<(), String> {
    if o.politica.permisos.is_some() { return Err("Usa el selector de permisos del resumen para cambiar el alcance de esta tarea".into()); }
    if !confirmado { return Err("Ampliar el alcance requiere confirmación explícita".into()); }
    if !o.pausado || o.cancelado || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
        return Err("Pausa el objetivo y espera que terminen sus agentes antes de cambiar el alcance".into());
    }
    let t = o.tareas.iter_mut().find(|t| t.entrada.id == tarea).ok_or("Tarea desconocida")?;
    if t.estado == EstadoTarea::Verificada || t.commit_fase.is_some() || t.checkpoint.is_some() {
        return Err("Esta fase ya tiene una entrega; conserva su alcance para no invalidar la evidencia".into());
    }
    if !t.entrada.archivos_aceptacion.is_empty() {
        return Err("Esta tarea tiene pruebas de aceptación protegidas: conserva su alcance restringido".into());
    }
    let mut variantes = t.entrada.variantes.clone();
    for v in &mut variantes {
        let mut m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone()).map_err(|e| e.to_string())?;
        if m.assignments.len() != 1 { return Err("Todo el proyecto requiere un único implementador por variante".into()); }
        m.authorized_files = vec!["**".into()];
        m.assignments[0].write_scope = m.authorized_files.clone();
        validar_manifiesto(&m)?;
        v.manifiesto = serde_json::to_value(m).map_err(|e| e.to_string())?;
    }
    t.entrada.variantes = variantes;
    t.entrada.revision_manual = true;
    t.intento_aprobado = false;
    t.estado = EstadoTarea::Pendiente;
    t.motivo = "Alcance ampliado a todo el proyecto. Requiere aprobación antes de ejecutar.".into();
    o.revision_plan += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objetivos::{NuevoObjetivo, Politica, TareaInput, Variante};
    use serde_json::json;

    fn guardado() -> Objetivo {
        let entrada = NuevoObjetivo {
            solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "Crear web".into(),
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None, politica: Politica::default(),
            tareas: vec![TareaInput {
                id: "web".into(), criterio: "Crear web".into(), depende_de: vec![], revision_manual: true,
                archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
                variantes: vec![Variante { agente: "codex".into(), manifiesto: json!({
                    "schema":"orchestor.mission/v1", "project":{"id":"p","repo":"/tmp/p","base_commit":"a".repeat(40)},
                    "objective":"Crear web", "authorized_files":["src/**","tests/**","docs/**"],
                    "assignments":[{"id":"a","agent":"codex","write_scope":["src/**","tests/**","docs/**"]}]
                }) }],
            }],
        };
        entrada.validar().unwrap();
        serde_json::from_value(serde_json::to_value(entrada.construir()).unwrap()).unwrap()
    }

    #[test]
    fn amplia_objetivo_guardado_en_pausa_e_invalida_aprobacion_previa() {
        let mut o = guardado();
        o.tareas[0].intento_aprobado = true;
        o.tareas[0].estado = EstadoTarea::Bloqueada;
        let revision = o.revision_plan;
        ampliar(&mut o, "web", true).unwrap();
        assert!(o.pausado);
        assert_eq!(o.revision_plan, revision + 1);
        assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente);
        assert!(!o.tareas[0].intento_aprobado);
        assert!(o.tareas[0].entrada.revision_manual);
        let m: ManifiestoMision = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
        assert_eq!(m.authorized_files, vec!["**"]);
        assert_eq!(m.assignments[0].write_scope, m.authorized_files);
        assert!(crate::scope_audit::ruta_autorizada("index.html", &m.authorized_files));
    }

    #[test]
    fn exige_confirmacion_y_pausa_y_conserva_entregas_y_aceptacion() {
        let mut o = guardado();
        let antes = o.clone();
        assert!(ampliar(&mut o, "web", false).is_err());
        assert_eq!(antes, o);
        o.pausado = false;
        assert!(ampliar(&mut o, "web", true).is_err());
        o.pausado = true;
        o.tareas[0].estado = EstadoTarea::EnCurso;
        assert!(ampliar(&mut o, "web", true).is_err());
        o.tareas[0].estado = EstadoTarea::Verificada;
        assert!(ampliar(&mut o, "web", true).is_err());
        o.tareas[0].estado = EstadoTarea::Pendiente;
        o.tareas[0].entrada.archivos_aceptacion = vec!["aceptacion.rs".into()];
        assert!(ampliar(&mut o, "web", true).is_err());
    }
}
