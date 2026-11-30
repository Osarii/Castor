//! Política humana de permisos; los objetivos guardados sin modo siguen siendo heredados.
use serde::{Deserialize, Serialize};
use serde_json::json;
use crate::objetivos::{EstadoTarea, Modo, NuevoObjetivo, Objetivo};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ModoPermisos {
    Completo,
    Estricto,
    #[default]
    #[serde(other)]
    Medio,
}

impl ModoPermisos {
    pub fn limites(self) -> (u32, u32) {
        match self { Self::Completo => (10, 96), Self::Medio => (3, 32), Self::Estricto => (0, 3) }
    }
}

pub const LIMITACION_MOTOR: &str = "El motor actual no garantiza impedir lecturas de secretos ni publicaciones desde todos los proveedores. Internet, instalación de dependencias y comandos generales requieren un canal controlado que aún no existe. La ejecución con los modos nuevos está bloqueada; las tareas heredadas conservan su política.";

/// Solo se llama al crear o al cambiar explícitamente; nunca al leer un objetivo guardado.
pub fn aplicar(entrada: &mut NuevoObjetivo, confirmado: bool) -> Result<(), String> {
    let modo = entrada.politica.permisos.unwrap_or_default();
    if modo == ModoPermisos::Completo && !confirmado {
        return Err("Completo requiere confirmar que la IA podrá trabajar en todo el proyecto sin pedir aprobación por fase".into());
    }
    let (reparaciones, llamadas) = modo.limites();
    if entrada.politica.max_invocaciones == Some(0) { return Err("El tope de uso debe ser mayor que cero".into()); }
    let mut tareas = entrada.tareas.clone();
    for t in &mut tareas {
        t.revision_manual = modo == ModoPermisos::Estricto;
        for v in &mut t.variantes {
            let mut m: crate::mission::ManifiestoMision = serde_json::from_value(v.manifiesto.clone()).map_err(|e| e.to_string())?;
            if modo == ModoPermisos::Estricto {
                if m.authorized_files.iter().any(|p| p.contains('*')) {
                    return Err("Estricto requiere archivos exactos autorizados, sin comodines".into());
                }
            } else {
                if !t.archivos_aceptacion.is_empty() {
                    return Err("Las pruebas de aceptación protegidas requieren Estricto con archivos exactos".into());
                }
                if m.assignments.len() != 1 { return Err("Todo el proyecto requiere un implementador por fase".into()); }
                m.authorized_files = vec!["**".into()];
                m.assignments[0].write_scope = m.authorized_files.clone();
            }
            let timeout = m.budget.as_ref().and_then(|b| b.timeout_per_invocation_ms);
            m.budget = Some(crate::mission::PresupuestoManifiesto {
                max_repairs: Some(reparaciones), max_provider_invocations: llamadas,
                timeout_per_invocation_ms: timeout,
            });
            crate::mission::validar_manifiesto(&m)?;
            v.manifiesto = serde_json::to_value(m).map_err(|e| e.to_string())?;
        }
    }
    entrada.tareas = tareas;
    entrada.politica.permisos = Some(modo);
    entrada.politica.modo = if modo == ModoPermisos::Estricto { Modo::Supervisado } else { Modo::AutonomoControlado };
    entrada.politica.max_invocaciones = Some(entrada.politica.max_invocaciones.unwrap_or(600));
    if modo == ModoPermisos::Estricto { entrada.politica.max_fases_por_corrida = Some(1); }
    Ok(())
}

pub fn cambiar_datos(o: &mut Objetivo, datos: &serde_json::Value) -> Result<(), String> {
    let modo = serde_json::from_value(datos.get("modo").cloned().unwrap_or(json!("medio")))
        .map_err(|e| format!("Modo inválido: {e}"))?;
    let archivos: Vec<String> = serde_json::from_value(datos.get("archivos").cloned().unwrap_or(json!([])))
        .map_err(|e| format!("Archivos inválidos: {e}"))?;
    cambiar(o, modo, datos.get("confirmado") == Some(&json!(true)), &archivos)
}

pub fn cambiar(o: &mut Objetivo, modo: ModoPermisos, confirmado: bool, archivos: &[String]) -> Result<(), String> {
    if !confirmado { return Err("Cambiar permisos requiere confirmación explícita".into()); }
    if !o.pausado || o.cancelado || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
        return Err("Pausa la tarea y espera que terminen sus agentes antes de cambiar permisos".into());
    }
    if o.tareas.iter().any(|t| t.commit_fase.is_some() || t.checkpoint.is_some() || t.estado == EstadoTarea::Verificada) {
        return Err("Esta tarea tiene entregas o checkpoints; conserva su política para proteger la evidencia".into());
    }
    let mut entrada = NuevoObjetivo {
        solicitud_id: o.id.clone(), titulo: o.titulo.clone(), politica: o.politica.clone(),
        cuenta_codex: o.cuenta_codex.clone(), cuenta_claude: o.cuenta_claude.clone(), cuenta_agy: o.cuenta_agy.clone(),
        tareas: o.tareas.iter().map(|t| t.entrada.clone()).collect(),
    };
    entrada.politica.permisos = Some(modo);
    if modo == ModoPermisos::Estricto && !archivos.is_empty() {
        for t in &mut entrada.tareas { for v in &mut t.variantes {
            v.manifiesto["authorized_files"] = json!(archivos);
            let asignaciones = v.manifiesto["assignments"].as_array_mut().ok_or("Faltan asignaciones")?;
            if asignaciones.len() != 1 { return Err("Indica el alcance por implementador en el plan avanzado".into()); }
            asignaciones[0]["write_scope"] = json!(archivos);
        }}
    }
    aplicar(&mut entrada, confirmado)?;
    entrada.validar()?;
    o.politica = entrada.politica;
    for (t, nueva) in o.tareas.iter_mut().zip(entrada.tareas) {
        t.entrada = nueva;
        t.intento_aprobado = false;
    }
    o.revision_plan += 1;
    Ok(())
}

/// Falla antes de reservar cuota o lanzar un proceso: no promete un aislamiento inexistente.
pub fn comprobar_ejecucion(o: &Objetivo) -> Result<(), String> {
    if o.politica.permisos.is_some() { return Err(format!("PERMISOS_NO_SOPORTADOS: {LIMITACION_MOTOR}")); }
    Ok(())
}

#[cfg(test)]
mod tests;
