use super::*;
use crate::{objetivos::{EstadoTarea, Objetivo, Tarea}, mission::{ManifiestoMision, AsignacionMision}};

fn crear(t: &Tarea, m: Option<&ManifiestoMision>, evento: Evento, motivo: &str, repeticiones: u32) -> Incidente {
    let criterio = &t.entrada.criterio;
    let exigencia = if evento == Evento::Reparacion || motivo.contains("Hallazgo fuera de alcance") || motivo.contains("FINDING_OUT_OF_SCOPE") { format!("{criterio} {motivo}") } else { criterio.clone() };
    let archivos = clasificacion::archivos_exigidos(&exigencia);
    // Debe permitirlo tanto la misión como alguna asignación. Nunca inferir permiso si falta el manifiesto.
    let bloqueados = m.map(|m| archivos.iter().filter(|f|
        !(crate::scope_audit::ruta_autorizada(f, &m.authorized_files)
        && m.assignments.iter().any(|a| crate::scope_audit::ruta_autorizada(f, &a.write_scope))
        && !t.entrada.archivos_aceptacion.contains(f))).cloned().collect::<Vec<_>>()).unwrap_or_default();
    let decision = clasificar(&Entrada {
        motivo, archivos_exigidos_bloqueados: &bloqueados,
        criterio_cumplible: m.is_some() && !archivos.is_empty() && bloqueados.is_empty(),
        manual: evento == Evento::Descarte, repeticiones_sin_cambios: repeticiones,
    });
    let datos = m.and_then(|m| m.datos_proyecto.as_ref());
    let nombre = datos.and_then(|d| d.get("nombre").or_else(|| d.get("titulo"))).and_then(serde_json::Value::as_str);
    let asig = m.and_then(|m| m.assignments.first());
    Incidente {
        ts: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
        version: 1, quimera_version: env!("CARGO_PKG_VERSION").into(), quimera_commit: None,
        proyecto: Identidad { id: m.map(|m| m.project.id.clone()).unwrap_or_default(), nombre: nombre.unwrap_or("").into() },
        mision: t.mision.clone(), fase: Fase { id: t.entrada.id.clone(), titulo: datos.and_then(|d| d.pointer("/plan_fase/titulo")).and_then(serde_json::Value::as_str).unwrap_or(criterio).into() },
        intento: t.intentos, ronda: None, agente: Agente { proveedor: asig.map(|a| a.agent.clone()), modelo: asig.and_then(|a| a.config.as_ref()).and_then(|c| c.modelo.clone()) },
        rol: if evento == Evento::Reparacion { "reparador" } else if matches!(t.estado, EstadoTarea::FallidaAuditoria | EstadoTarea::AuditoriaIncompleta) { "auditor" } else { "implementador" }.into(),
        evento, motivo_crudo: motivo.into(), clasificacion: decision.0, subcausa: decision.1, regla: decision.2.into(),
        evidencia: Evidencia { criterio: Some(criterio.clone()), archivo: archivos.first().cloned(), comando: m.and_then(|m| m.project.test_command.clone()), ..Default::default() },
    }
}

fn evento(antes: &Tarea, t: &Tarea) -> Option<Evento> {
    use EstadoTarea::*;
    if antes.estado == t.estado && antes.motivo == t.motivo && antes.intentos == t.intentos { return None; }
    match t.estado {
        Descartada => Some(Evento::Descarte),
        Bloqueada => Some(Evento::Bloqueo),
        Fallida | FallidaAuditoria | AuditoriaIncompleta => Some(Evento::Fallo),
        Parcial => Some(Evento::Detenida),
        _ if t.espera_cuota.is_some() => Some(Evento::Bloqueo),
        EsperandoAprobacion if antes.estado == EnCurso || ["SILENCIO:", "Corrida interrumpida", "Misión cancelada", "El criterio no se puede cumplir"].iter().any(|p| t.motivo.starts_with(p)) => Some(Evento::Detenida),
        _ if ["BLOQUEO:", "CONFLICTO_INTEGRACION"].iter().any(|p| t.motivo.starts_with(p)) => Some(Evento::Bloqueo),
        Pendiente | EsperandoAprobacion if t.firma_error != antes.firma_error || t.repetidos > antes.repetidos || t.motivo.starts_with("FAILED:") => Some(Evento::Fallo),
        _ => None,
    }
}

