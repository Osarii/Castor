//! Piezas compartidas por el despacho serial y el concurrente: registro del intento,
//! evidencia final y aplicación del resultado al objetivo.
use super::*;

/// Datos extra de una fase concurrente al aplicar su resultado.
pub(super) struct ResultadoFase {
    pub rama: String,
    /// Commit con el resultado en la rama de la fase (solo si la misión fue verificada).
    pub commit: Option<String>,
}

/// Registra el intento (presupuesto, misión y estado) antes de entregarlo al ejecutor.
#[allow(clippy::too_many_arguments)]
pub(super) fn registrar_intento(
    store: &mut dyn ObjetivosStore,
    objetivo_id: &str,
    i: usize,
    mision_id: &str,
    costo: u64,
    agente_nombre: &str,
    ahora_secs: u64,
    manifiesto: &ManifiestoMision,
) -> Result<crate::turno_operador::TurnoOperador, String> {
    let mut turno = crate::turno_operador::TurnoOperador::default();
    store.cambiar(objetivo_id, "intento_reservado", &mut |obj| {
        if obj.pausado || obj.cancelado || obj.vencido || !obj.lista(i)
            || !obj.en_horario(ahora_secs) || !obj.permite_intento(i)
        {
            return Err("El objetivo cambió antes del despacho; no se inició misión".into());
        }
        if manifiesto.plantilla.is_none() {
            turno = crate::mensajes_cola::tomar(obj, &obj.tareas[i].entrada.id.clone(), mision_id);
        }
        turno.permisos = obj.politica.permisos;
        obj.invocaciones_reservadas += costo;
        let t = &mut obj.tareas[i];
        t.intento_aprobado = false;
        t.arranque_reserva = identidad_arranque();
        t.intentos += 1;
        t.intentos_agente += 1;
        t.mision = Some(mision_id.to_string());
        t.historial_misiones.push(mision_id.to_string());
        t.estado = EstadoTarea::EnCurso;
        t.motivo = "Ejecutando misión autorizada".into();

        let mut por_prov = BTreeMap::new();
        if manifiesto.plantilla.is_none() {
            for agente in [manifiesto.agente_supervisor(), manifiesto.agente_auditor()].into_iter()
                .chain(manifiesto.assignments.iter().map(|a| a.agent.as_str()))
            {
                *por_prov.entry(agente.to_string()).or_insert(0) += 1;
            }
        }
        t.uso_intentos.push(UsoIntento {
            mision: mision_id.to_string(),
            agente: agente_nombre.to_string(),
            reservadas: costo,
            reservadas_por_proveedor: por_prov,
            uso_observado: None,
        });
        Ok(())
    })?;
    Ok(turno)
}

pub(super) fn revertir_sin_hilo(obj: &mut Objetivo, previo: &Objetivo, i: usize, run_id: &str) {
    crate::mensajes_cola::devolver_sin_recibos(obj, run_id);
    if obj.tareas[i].mision.as_deref() == Some(run_id) {
        obj.tareas[i] = previo.tareas[i].clone();
        obj.invocaciones_reservadas = obj.invocaciones_reservadas.saturating_sub(previo.costo_intento(i));
        obj.pausado = true;
    }
}

pub(super) fn evidencia_fallida(run_id: &str, manifiesto: &ManifiestoMision, err: String) -> EvidenciaCorrida {
    EvidenciaCorrida {
        file_diffs: vec![],
        before_capture_id: None,
        after_capture_id: None,
        run_id: run_id.to_string(),
        project_id: manifiesto.project.id.clone(),
        mode: "mission".into(),
        status: "FAILED".into(),
        objective: manifiesto.objective.clone(),
        changed_files: Vec::new(),
        provider_invocations: 0,
        receipts: Vec::new(),
        audit_verdict: None,
        error: Some(err.clone()),
        reason: Some(err),
        extra: json!({}),
    }
}

