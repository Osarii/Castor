//! Piezas compartidas por el despacho serial y el concurrente: registro del intento,
//! evidencia final y aplicación del resultado al objetivo.
use super::*;
use crate::mission_orchestration::{salida_fallida, FALLO_PRUEBAS, MOTIVO_FALLO_PRUEBAS};

pub(super) fn contexto_pruebas(data: &Path, tarea: &Tarea, m: &ManifiestoMision) -> Option<String> {
    if let Some(anterior) = tarea.historial_misiones.last().or(tarea.mision.as_ref()) {
        let leer = |m: &ManifiestoMision| crate::objetivo_resultado::leer_resultado(data, anterior, m).ok().flatten();
        let evidencia = leer(m).or_else(|| {
            let variante = tarea.variante.checked_sub(1).and_then(|i| tarea.entrada.variantes.get(i))?;
            let m = serde_json::from_value(variante.manifiesto.clone()).ok()?;
            leer(&m)
        });
        if let Some(evidencia) = evidencia {
            if evidencia.reason.as_deref() == Some(FALLO_PRUEBAS) {
                return Some(evidencia.extra["test_output"].as_str().filter(|s| !s.is_empty())
                    .map(salida_fallida).unwrap_or_else(|| MOTIVO_FALLO_PRUEBAS.into()));
            }
        }
    }
    (tarea.diagnostico == Some(Diagnostico::Pruebas) && tarea.motivo.starts_with(FALLO_PRUEBAS))
        .then(|| MOTIVO_FALLO_PRUEBAS.into())
}

