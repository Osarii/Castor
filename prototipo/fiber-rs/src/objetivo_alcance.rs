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

/// Instrucción del operador pendiente de despachar, guardada en el objetivo.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct AjusteIntento {
    pub texto: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alcance: Option<Vec<String>>,
}

impl AjusteIntento {
    pub(crate) fn leer(datos: &serde_json::Value) -> Result<Option<Self>, String> {
        let Some(valor) = datos.get("ajuste_proximo_intento") else { return Ok(None) };
        if datos["confirmado"] != true || datos["empezar_de_cero"] == true {
            return Err("Confirma que quieres guardar el ajuste y continuar desde el trabajo guardado".into());
        }
        let mut ajuste: Self = serde_json::from_value(valor.clone())
            .map_err(|e| format!("Ajuste inválido: {e}"))?;
        ajuste.texto = ajuste.texto.trim().to_owned();
        if ajuste.texto.is_empty() {
            return Err("Escribe el ajuste para el próximo intento".into());
        }
        if let Some(rutas) = &ajuste.alcance {
            if rutas.is_empty() { return Err("Indica al menos una ruta para reemplazar el alcance".into()); }
            for ruta in rutas {
                if !crate::scope_audit::patron_valido(ruta) {
                    return Err(format!("Ruta de alcance inválida o reservada: {ruta}"));
                }
            }
        }
        Ok(Some(ajuste))
    }

    pub(crate) fn detalle(&self, fase: &str) -> serde_json::Value {
        serde_json::json!({ "fase": fase, "texto": self.texto, "alcance": self.alcance })
    }

    pub(crate) fn validar(&self, tarea: &crate::objetivos::Tarea) -> Result<(), String> {
        let Some(rutas) = &self.alcance else { return Ok(()) };
        use crate::scope_audit::{ruta_autorizada, ruta_sin_enlaces};
        if tarea.entrada.archivos_aceptacion.iter().any(|p| ruta_autorizada(p, rutas)) {
            return Err("El alcance nuevo incluye archivos de aceptación protegidos".into());
        }
        let anterior = tarea.entrada.variantes.get(tarea.variante)
            .and_then(|v| serde_json::from_value::<ManifiestoMision>(v.manifiesto.clone()).ok())
            .map(|m| m.authorized_files).unwrap_or_else(|| vec!["**".into()]);
        if tarea.checkpoint.as_ref().is_some_and(|c| {
            let archivos: Vec<_> = c.archivos_tocados.iter()
                .filter(|r| !crate::generados::sin_autorizar(r, &anterior)).cloned().collect();
            !crate::scope_audit::auditar_alcance(&archivos, rutas).ok
        }) {
            return Err("El alcance nuevo debe incluir los archivos del trabajo guardado".into());
        }
        for variante in &tarea.entrada.variantes {
            let mut m: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                .map_err(|e| e.to_string())?;
            self.aplicar(&mut m)?;
            for ruta in rutas.iter().filter(|p| p.as_str() != "**") {
                let prefijo = ruta.strip_suffix("/**").or_else(|| ruta.strip_suffix("/*"))
                    .or_else(|| ruta.strip_suffix('/')).unwrap_or(ruta);
                ruta_sin_enlaces(std::path::Path::new(&m.project.repo), prefijo)?;
            }
        }
        Ok(())
    }

    pub(crate) fn preparar(&self, m: &mut ManifiestoMision) -> Result<(), String> {
        self.aplicar(m)?;
        m.turno.ajuste_proximo_intento = Some(self.texto.clone());
        Ok(())
    }

    pub(crate) fn aplicar(&self, m: &mut ManifiestoMision) -> Result<(), String> {
        let Some(rutas) = &self.alcance else { return Ok(()) };
        let [asignacion] = m.assignments.as_mut_slice() else {
            return Err("Cambiar el alcance requiere un único implementador por variante".into());
        };
        asignacion.write_scope.clone_from(rutas);
        m.authorized_files.clone_from(rutas);
        validar_manifiesto(m)
    }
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

    #[test]
    fn los_esquemas_de_un_checkpoint_viejo_no_impiden_ajustar_el_alcance() {
        let mut o = guardado();
        let ajuste = AjusteIntento { texto: "sigue".into(), alcance: Some(vec!["src/**".into()]) };
        for (extra, admite) in [("src-tauri/gen/schemas/x.json", true), ("nuevo.txt", false)] {
            o.tareas[0].checkpoint = Some(crate::objetivos::CheckpointTarea { run_id: uuid::Uuid::new_v4().to_string(),
                base_commit: "a".repeat(40), base_rama: None, archivos_tocados: vec!["src/a.rs".into(), extra.into()] });
            assert_eq!(ajuste.validar(&o.tareas[0]).is_ok(), admite, "{extra}");
        }
    }
}
