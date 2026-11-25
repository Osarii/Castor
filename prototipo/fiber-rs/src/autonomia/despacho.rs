//! Despacho y reconciliación de tareas autorizadas.
use super::*;

/// Ejecuta una iteración completa del trabajador de objetivos persistentes.
pub fn paso(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
) -> Result<(), String> {
    paso_filtrado(store, ejecutor, data_dir, misiones, None).map(|_| ())
}

/// Devuelve si se reservó y ejecutó una tarea del objetivo autorizado.
pub fn paso_objetivo(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
    objetivo_id: &str,
) -> Result<bool, String> {
    paso_filtrado(store, ejecutor, data_dir, misiones, Some(objetivo_id))
}

fn paso_filtrado(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
    objetivo_id: Option<&str>,
) -> Result<bool, String> {
    let ahora_secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let objetivos = store.listar()?;

    // 1. Aplicar vencimientos automáticos de objetivos
    for o in &objetivos {
        if !o.vencido && !o.cancelado && o.vencio(ahora_secs) {
            store.cambiar(&o.id, "plazo_vencido", &mut |obj| {
                obj.vencido = true;
                obj.pausado = true;
                Ok(())
            })?;
        }
    }

    // 2. Si hay ejecuciones pendientes o bloqueadas que impiden nuevos despachos
    let mut proyectos_en_vuelo = std::collections::BTreeSet::new();
    let mut activas_en_curso = 0;
    for o in &objetivos {
        if objetivo_id.is_none_or(|id| o.id == id)
            && o.tareas.iter().any(|t| t.estado == EstadoTarea::Bloqueada) {
            return Ok(false);
        }
        for t in &o.tareas {
            if t.estado == EstadoTarea::EnCurso {
                activas_en_curso += 1;
                if let Some(m) = t.entrada.variantes.get(t.variante) {
                    if let Some(pid) = m.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                        proyectos_en_vuelo.insert(pid.to_string());
                    }
                }
            }
        }
    }

    if activas_en_curso >= misiones.limite() {
        return Ok(false);
    }

    // 3. Buscar la siguiente tarea lista para ser despachada
    for o in &objetivos {
        if objetivo_id.is_some_and(|id| o.id != id) {
            continue;
        }
        if o.pausado || o.cancelado || o.vencido {
            continue;
        }
        if o.politica.modo == Modo::Supervisado && o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
            continue;
        }

        for i in 0..o.tareas.len() {
            if !o.lista(i) || !o.en_horario(ahora_secs) {
                continue;
            }

            let tarea = &o.tareas[i];
            let variante = &tarea.entrada.variantes[tarea.variante];
            let pid = match variante.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                Some(p) => p,
                None => continue,
            };

            if proyectos_en_vuelo.contains(pid) || !misiones.disponible(pid) {
                continue;
            }

            if !o.permite_intento(i) {
                let tid = tarea.entrada.id.clone();
                store.cambiar(&o.id, "presupuesto_agotado", &mut |obj| {
                    if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                        t.estado = EstadoTarea::EsperandoAprobacion;
                        t.motivo = "BLOQUEO: presupuesto de invocaciones agotado".into();
                    }
                    Ok(())
                })?;
                continue;
            }

            // Exigir base confirmada si tiene dependencias
            if !tarea.entrada.depende_de.is_empty() && tarea.base_integrada.is_none() {
                let tid = tarea.entrada.id.clone();
                store.cambiar(&o.id, "integracion_pendiente", &mut |obj| {
                    if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                        t.estado = EstadoTarea::EsperandoAprobacion;
                        t.motivo = "BLOQUEO: confirme una base Git que incluya las dependencias".into();
                    }
                    Ok(())
                })?;
                continue;
            }

            // REGISTRO DEL INTENTO ANTES DE DESPACHAR
            let run_id = Uuid::new_v4().to_string();
            let costo = o.costo_intento(i);
            let agente_nombre = variante.agente.clone();
            let mision_id_para_ejecutar = run_id.clone();

            let manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                .map_err(|e| format!("Manifiesto inválido en despacho: {e}"))?;
            validar_manifiesto(&manifiesto)?;
            let reserva = match misiones.reservar(pid, data_dir, &run_id) {
                Ok(reserva) => reserva,
                Err(_) => continue,
            };

            store.cambiar(&o.id, "intento_reservado", &mut |obj| {
                if obj.pausado || obj.cancelado || obj.vencido || !obj.lista(i)
                    || !obj.en_horario(ahora_secs) || !obj.permite_intento(i)
                {
                    return Err("El objetivo cambió antes del despacho; no se inició misión".into());
                }
                obj.invocaciones_reservadas += costo;
                let t = &mut obj.tareas[i];
                t.intento_aprobado = false;
                t.arranque_reserva = identidad_arranque();
                t.intentos += 1;
                t.intentos_agente += 1;
                t.mision = Some(mision_id_para_ejecutar.clone());
                t.historial_misiones.push(mision_id_para_ejecutar.clone());
                t.estado = EstadoTarea::EnCurso;
                t.motivo = "Ejecutando misión autorizada".into();

                let mut por_prov = BTreeMap::new();
                if costo == 3 {
                    por_prov.insert("claude".to_string(), 2);
                    por_prov.insert(agente_nombre.clone(), 1);
                }
                t.uso_intentos.push(UsoIntento {
                    mision: mision_id_para_ejecutar.clone(),
                    agente: agente_nombre.clone(),
                    reservadas: costo,
                    reservadas_por_proveedor: por_prov,
                    uso_observado: None,
                });
                Ok(())
            })?;

            // Ejecución de la tarea con EjecutorMision
            let resultado_ejecucion = ejecutor.ejecutar_manifiesto_con_cuenta(
                &manifiesto, &mision_id_para_ejecutar, &reserva.cancelar, o.cuenta_codex.as_deref(), data_dir,
            );

            let evidencia = match resultado_ejecucion {
                Ok(ev) => ev,
                Err(err) => EvidenciaCorrida {
                    file_diffs: vec![],
                    before_capture_id: None,
                    after_capture_id: None,
                    run_id: mision_id_para_ejecutar.clone(),
                    project_id: manifiesto.project.id.clone(),
                    mode: "mission".into(),
                    status: "FAILED".into(),
                    objective: manifiesto.objective.clone(),
                    changed_files: Vec::new(),
                    provider_invocations: 0,
                    receipts: Vec::new(),
                    audit_verdict: None,
                    reason: None,
                    error: Some(err),
                    extra: json!({}),
                },
            };

            // Guardar la evidencia final en `objetivos-resultados/`
            guardar_resultado(data_dir, &evidencia)?;

            // Reconciliar y procesar resultado final en el store
            store.cambiar(&o.id, "resultado_intento", &mut |obj| {
                if obj.tareas[i].mision.as_deref() != Some(&mision_id_para_ejecutar) {
                    return Err("La misión cambió antes de reconciliar su resultado".into());
                }
                let t = &mut obj.tareas[i];
                if !evidencia.receipts.is_empty() {
                    if let Some(uso) = t.uso_intentos.iter_mut().find(|u| u.mision == evidencia.run_id) {
                        uso.uso_observado = Some(UsoObservado::desde_recibos(&evidencia.receipts));
                    }
                }
                let exito = evidencia.status == "VERIFIED"
                    && evidencia.audit_verdict.as_deref() == Some("PASS")
                    && evidencia.changed_files.iter().all(|c| crate::scope_audit::ruta_autorizada(c, &manifiesto.authorized_files));

                if exito {
                    t.estado = EstadoTarea::Verificada;
                    t.motivo = "Misión verificada con éxito (PASS)".into();
                    if obj.politica.modo == Modo::Supervisado {
                        obj.pausado = true;
                    }
                } else {
                    let err_msg = match (&evidencia.reason, &evidencia.error) {
                        (Some(reason), Some(error)) => format!("{reason}: {error}"),
                        (Some(reason), None) => reason.clone(),
                        (None, Some(error)) => error.clone(),
                        (None, None) => "Fallo en auditoría o pruebas".into(),
                    };
                    let firma = format!("{}:{}", evidencia.status, sha256_hex(&err_msg));
                    obj.fallo(i, firma, false);
                    if obj.politica.modo == Modo::Supervisado {
                        obj.pausado = true;
                    }
                }
                Ok(())
            })?;

            return Ok(true);
        }
    }

    Ok(false)
}