pub(crate) fn registrar_cambios(data: &Path, antes: &Objetivo, despues: &Objetivo) {
    for t in &despues.tareas {
        let Some(previa) = antes.tareas.iter().find(|p| p.entrada.id == t.entrada.id) else { continue };
        let Some(evento) = evento(previa, t) else { continue };
        // La variante previa es la que falló, aunque la política ya haya sustituido al agente.
        let manifiesto = previa.entrada.variantes.get(previa.variante)
            .and_then(|v| serde_json::from_value::<ManifiestoMision>(v.manifiesto.clone()).ok());
        let ev = t.mision.as_ref().filter(|run| crate::actividad_corrida::nombre_seguro(run).is_ok())
            .and_then(|run| crate::evidence::leer_evidencia(data, run).ok().or_else(|| crate::objetivo_resultado::leer_evidencia(data, run).ok().flatten()));
        let diagnostico = ev.as_ref().map(|ev| format!("{}: {}: {}", ev.reason.as_deref().unwrap_or_default(), ev.error.as_deref().unwrap_or_default(), t.motivo));
        let mut incidente = crear(t, manifiesto.as_ref(), evento, diagnostico.as_deref().unwrap_or(&t.motivo), 0);
        incidente.motivo_crudo = t.motivo.clone();
        if incidente.proyecto.nombre.is_empty() { incidente.proyecto.nombre = despues.titulo.clone(); }
        if let Some(ev) = ev {
            let salida = ev.extra.get("failed_test_output").or_else(|| ev.extra.get("test_output")).and_then(serde_json::Value::as_str).or(ev.error.as_deref()).unwrap_or_default();
            incidente.evidencia.ultimas_lineas = salida.lines().rev().take(20).map(str::to_owned).collect::<Vec<_>>().into_iter().rev().collect();
            if let Some(recibo) = ev.receipts.last() {
                incidente.agente = Agente { proveedor: Some(recibo.agent.clone()), modelo: recibo.modelo.clone() };
                incidente.rol = match recibo.role.as_str() { "auditor" => "auditor", "supervisor" => "supervisor", "repair" | "reparación" => "reparador", _ => "implementador" }.into();
                if recibo.exit_code != 0 {
                    incidente.evidencia.comando = Some(recibo.executable.clone());
                    incidente.evidencia.codigo_salida = Some(recibo.exit_code);
                }
            }
        }
        observar(data, &incidente);
    }
}

pub(crate) fn registrar_reparacion(data: &Path, run: &str, m: &ManifiestoMision, a: &AsignacionMision, motivo: &str, repeticiones: u32, ronda: u32) {
    let contexto = crate::objetivos_store::JsonObjetivosStore::listar_solo_lectura(data).ok()
        .and_then(|os| os.into_iter().find_map(|o| o.tareas.into_iter().find(|t| t.mision.as_deref() == Some(run)).map(|t| (o.titulo, t))));
    let nombre = contexto.as_ref().map(|(nombre, _)| nombre.clone());
    let tarea = contexto.map(|(_, t)| t);
    let mut t = tarea.unwrap_or_else(|| Tarea::nueva(crate::objetivos::TareaInput {
        id: m.name.clone().unwrap_or_else(|| run.into()), criterio: m.objective.clone(), depende_de: vec![], variantes: vec![], revision_manual: false,
        archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
    }));
    t.mision = Some(run.into());
    let mut i = crear(&t, Some(m), Evento::Reparacion, motivo, repeticiones);
    if i.proyecto.nombre.is_empty() { i.proyecto.nombre = nombre.unwrap_or_else(|| m.project.id.clone()); }
    i.intento = t.intentos.max(1);
    i.ronda = Some(ronda);
    i.agente = Agente { proveedor: Some(a.agent.clone()), modelo: a.config.as_ref().and_then(|c| c.modelo.clone()) };
    observar(data, &i);
}