/// Añade los archivos tocados que el ejecutor no declaró y aplica las comprobaciones de HEAD y de prueba.
pub(super) fn completar_evidencia(
    evidencia: &mut EvidenciaCorrida,
    repo: &Path,
    archivos_antes: Result<Vec<String>, String>,
    identidad_antes: &Result<(String, String), String>,
    prueba_aceptacion: Option<&str>,
) {
    if let (Ok(antes), Ok(despues)) = (archivos_antes, crate::safe_git::archivos_modificados(repo)) {
        for ruta in despues.into_iter().filter(|ruta| !antes.contains(ruta)) {
            if !evidencia.changed_files.contains(&ruta) {
                evidencia.changed_files.push(ruta);
            }
        }
    }

    let identidad_despues = super::despacho::identidad_git_fase(repo);
    if !super::despacho::misma_identidad_git(identidad_antes, &identidad_despues) {
        let previo = evidencia.error.clone().or_else(|| evidencia.reason.clone());
        evidencia.status = "FAILED".into();
        evidencia.reason = Some("HEAD_CAMBIO_DURANTE_FASE".into());
        evidencia.error = Some(format!("El HEAD o la rama del repositorio cambiaron durante la fase{}",
            previo.map(|s| format!("; {s}")).unwrap_or_default()));
    }

    if matches!(evidencia.status.as_str(), "VERIFIED" | "AUDIT_INCOMPLETE") {
        if let Ok(snapshot) = serde_json::from_value::<crate::evidence::SnapshotAuditoria>(
            evidencia.extra["audit_snapshot"].clone(),
        ) {
            // La última comparación cubre cambios ajenos entre el auditor y la publicación de evidencia.
            if let Some(alcance) = evidencia.extra.get("audit_scope").and_then(|v| serde_json::from_value::<Vec<String>>(v.clone()).ok()) {
                if let Err(error) = snapshot.exigir(repo, &alcance) {
                    evidencia.status = "FAILED".into();
                    evidencia.reason = Some("AUDIT_SNAPSHOT_CHANGED".into());
                    evidencia.audit_verdict = None;
                    evidencia.error = Some(error);
                }
            }
        }
    }

    if let Some(nombre) = prueba_aceptacion.filter(|_| crate::corrida_silencio::motivo(evidencia).is_none()
        && evidencia.error.as_deref().is_none_or(|e| !e.contains("TERMINATION_UNCONFIRMED") && !e.contains("CANCELLED"))
        && !crate::cerebro::preguntas::es_pregunta(evidencia) && !crate::cerebro::cupos::es_espera(evidencia)) {
        let aceptada = evidencia.extra.get("test_output").and_then(Value::as_str)
            .is_some_and(|salida| super::despacho::salida_prueba_exitosa(salida, nombre));
        if !aceptada && evidencia.reason.as_deref() != Some("HEAD_CAMBIO_DURANTE_FASE") {
            evidencia.status = "FAILED".into();
            evidencia.reason = Some("PRUEBA_ACEPTACION_NO_VERIFICADA".into());
            evidencia.error = Some(format!("La salida de pruebas no demuestra que '{nombre}' terminó con éxito y no fue ignorada"));
        }
    }
}

/// Indica si la evidencia cumple todo lo exigido para marcar la tarea como verificada.
pub(super) fn es_exito(evidencia: &EvidenciaCorrida, manifiesto: &ManifiestoMision) -> bool {
    evidencia.status == "VERIFIED"
        && evidencia.audit_verdict.as_deref() == Some("PASS")
        && evidencia.changed_files.iter().all(|c| crate::scope_audit::ruta_autorizada(c, &manifiesto.authorized_files))
}