/// Nota para el reintento cuando el intento anterior se cortó por un comando negado.
pub(super) fn pista_comando_negado(data: &Path, tarea: &Tarea, m: &ManifiestoMision) -> Option<String> {
    let anterior = tarea.historial_misiones.last().or(tarea.mision.as_ref())?;
    let error = crate::objetivo_resultado::leer_resultado(data, anterior, m).ok().flatten().and_then(|e| e.error);
    let negado = [error.as_deref(), Some(tarea.motivo.as_str())].into_iter().flatten()
        .any(|texto| texto.contains(crate::proveedor_real::MARCA_COMANDO_NEGADO));
    negado.then(|| "El intento anterior se cortó sin guardar nada porque pediste un comando no permitido. No uses la terminal para listar, buscar, leer ni crear carpetas: usa list_dir, find_by_name, grep_search, view_file y write_to_file. Los únicos comandos que puedes correr son `bun test` y `bun run build`.".into())
}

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
    agente_nombre: &str,
    ahora_secs: u64,
    manifiesto: &ManifiestoMision,
    fase: Option<&crate::fases_git::FaseWorktree>,
) -> Result<crate::turno_operador::TurnoOperador, String> {
    let mut turno = crate::turno_operador::TurnoOperador::default();
    store.cambiar(objetivo_id, "intento_reservado", &mut |obj| {
        if obj.pausado || obj.cancelado || obj.vencido || !obj.lista(i)
            || !obj.en_horario(ahora_secs) || !obj.permite_intento(i)
        {
            return Err("El objetivo cambió antes del despacho; no se inició misión".into());
        }
        let ajuste = obj.tareas[i].ajuste_proximo_intento.as_ref();
        if ajuste.map(|a| &a.texto) != manifiesto.turno.ajuste_proximo_intento.as_ref()
            || ajuste.and_then(|a| a.alcance.as_ref()).is_some_and(|rutas|
                rutas != &manifiesto.authorized_files || !crate::fase_concurrencia::elegible_concurrente(obj, i)) {
            return Err("El ajuste cambió antes del despacho; no se inició misión".into());
        }
        if manifiesto.plantilla.is_none() {
            turno = crate::mensajes_cola::tomar(obj, &obj.tareas[i].entrada.id.clone(), mision_id);
        }
        turno.objetivo_id = Some(objetivo_id.to_owned());
        turno.permisos = obj.politica.permisos;
        turno.preparacion_automatica = obj.ejecucion_automatica();
        let costo = obj.reserva_intento(i);
        if costo < obj.costo_intento(i) {
            turno.tope_invocaciones = Some(costo as u32);
        }
        obj.invocaciones_reservadas = obj.invocaciones_reservadas.saturating_add(costo);
        crate::rotacion_cuentas::registrar(obj, i);
        let t = &mut obj.tareas[i];
        let recursos: Vec<_> = t.destrabador.recursos.iter().map(|r| r.hacia.clone()).collect();
        if let Some(ajuste) = t.ajuste_proximo_intento.take() {
            t.destrabador.ajuste_anterior = Some(ajuste.texto.clone());
            t.destrabador.recursos.clear();
            t.destrabador.ajuste_en_cola = false;
            turno.ajuste_proximo_intento = Some(ajuste.texto);
            if let Some(rutas) = ajuste.alcance {
                for variante in &mut t.entrada.variantes {
                    variante.manifiesto["authorized_files"] = json!(rutas);
                    variante.manifiesto["assignments"][0]["write_scope"] = json!(rutas);
                }
            }
        }
        t.intento_aprobado = false;
        t.arranque_reserva = identidad_arranque();
        t.intentos += 1;
        t.intentos_agente += 1;
        t.mision = Some(mision_id.to_string());
        if let Some(fase) = fase {
            t.checkpoint = Some(CheckpointTarea {
                run_id: mision_id.to_string(),
                archivos_tocados: {
                    let mut rutas = t.checkpoint.take().map_or_else(Vec::new, |c| c.archivos_tocados);
                    rutas.extend(recursos);
                    rutas.sort();
                    rutas.dedup();
                    rutas
                },
                base_commit: fase.base_commit.clone(),
                base_rama: Some(format!("refs/heads/{}", fase.rama)),
            });
        }
        t.historial_misiones.push(mision_id.to_string());
        t.estado = EstadoTarea::EnCurso;
        t.espera_cuota = None;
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
        if let Some(uso) = obj.tareas[i].uso_intentos.iter().find(|u| u.mision == run_id) {
            obj.invocaciones_reservadas = obj.invocaciones_reservadas.saturating_sub(uso.reservadas);
        }
        obj.tareas[i] = previo.tareas[i].clone();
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
        && !matches!(evidencia.reason.as_deref(), Some("TESTS_NOT_EXECUTABLE" | FALLO_PRUEBAS))
        && !crate::cerebro::preguntas::es_pregunta(evidencia) && !crate::cerebro::cupos::es_espera(evidencia)
        && !crate::cuota_espera::es_evidencia(evidencia)) {
        let aceptada = evidencia.extra.get("test_output").and_then(Value::as_str)
            .is_some_and(|salida| super::despacho::salida_prueba_exitosa(salida, nombre));
        if !aceptada && evidencia.reason.as_deref() != Some("HEAD_CAMBIO_DURANTE_FASE") {
            evidencia.status = "FAILED".into();
            evidencia.reason = Some("PRUEBA_ACEPTACION_NO_VERIFICADA".into());
            evidencia.error = Some(format!("La salida de pruebas no demuestra que '{nombre}' terminó con éxito y no fue ignorada"));
        }
    }
}

/// Respaldo completo contra la base, incluidos archivos heredados del intento anterior.
pub(super) fn completar_candidato(ev: &mut EvidenciaCorrida, repo: &Path, base: &str, alcance: &[String]) -> Result<(), String> {
    let archivos = crate::generados::modificados(repo, alcance)?;
    crate::secretos::revisar_archivos(repo, &archivos)?;
    let diffs = crate::evidence::diff_checkpoint(repo, base, &archivos)?;
    for diff in &diffs {
        if !ev.changed_files.contains(&diff.path) { ev.changed_files.push(diff.path.clone()); }
    }
    ev.file_diffs = diffs;
    Ok(())
}

/// Indica si la evidencia cumple todo lo exigido para marcar la tarea como verificada.
pub(super) fn es_exito(evidencia: &EvidenciaCorrida, manifiesto: &ManifiestoMision) -> bool {
    let mut alcance = evidencia.alcance_con_instalacion(&manifiesto.authorized_files);
    if let Some(ampliadas) = evidencia.extra.get("alcance_pruebas_ampliado").and_then(Value::as_array) {
        for ruta in ampliadas.iter().filter_map(Value::as_str) {
            if crate::alcance_pruebas::es_archivo_prueba(ruta) && !alcance.iter().any(|a| a == ruta) {
                alcance.push(ruta.to_string());
            }
        }
    }
    evidencia.status == "VERIFIED"
        && evidencia.audit_verdict.as_deref() == Some("PASS")
        && evidencia.changed_files.iter().all(|c| crate::scope_audit::ruta_autorizada(c, &alcance))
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
    data: &Path,
) -> Result<(), String> {
    if obj.tareas[i].mision.as_deref() != Some(mision_id) {
        return Err("La misión cambió antes de reconciliar su resultado".into());
    }
    if evidencia.receipts.is_empty() {
        crate::mensajes_cola::devolver_sin_recibos(obj, mision_id);
    }
    obj.liquidar_intento(i, evidencia, Some(data));
    if !obj.cancelado && cancelada && crate::corrida_silencio::reanudacion_solicitada(obj, &obj.tareas[i].entrada.id) {
        crate::corrida_silencio::conciliar_reanudacion(obj, i, evidencia, manifiesto,
            identidad_git_antes.as_ref().ok().map(|(_, rama)| rama.as_str()));
        return Ok(());
    }
    if obj.cancelado || cancelada {
        let t = &mut obj.tareas[i];
        t.checkpoint = None;
        t.estado = if obj.cancelado { EstadoTarea::Descartada } else { EstadoTarea::EsperandoAprobacion };
        t.intento_aprobado = false;
        t.motivo = if obj.cancelado { "Objetivo cancelado por el operador" }
            else { "Misión cancelada por el operador" }.into();
        return Ok(());
    }
    if crate::corrida_silencio::conciliar(obj, i, evidencia, manifiesto,
        identidad_git_antes.as_ref().ok().map(|(_, rama)| rama.as_str())) { return Ok(()) }
    if crate::cerebro::preguntas::conciliar(obj, i, evidencia, false) { return Ok(()) }
    if evidencia.provider_invocations == 0
        && (crate::cerebro::cupos::es_espera(evidencia) || crate::cuota_espera::es_evidencia(evidencia)) {
        if let Some(texto) = &manifiesto.turno.ajuste_proximo_intento {
            // El alcance ya quedó aplicado al reservar, pero el agente aún no recibió el texto.
            obj.tareas[i].ajuste_proximo_intento = Some(crate::objetivo_alcance::AjusteIntento {
                texto: texto.clone(), alcance: None,
            });
        }
    }
    if conciliar_cupos_con(obj, i, evidencia, data, crate::cuota_espera::ahora_secs(), crate::rotacion_cuentas::rotar) {
        return Ok(());
    }
    if crate::cuota_espera::conciliar(obj, i, evidencia) {
        crate::rotacion_cuentas::rotar(obj, i, data);
        return Ok(())
    }
    if let Some(error) = evidencia.error.as_deref().filter(|e| e.starts_with("NECESITA_DEPENDENCIA:")) {
        let t = &mut obj.tareas[i];
        t.estado = EstadoTarea::EsperandoAprobacion;
        t.motivo = error.into();
        t.intento_aprobado = false;
        return Ok(());
    }
    if matches!(evidencia.reason.as_deref(), Some("REPAIR_REPEATED_CAUSE" | "REPAIR_NO_CHANGES")) {
        obj.tareas[i].estado = EstadoTarea::EsperandoAprobacion;
        let causa = evidencia.error.as_deref().unwrap_or("La reparación repitió el fallo anterior");
        obj.tareas[i].motivo = if causa.starts_with("El criterio no se puede cumplir") || causa.starts_with("La reparación repite el mismo fallo:") { causa.into() }
            else { format!("El criterio no se puede cumplir dentro de la fase: {causa}") };
        return Ok(());
    }
    if let Some(ampliadas) = evidencia.extra.get("alcance_pruebas_ampliado").and_then(Value::as_array) {
        for ruta in ampliadas.iter().filter_map(Value::as_str) {
            if crate::alcance_pruebas::es_archivo_prueba(ruta) {
                let aviso = crate::alcance_pruebas::mensaje_autorizacion(ruta);
                if obj.avisos.len() < 100 && !obj.avisos.contains(&aviso) {
                    obj.avisos.push(aviso);
                }
            }
        }
    }
    let exito = es_exito(evidencia, manifiesto);
    if !exito && obj.presupuesto_agotado() {
        obj.fallar_por_presupuesto(i);
        return Ok(());
    }
    if resolver_fallo_pruebas(obj, i, evidencia) { return Ok(()); }
    if resolver_estado_auditoria(obj, i, evidencia) { return Ok(()); }
    if let Some(error) = evidencia.error.as_deref().filter(|e| obj.ejecucion_automatica() && e.starts_with("PREPARACION_")) {
        obj.tareas[i].estado = EstadoTarea::EsperandoAprobacion;
        obj.tareas[i].motivo = format!("BLOQUEO: {error}");
        return Ok(());
    }
    if exito {
        let automatica = obj.ejecucion_automatica();
        let t = &mut obj.tareas[i];
        t.estado = EstadoTarea::Verificada;
        t.checkpoint = None;
        t.diagnostico = None;
        t.motivo = "Misión verificada con éxito (PASS)".into();
        if let Some(f) = fase {
            t.rama_fase = Some(f.rama.clone());
            t.commit_fase = f.commit.clone();
            t.motivo = format!("Misión verificada; resultado en la rama {} a la espera de integración", f.rama);
        }
        if obj.politica.modo == Modo::Supervisado && !obj.ejecucion_automatica() {
            obj.pausado = true;
        }
        obj.fases_verificadas_corrida = obj.fases_verificadas_corrida.saturating_add(1);
        if !automatica
            && obj.politica.max_fases_por_corrida.is_some_and(|max| obj.fases_verificadas_corrida >= max) {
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
    let alcance = evidencia.alcance_con_instalacion(&manifiesto.authorized_files);
    let archivos_tocados: Vec<String> = evidencia.changed_files.iter()
        .filter(|ruta| crate::scope_audit::ruta_autorizada(ruta, &alcance))
        .cloned()
        .collect();
    let tiene_parcial = !archivos_tocados.is_empty();
    obj.fallo_con_motivo(i, firma, motivo, false);
    // Los objetivos antiguos pueden dejar un parcial en la carpeta original.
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
    if obj.politica.modo == Modo::Supervisado && !obj.ejecucion_automatica() {
        obj.pausado = true;
    }
    Ok(())
}

fn conciliar_cupos_con(
    obj: &mut Objetivo,
    i: usize,
    evidencia: &EvidenciaCorrida,
    data: &Path,
    ahora: u64,
    rotar: impl FnOnce(&mut Objetivo, usize, &Path),
) -> bool {
    let pausado_antes = obj.pausado;
    if !crate::cerebro::cupos::conciliar(obj, i, evidencia) {
        return false;
    }
    if let Some((agente, hasta)) = crate::cerebro::cupos::espera_de_cuenta(evidencia) {
        let (hasta_unix, hora_conocida) = match hasta {
            Some(ts) if ts > ahora => (ts, true),
            _ => (ahora.saturating_add(crate::cuota_espera::INTERVALO_REINTENTO_SECS), false),
        };
        let motivo_cupos = obj.tareas[i].motivo.clone();
        obj.tareas[i].espera_cuota = Some(crate::objetivos::EsperaCuota {
            agente,
            hasta_unix,
            hora_conocida,
        });
        rotar(obj, i, data);
        if obj.tareas[i].espera_cuota.is_none() {
            obj.tareas[i].estado = EstadoTarea::Pendiente;
            obj.pausado = pausado_antes;
        } else {
            obj.tareas[i].espera_cuota = None;
            obj.tareas[i].motivo = motivo_cupos;
        }
    }
    true
}

#[cfg(test)]
#[path = "intento_tests.rs"]
mod tests;

pub(crate) fn resolver_fallo_pruebas(obj: &mut Objetivo, i: usize, ev: &EvidenciaCorrida) -> bool {
    if ev.status != "FAILED" || ev.reason.as_deref() != Some(FALLO_PRUEBAS) { return false; }
    ampliar_alcance_pruebas_tarea(obj, i, ev);
    obj.fallo_pruebas(i);
    true
}

fn ampliar_alcance_pruebas_tarea(obj: &mut Objetivo, i: usize, ev: &EvidenciaCorrida) {
    let Some(salida) = ev.extra.get("test_output").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
        return;
    };
    let Some(t) = obj.tareas.get(i) else { return };
    let Some(variante) = t.entrada.variantes.get(t.variante) else { return };
    let Ok(manifiesto) = serde_json::from_value::<ManifiestoMision>(variante.manifiesto.clone()) else {
        return;
    };
    let nuevas = crate::alcance_pruebas::extraer_pruebas_fallidas(
        salida,
        Path::new(&manifiesto.project.repo),
        &manifiesto.authorized_files,
        &t.entrada.archivos_aceptacion,
    );
    if nuevas.is_empty() {
        return;
    }
    let mut variantes = t.entrada.variantes.clone();
    let mut cambio = false;
    for v in &mut variantes {
        let Ok(mut m) = serde_json::from_value::<ManifiestoMision>(v.manifiesto.clone()) else {
            continue;
        };
        for ruta in &nuevas {
            if !m.authorized_files.contains(ruta) {
                m.authorized_files.push(ruta.clone());
                cambio = true;
            }
            for asig in &mut m.assignments {
                if !asig.write_scope.contains(ruta) {
                    asig.write_scope.push(ruta.clone());
                }
            }
        }
        if validar_manifiesto(&m).is_ok() {
            if let Ok(val) = serde_json::to_value(&m) {
                v.manifiesto = val;
            }
        }
    }
    if cambio {
        obj.tareas[i].entrada.variantes = variantes;
        obj.revision_plan += 1;
        for ruta in &nuevas {
            let aviso = crate::alcance_pruebas::mensaje_autorizacion(ruta);
            if obj.avisos.len() < 100 && !obj.avisos.contains(&aviso) {
                obj.avisos.push(aviso);
            }
        }
    }
}

pub(crate) fn resolver_estado_auditoria(obj: &mut Objetivo, i: usize, ev: &EvidenciaCorrida) -> bool {
    let estado = if ev.status == "AUDIT_INCOMPLETE" {
        EstadoTarea::AuditoriaIncompleta
    } else if ev.reason.as_deref() == Some("TESTS_NOT_EXECUTABLE") || (ev.status != "VERIFIED"
        && obj.tareas[i].checkpoint.as_ref().is_some_and(|c| !c.archivos_tocados.is_empty()
            && c.base_rama.as_deref().is_some_and(|rama| rama.starts_with("refs/heads/castor/fase/"))))
    {
        EstadoTarea::EsperandoAprobacion
    } else if matches!(ev.reason.as_deref(), Some("AUDITOR_BLOCK" | "MAX_REPAIRS_EXCEEDED" | "AUDITOR_REPAIR")) {
        EstadoTarea::FallidaAuditoria
    } else {
        return false;
    };
    let tarea = &mut obj.tareas[i];
    tarea.estado = estado;
    tarea.intento_aprobado = false;
    tarea.motivo = ev.error.clone().or_else(|| ev.reason.clone()).unwrap_or_default();
    if obj.politica.modo == Modo::Supervisado && !obj.ejecucion_automatica() { obj.pausado = true; }
    true
}