/// Aplica el resultado de un intento al objetivo. Con `fase` (despacho concurrente) la tarea
/// guarda su rama en vez de dejar cambios sueltos en el repositorio.
#[allow(clippy::too_many_arguments)]
pub(super) fn aplicar_resultado(
    obj: &mut Objetivo,
    i: usize,
    evidencia: &EvidenciaCorrida,
    manifiesto: &ManifiestoMision,
    mision_id: &str,
    identidad_git_antes: &Result<(String, String), String>,
    fase: Option<&ResultadoFase>,
    cancelada: bool,
) -> Result<(), String> {
    if obj.tareas[i].mision.as_deref() != Some(mision_id) {
        return Err("La misión cambió antes de reconciliar su resultado".into());
    }
    if evidencia.receipts.is_empty() {
        crate::mensajes_cola::devolver_sin_recibos(obj, mision_id);
    }
    if !evidencia.receipts.is_empty() {
        if let Some(uso) = obj.tareas[i].uso_intentos.iter_mut().find(|u| u.mision == evidencia.run_id) {
            uso.uso_observado = Some(UsoObservado::desde_recibos(&evidencia.receipts));
        }
    }
    if !obj.cancelado && cancelada && crate::corrida_silencio::reanudacion_solicitada(obj, &obj.tareas[i].entrada.id) {
        crate::corrida_silencio::conciliar_reanudacion(obj, i, evidencia, manifiesto,
            identidad_git_antes.as_ref().ok().map(|(_, rama)| rama.as_str()));
        return Ok(());
    }
    if obj.cancelado || cancelada {
        let t = &mut obj.tareas[i];
        t.estado = if obj.cancelado { EstadoTarea::Descartada } else { EstadoTarea::EsperandoAprobacion };
        t.intento_aprobado = false;
        t.motivo = if obj.cancelado { "Objetivo cancelado por el operador" }
            else { "Misión cancelada por el operador; requiere aprobación para reintentar" }.into();
        return Ok(());
    }
    if crate::corrida_silencio::conciliar(obj, i, evidencia, manifiesto,
        identidad_git_antes.as_ref().ok().map(|(_, rama)| rama.as_str())) { return Ok(()) }
    if crate::cerebro::preguntas::conciliar(obj, i, evidencia, false) { return Ok(()) }
    if crate::cerebro::cupos::conciliar(obj, i, evidencia) { return Ok(()) }
    if resolver_estado_auditoria(obj, i, evidencia) { return Ok(()); }
    let exito = es_exito(evidencia, manifiesto);

    if exito {
        let t = &mut obj.tareas[i];
        t.estado = EstadoTarea::Verificada;
        t.checkpoint = None;
        t.motivo = "Misión verificada con éxito (PASS)".into();
        if let Some(f) = fase {
            t.rama_fase = Some(f.rama.clone());
            t.commit_fase = f.commit.clone();
            t.motivo = format!("Misión verificada; resultado en la rama {} a la espera de integración", f.rama);
        }
        if obj.politica.modo == Modo::Supervisado {
            obj.pausado = true;
        }
        obj.fases_verificadas_corrida = obj.fases_verificadas_corrida.saturating_add(1);
        if obj.politica.max_fases_por_corrida.is_some_and(|max| obj.fases_verificadas_corrida >= max) {
            obj.pausado = true;
            obj.tareas[i].motivo = "Límite de fases por corrida alcanzado".into();
        }
        return Ok(());
    }

    let err_msg = match (&evidencia.reason, &evidencia.error) {
        (Some(reason), Some(error)) => format!("{reason}: {error}"),
        (Some(reason), None) => reason.clone(),
        (None, Some(error)) => error.clone(),
        (None, None) => "Fallo en auditoría o pruebas".into(),
    };
    let firma = format!("{}:{}", evidencia.status, sha256_hex(&err_msg));
    let motivo = format!("{}: {err_msg}", evidencia.status);
    let archivos_tocados: Vec<String> = evidencia.changed_files.iter()
        .filter(|ruta| crate::scope_audit::ruta_autorizada(ruta, &manifiesto.authorized_files))
        .cloned()
        .collect();
    let tiene_parcial = !archivos_tocados.is_empty();
    obj.fallo_con_motivo(i, firma, motivo, false);
    // Solo cuando ya no hay reintento ni aprobación pendiente: un fallo con reintentos disponibles sigue siendo Pendiente.
    // Una fase concurrente descarta su worktree, así que no deja un checkpoint con archivos inexistentes.
    if fase.is_none() && tiene_parcial && obj.tareas[i].estado == EstadoTarea::Fallida {
        let t = &mut obj.tareas[i];
        t.estado = EstadoTarea::Parcial;
        t.checkpoint = Some(CheckpointTarea {
            run_id: mision_id.to_string(),
            archivos_tocados,
            base_commit: manifiesto.project.base_commit.clone(),
            base_rama: identidad_git_antes.as_ref().ok().map(|(_, rama)| rama.clone()),
        });
    }
    if obj.politica.modo == Modo::Supervisado {
        obj.pausado = true;
    }
    Ok(())
}

#[cfg(test)]
#[path = "intento_tests.rs"]
mod tests;

pub(crate) fn resolver_estado_auditoria(obj: &mut Objetivo, i: usize, ev: &EvidenciaCorrida) -> bool {
    let estado = if ev.status == "AUDIT_INCOMPLETE" {
        EstadoTarea::AuditoriaIncompleta
    } else if matches!(ev.reason.as_deref(), Some("AUDITOR_BLOCK" | "MAX_REPAIRS_EXCEEDED" | "AUDITOR_REPAIR")) {
        EstadoTarea::FallidaAuditoria
    } else {
        return false;
    };
    let tarea = &mut obj.tareas[i];
    tarea.estado = estado;
    tarea.intento_aprobado = false;
    tarea.checkpoint = None;
    tarea.motivo = ev.error.clone().or_else(|| ev.reason.clone()).unwrap_or_default();
    if obj.politica.modo == Modo::Supervisado { obj.pausado = true; }
    true
}
