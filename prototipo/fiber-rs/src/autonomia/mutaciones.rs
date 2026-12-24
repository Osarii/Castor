use super::*;

pub(super) fn ejecutar(data: &Path, mut store: JsonObjetivosStore, accion: &str, datos: Value) -> Result<Value, String> {
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .ok_or("Falta parámetro 'id'")?;

    let ahora_secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    if accion == "eliminar" {
        store.eliminar(id)?;
        return Ok(json!({ "id": id, "eliminado": true }));
    }
    if matches!(accion, "encolar_mensaje" | "editar_mensaje" | "cancelar_mensaje") {
        return crate::mensajes_cola::comando(&mut store, accion, id, &datos, ahora_secs);
    }

    let ajuste = if matches!(accion, "continuar" | "reanudar_fase") {
        crate::objetivo_alcance::AjusteIntento::leer(&datos)?
    } else { None };
    let detalle_ajuste = ajuste.as_ref().map_or(Value::Null, |ajuste|
        json!({"ajuste_proximo_intento": ajuste.detalle(datos["tarea"].as_str().unwrap_or_default())}));

    let modificado = match accion {
        "configurar_destrabador" => {
            let config: crate::destrabador::Configuracion = serde_json::from_value(datos["config"].clone()).map_err(|e| e.to_string())?;
            config.validar()?;
            store.cambiar(id, accion, &mut |o| {
                o.politica.destrabador = config.clone();
                Ok(())
            })?
        },
        "cambiar_permisos" => store.cambiar(id, accion, &mut |o| crate::permisos::cambiar_datos(o, &datos))?,
        "ampliar_alcance" => store.cambiar(id, "ampliar_alcance", &mut |o| {
            crate::objetivo_alcance::ampliar(o, datos.get("tarea").and_then(Value::as_str).ok_or("Falta tarea")?,
                datos.get("confirmado") == Some(&Value::Bool(true)))
        })?,
        "pausar" => store.cambiar(id, "pausar", &mut |o| {
            o.pausado = true;
            Ok(())
        })?,
        "continuar" => store.cambiar_con_detalle(id, "continuar", detalle_ajuste, &mut |o| {
            if o.cancelado || o.vencido || o.vencio(ahora_secs) {
                return Err("No se puede continuar un objetivo cancelado o vencido".into());
            }
            if let Some(ajuste) = &ajuste {
                let tid = datos["tarea"].as_str().ok_or("Falta tarea")?;
                let t = o.tareas.iter_mut().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
                if !o.pausado || t.estado != EstadoTarea::Pendiente {
                    return Err("El ajuste requiere una fase pendiente de un objetivo pausado".into());
                }
                ajuste.validar(t)?;
                t.ajuste_proximo_intento = Some(ajuste.clone());
                t.destrabador.recursos.clear();
                t.destrabador.ajuste_en_cola = false;
            }
            if datos["plan_aprobado"] == true {
                if datos["confirmado"] != true { return Err("Confirma el inicio del plan.".into()); }
                o.autorizar_plan_inicial()?;
            }
            crate::objetivo_reinicio::migrar_fallos_pruebas(o);
            crate::objetivo_presupuesto::recalcular(o, data);
            o.desbloquear_plan_automatico();
            let automatica = o.ejecucion_automatica();
            for i in 0..o.tareas.len() {
                let t = &o.tareas[i];
                if t.checkpoint.is_some() && crate::fases_integracion::admite_reintento(o, t)
                    && !t.motivo.starts_with("BLOQUEO:") && o.permite_intento(i)
                    && t.intentos < o.politica.intentos_totales
                    && (t.intentos_agente < o.politica.intentos_por_agente || t.intento_concedido.is_some_and(|n| n > t.intentos)) {
                    let t = &mut o.tareas[i];
                    t.estado = EstadoTarea::Pendiente;
                    t.intento_aprobado = !automatica;
                    t.motivo = "En cola para continuar desde el trabajo guardado.".into();
                }
            }
            o.pausado = false;
            o.fases_verificadas_corrida = 0;
            Ok(())
        })?,
        "reanudar_fase" => store.cambiar_con_detalle(id, "reanudar_fase", detalle_ajuste, &mut |o| {
            if datos["confirmado"] != true { return Err("Confirma la reanudación de la fase".into()); }
            if o.cancelado || o.vencido || o.vencio(ahora_secs) {
                return Err("Objetivo cancelado o vencido".into());
            }
            let tid = datos["tarea"].as_str().ok_or("Falta tarea")?;
            let i = o.tareas.iter().position(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
            let t = &o.tareas[i];
            let recuperable = matches!(t.estado, EstadoTarea::Fallida | EstadoTarea::Parcial | EstadoTarea::FallidaAuditoria)
                && !t.motivo.starts_with("BLOQUEO:")
                || t.estado == EstadoTarea::EsperandoAprobacion
                    && (t.motivo.starts_with("CEREBRO_CUPOS_ESPERA:")
                        || t.motivo.starts_with("BLOQUEO: presupuesto de invocaciones agotado")
                        || t.motivo.starts_with("Corrida interrumpida")
                        || t.motivo.starts_with("Misión cancelada por el operador")
                        || t.motivo.starts_with("SILENCIO:")
                        || (t.checkpoint.is_some() && !t.motivo.starts_with("BLOQUEO:")));
            if !(recuperable || t.checkpoint.is_some() && crate::fases_integracion::admite_reintento(o, t))
                || crate::cerebro::preguntas::esperando(t) {
                return Err("Esta fase requiere revisar la causa antes de reanudar".into());
            }
            let extra_pendiente = t.intento_concedido.is_some_and(|n| n > t.intentos);
            if (!extra_pendiente && (t.intentos >= o.politica.intentos_totales || t.intento_concedido == Some(t.intentos)))
                || !o.permite_intento(i) {
                return Err("Se alcanzó el límite de intentos o de invocaciones de la fase".into());
            }
            let automatica = o.ejecucion_automatica();
            let t = &mut o.tareas[i];
            if t.checkpoint.is_none() {
                if let Some(run) = t.mision.as_ref().or_else(|| t.historial_misiones.last()) {
                    let m: ManifiestoMision = serde_json::from_value(t.entrada.variantes[t.variante].manifiesto.clone()).map_err(|e| e.to_string())?;
                    t.checkpoint = crate::fase_silencio::recuperar(data, &m, run)?;
                }
            }
            if let Some(ajuste) = &ajuste {
                ajuste.validar(t)?;
                t.ajuste_proximo_intento = Some(ajuste.clone());
                t.destrabador.recursos.clear();
                t.destrabador.ajuste_en_cola = false;
            }
            if !extra_pendiente && t.intentos_agente >= o.politica.intentos_por_agente {
                if t.variante >= o.politica.sustituciones || t.variante + 1 >= t.entrada.variantes.len() {
                    return Err("No quedan intentos de agentes autorizados para esta fase".into());
                }
                t.variante += 1;
                t.intentos_agente = 0;
            }
            t.estado = EstadoTarea::Pendiente;
            t.intento_aprobado = !automatica;
            t.motivo = if t.checkpoint.is_some() { "En cola para reanudar desde el punto de control" }
                else { "En cola para reanudar la fase" }.into();
            o.desbloquear_plan_automatico();
            o.pausado = false;
            o.fases_verificadas_corrida = 0;
            Ok(())
        })?,
        "recuperar_ultima" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let o = store.obtener(id)?;
            let tarea = o.tareas.iter().find(|t| t.entrada.id == tid).ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
            if !matches!(tarea.estado, EstadoTarea::Parcial | EstadoTarea::Fallida) {
                return Err("recuperar_ultima solo admite tareas Parcial o Fallida".into());
            }
            let checkpoint = tarea.checkpoint.as_ref().ok_or("La tarea no tiene checkpoint recuperable")?;
            let variante = tarea
                .entrada
                .variantes
                .get(tarea.variante)
                .ok_or_else(|| format!("Variante {} no disponible para la tarea '{tid}'", tarea.variante))?;
            let manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                .map_err(|e| format!("Manifiesto inválido: {e}"))?;
            let identidad = crate::autonomia::despacho::identidad_git_fase(Path::new(&manifiesto.project.repo))
                .map_err(|e| format!("No se pudo comprobar HEAD/rama; plan obsoleto: {e}"))?;
            if identidad.0 != checkpoint.base_commit {
                return Err(format!("Plan obsoleto: HEAD actual {} difiere de base_commit {}", identidad.0, checkpoint.base_commit));
            }
            if checkpoint.base_rama.as_deref().is_some_and(|rama| rama != identidad.1) {
                return Err(format!("Plan obsoleto: rama actual {} difiere de la rama del checkpoint", identidad.1));
            }
            uuid::Uuid::parse_str(&checkpoint.run_id).map_err(|_| "ID de corrida inválido en checkpoint")?;
            let resultados_dir = std::fs::canonicalize(data.join("objetivos-resultados")).map_err(|e| format!("No existe el almacén de resultados: {e}"))?;
            let resultado_path = std::fs::canonicalize(resultados_dir.join(format!("{}.json", checkpoint.run_id)))
                .map_err(|e| format!("No se pudo leer el resultado guardado: {e}"))?;
            if resultado_path.parent() != Some(resultados_dir.as_path()) { return Err("El resultado guardado está fuera del almacén".into()); }
            let bytes = std::fs::read(&resultado_path).map_err(|e| format!("No se pudo leer el resultado guardado: {e}"))?;
            let resultado: EvidenciaCorrida = serde_json::from_slice(&bytes)
                .map_err(|e| format!("Resultado guardado inválido: {e}"))?;
            if resultado.run_id != checkpoint.run_id || resultado.project_id != manifiesto.project.id || resultado.objective != manifiesto.objective {
                return Err("El resultado guardado no corresponde al checkpoint, proyecto y objetivo".into());
            }
            let mut fallos = Vec::new();
            let alcance = resultado.alcance_con_instalacion(&manifiesto.authorized_files);
            if let Some(ruta) = resultado.changed_files.iter().find(|r| !crate::generados::sin_autorizar(r, &alcance) && !crate::scope_audit::ruta_autorizada(r, &alcance)) {
                fallos.push(format!("alcance: archivo '{ruta}' fuera del alcance autorizado"));
            }
            if let Some(nombre) = tarea.entrada.prueba_aceptacion.as_deref() {
                let salida = resultado.extra.get("test_output").and_then(Value::as_str).unwrap_or_default();
                if !despacho::salida_prueba_exitosa(salida, nombre) {
                    fallos.push(format!("prueba_aceptacion: la prueba '{nombre}' no terminó con éxito o fue ignorada"));
                }
            }
            if resultado.status != "VERIFIED" || resultado.audit_verdict.as_deref() != Some("PASS") {
                fallos.push("evidencia: resultado no era VERIFIED con auditoría PASS".into());
            }
            let actuales = crate::generados::modificados(Path::new(&manifiesto.project.repo), &alcance)?;
            if actuales.iter().any(|r| !checkpoint.archivos_tocados.contains(r))
                || checkpoint.archivos_tocados.iter().any(|r| !actuales.contains(r) && !crate::generados::sin_autorizar(r, &alcance))
                || resultado.changed_files.iter().any(|r| !crate::generados::sin_autorizar(r, &alcance) && !checkpoint.archivos_tocados.contains(r)) {
                fallos.push("diff: archivos modificados no coinciden con archivos_tocados del checkpoint".into());
            }
            if fallos.is_empty() {
                store.cambiar(id, "recuperar_ultima", &mut |obj| {
                    let t = obj.tareas.iter_mut().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
                    if !matches!(t.estado, EstadoTarea::Parcial | EstadoTarea::Fallida) { return Err("El estado de la tarea cambió durante recuperación".into()); }
                    t.estado = EstadoTarea::Verificada;
                    t.checkpoint = None;
                    t.motivo = "Entrega recuperada y verificada con compuertas deterministas".into();
                    Ok(())
                })?
            } else {
                store.cambiar_con_detalle(id, "recuperar_ultima", json!({"fallos": fallos}), &mut |obj| {
                    if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                        if t.estado == EstadoTarea::Fallida { t.estado = EstadoTarea::Parcial; }
                        t.motivo = fallos.join("; ");
                    }
                    Ok(())
                })?
            }
        }
        "cancelar" => store.cambiar(id, "cancelar", &mut |o| {
            o.cancelado = true;
            o.pausado = true;
            for t in &mut o.tareas {
                if !matches!(
                    t.estado,
                    EstadoTarea::EnCurso | EstadoTarea::Verificada | EstadoTarea::Bloqueada
                ) {
                    t.estado = EstadoTarea::Descartada;
                    t.motivo = "Objetivo cancelado por el operador".into();
                }
            }
            Ok(())
        })?,
        "aprobar_tarea" => {
            if datos.get("confirmado") != Some(&Value::Bool(true)) {
                return Err("Aprobar una tarea requiere confirmación explícita del operador".into());
            }
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let origen = datos.get("origen").and_then(Value::as_str)
                .map(str::trim).filter(|s| !s.is_empty() && s.chars().count() <= 80).unwrap_or("desconocido");
            let previo = store.obtener(id)?;
            if !previo.pausado && !previo.cancelado && !previo.vencio(ahora_secs)
                && previo.fases_verificadas_corrida == 0
                && previo.tareas.iter().any(|t| t.entrada.id == tid && t.estado == EstadoTarea::Pendiente && t.intento_aprobado) {
                return serde_json::to_value(previo).map_err(|e| e.to_string());
            }
            store.cambiar_con_detalle(id, "aprobar_tarea", json!({ "origen": origen, "hora": crate::objetivos::tiempo_actual_rfc3339() }), &mut |o| {
                if o.cancelado || o.vencio(ahora_secs) {
                    return Err("Objetivo cancelado o vencido".into());
                }
                let t = o
                    .tareas
                    .iter_mut()
                    .find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                if crate::cerebro::preguntas::esperando(t) {
                    return Err("Responde la pregunta pendiente desde Cerebro antes de continuar esta tarea".into());
                }

                if t.estado == EstadoTarea::EnCurso {
                    // Pulsar dos veces mientras corre no cambia nada.
                    return Ok(());
                }
                if t.estado == EstadoTarea::Pendiente && (t.entrada.revision_manual || t.intento_aprobado) {
                    // Autorizar y despachar son el mismo gesto: también reanuda el objetivo.
                    t.intento_aprobado = true;
                    o.pausado = false;
                    o.fases_verificadas_corrida = 0;
                    return Ok(());
                }
                if !matches!(t.estado, EstadoTarea::EsperandoAprobacion | EstadoTarea::Parcial)
                    || t.intentos >= o.politica.intentos_totales {
                    return Err("La tarea no admite nuevo intento; límites alcanzados o estado no apto".into());
                }
                if t.estado == EstadoTarea::Parcial {
                    t.reanudar()?;
                    t.intento_aprobado = true;
                    o.pausado = false;
                    o.fases_verificadas_corrida = 0;
                    return Ok(());
                }
                if t.motivo.starts_with("BLOQUEO:") {
                    return Err("La tarea está bloqueada y requiere diagnóstico previo del operador".into());
                }
                if t.intentos_agente >= o.politica.intentos_por_agente {
                    if t.variante >= o.politica.sustituciones || t.variante + 1 >= t.entrada.variantes.len() {
                        return Err("No quedan más agentes autorizados para esta tarea".into());
                    }
                    t.variante += 1;
                    t.intentos_agente = 0;
                }
                t.intento_aprobado = true;
                t.estado = EstadoTarea::Pendiente;
                t.motivo = "Nuevo intento autorizado explícitamente por el operador".into();
                o.pausado = false;
                o.fases_verificadas_corrida = 0;
                Ok(())
            })?
        }
        "descartar_tarea" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let mut anterior = None;
            let descartado = store.cambiar(id, "descartar_tarea", &mut |o| {
                let t = o
                    .tareas
                    .iter_mut()
                    .find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                if !matches!(t.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion | EstadoTarea::Fallida | EstadoTarea::Parcial) {
                    return Err("Solo se puede descartar una tarea pendiente, esperando aprobación, fallida o parcial".into());
                }
                anterior = Some(t.clone());
                t.intento_aprobado = false;
                t.estado = EstadoTarea::Descartada;
                t.checkpoint = None;
                t.rama_fase = None;
                t.motivo = "Tarea descartada por el operador. Se conserva su historial y evidencia previa.".into();
                Ok(())
            })?;
            let avisos = anterior.as_ref().map_or_else(Vec::new, |t| limpiar_fase_descartada(data, t));
            if avisos.is_empty() {
                descartado
            } else {
                store.cambiar(id, "limpieza_fase_incompleta", &mut |o| {
                    o.avisos.extend(avisos.iter().map(|aviso| format!("Fase '{tid}' descartada. {aviso}")));
                    Ok(())
                })?
            }
        }
        "revisar_recuperacion" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            store.cambiar(id, "revisar_recuperacion", &mut |o| {
                let i = o
                    .tareas
                    .iter()
                    .position(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
                let t = &o.tareas[i];
                let bloqueo = t.estado == EstadoTarea::EsperandoAprobacion && t.motivo.starts_with("BLOQUEO:");
                if t.estado != EstadoTarea::Bloqueada && !bloqueo {
                    return Err("La tarea no se encuentra en estado bloqueado de recuperación".into());
                }
                if bloqueo {
                    let v = t.entrada.variantes.get(t.variante).ok_or("Variante no disponible")?;
                    let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone())
                        .map_err(|e| format!("Manifiesto inválido: {e}"))?;
                    validar_manifiesto(&m)?;
                    if !o.permite_intento(i) { return Err("El presupuesto sigue agotado".into()); }
                    if !t.entrada.depende_de.is_empty() && t.base_integrada.is_none() {
                        return Err("Confirme primero la base Git integrada de las dependencias".into());
                    }
                }
                let t = &mut o.tareas[i];
                t.estado = EstadoTarea::EsperandoAprobacion;
                t.intento_aprobado = false;
                t.motivo = "Desbloqueada manualmente por el operador tras diagnóstico de recuperación".into();
                Ok(())
            })?
        }
        "confirmar_integracion" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let base = datos.get("base_commit").and_then(Value::as_str).ok_or("Falta base_commit")?;
            if !crate::safe_git::es_sha_git(base) {
                return Err("Base commit Git inválido (debe ser un SHA-1 de 40 caracteres hexadecimales)".into());
            }
            store.cambiar(id, "confirmar_integracion", &mut |o| {
                if o.cancelado || o.vencio(ahora_secs) {
                    return Err("Objetivo cancelado o vencido".into());
                }
                if o.ejecucion_automatica() {
                    return Err("Quimera registra automáticamente la base Git de este plan".into());
                }
                let i = o
                    .tareas
                    .iter()
                    .position(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                let tarea = &o.tareas[i];
                if tarea.intentos != 0 || tarea.base_integrada.is_some() || tarea.entrada.depende_de.is_empty() {
                    return Err("Esta tarea no admite confirmación de base integrada".into());
                }
                if !matches!(tarea.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion) {
                    return Err("Solo se puede confirmar la base de una tarea pendiente o esperando aprobación".into());
                }

                let repo_opt = tarea.entrada.variantes.first()
                    .and_then(|v| v.manifiesto.pointer("/project/repo").and_then(Value::as_str));

                for dep_id in &tarea.entrada.depende_de {
                    let previa = o.tareas.iter().find(|t| &t.entrada.id == dep_id && t.estado == EstadoTarea::Verificada)
                        .ok_or_else(|| format!("Falta verificar la dependencia '{dep_id}'"))?;

                    if let Some(reversion) = &previa.candidato_reversion {
                        if let Some(repo_str) = repo_opt {
                            let repo_path = Path::new(repo_str);
                            if repo_path.is_dir() {
                                if let Ok(true) = crate::safe_git::es_ancestro(repo_path, &reversion.commit, base) {
                                    return Err("La nueva base incluye la reversión de una dependencia".into());
                                }
                            }
                        }
                    }
                }

                for (j, pendiente) in o.tareas.iter_mut().enumerate() {
                    if pendiente.intentos == 0 && pendiente.entrada.depende_de.is_empty() || j == i {
                        for variante in &mut pendiente.entrada.variantes {
                            variante.manifiesto["project"]["base_commit"] = Value::String(base.to_string());
                        }
                    }
                    if j == i {
                        pendiente.base_integrada = Some(base.to_string());
                        pendiente.estado = EstadoTarea::Pendiente;
                        pendiente.motivo = format!("Base Git integrada y autorizada por el operador: {base}");
                        pendiente.intento_aprobado = false;
                    }
                }
                o.revision_plan += 1;
                Ok(())
            })?
        }
        "preparar_reversion" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let cand = datos.get("candidato").and_then(Value::as_str).ok_or("Falta parámetro 'candidato'")?;
            if !crate::safe_git::es_sha_git(cand) {
                return Err("Candidato Git inválido (debe ser un SHA-1 de 40 caracteres hexadecimales)".into());
            }

            store.cambiar(id, "preparar_reversion", &mut |o| {
                if !o.pausado || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso || t.estado == EstadoTarea::Bloqueada) {
                    return Err("Pause el objetivo y asegúrese de que no haya ejecuciones en curso para preparar una reversión".into());
                }
                let t = o.tareas.iter_mut().find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
                if t.estado != EstadoTarea::Verificada {
                    return Err("La tarea debe estar verificada para preparar su reversión".into());
                }
                let mision_id = t.mision.as_deref().ok_or("Falta la misión verificada de la tarea")?;
                let v = t.entrada.variantes.get(t.variante).ok_or("Variante no disponible")?;
                let base = v.manifiesto.pointer("/project/base_commit").and_then(Value::as_str).ok_or("Falta base_commit en manifiesto")?;
                let repo_str = v.manifiesto.pointer("/project/repo").and_then(Value::as_str).ok_or("Falta repo en manifiesto")?;
                let repo_path = Path::new(repo_str);

                let rollback = crate::objetivo_reversion::preparar_reversion(repo_path, base, cand, mision_id)?;
                t.candidato_reversion = Some(rollback);
                t.motivo = format!("Reversión preparada con commit {cand}");
                Ok(())
            })?
        }
        "reordenar_plan" => {
            let revision = datos.get("revision").and_then(Value::as_u64).ok_or("Falta revisión")?;
            let orden = datos.get("orden").and_then(Value::as_array).ok_or("Falta orden")?;

            store.cambiar(id, "reordenar_plan", &mut |o| {
                if !o.pausado || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
                    return Err("Pause el objetivo y asegúrese de que no haya ejecuciones en curso para reordenar".into());
                }
                if o.revision_plan != revision {
                    return Err("El plan ha cambiado. Actualice la revisión antes de reordenar".into());
                }
                if orden.len() != o.tareas.len() {
                    return Err("El nuevo orden debe incluir todas las tareas existentes".into());
                }

                let mut tareas_nuevas = Vec::new();
                let mut visitados = std::collections::BTreeSet::new();

                for item in orden {
                    let tid = item.as_str().ok_or("ID de tarea inválido en orden")?;
                    let t = o.tareas.iter().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida en reordenación")?;
                    for dep in &t.entrada.depende_de {
                        if !visitados.contains(dep.as_str()) {
                            return Err(format!("La tarea '{tid}' debe ir después de su dependencia '{dep}'"));
                        }
                    }
                    if !visitados.insert(tid) {
                        return Err(format!("Tarea duplicada en reordenación: '{tid}'"));
                    }
                    let mut clon = t.clone();
                    clon.intento_aprobado = false;
                    tareas_nuevas.push(clon);
                }

                o.tareas = tareas_nuevas;
                o.revision_plan += 1;
                Ok(())
            })?
        }
        "aplicar_division" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let revision = datos.get("revision").and_then(Value::as_u64).ok_or("Falta parámetro 'revision'")?;
            let huella = datos.get("huella").and_then(Value::as_str).ok_or("Falta parámetro 'huella'")?;

            store.cambiar(id, "aplicar_division", &mut |o| {
                if !o.pausado || o.cancelado || o.vencio(ahora_secs) || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
                    return Err("Pause el objetivo y asegúrese de que no haya ejecuciones en curso para aplicar la división".into());
                }
                if o.revision_plan != revision {
                    return Err("El plan ha cambiado. Actualice la revisión y vuelva a previsualizar".into());
                }

                let indice = o.tareas.iter().position(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
                let origen = &o.tareas[indice];

                if origen.estado != EstadoTarea::Pendiente || origen.intentos != 0 || origen.base_integrada.is_some() || origen.division_aplicada {
                    return Err("Solo se pueden dividir tareas pendientes, sin intentos ni base ya integrada".into());
                }
                if origen.entrada.variantes.iter().any(|v| {
                    v.manifiesto.get("plantilla").and_then(Value::as_str).is_some()
                        || v.manifiesto.get("template").and_then(Value::as_str).is_some()
                }) {
                    return Err("Los manifiestos de plantilla se ejecutan como una sola tarea".into());
                }

                let primera_variante = origen
                    .entrada
                    .variantes
                    .first()
                    .ok_or_else(|| format!("La tarea '{tid}' no tiene variantes disponibles"))?;
                let manifiesto: ManifiestoMision = serde_json::from_value(primera_variante.manifiesto.clone())
                    .map_err(|e| format!("Manifiesto inválido en tarea '{tid}': {e}"))?;

                let rutas = crate::objetivo_division::extraer_rutas_escritura(&manifiesto);
                let grupos = datos.get("grupos").and_then(Value::as_u64).map(|n| n as usize)
                    .or_else(|| datos.get("subtareas").and_then(Value::as_array).map(|a| a.len() + 1))
                    .unwrap_or(2);

                let propuesta = crate::objetivo_division::proponer_division(
                    o.revision_plan as u32,
                    tid,
                    &manifiesto,
                    &origen.entrada.depende_de,
                    grupos,
                )?;

                let res_aplicacion = crate::objetivo_division::aplicar_division(
                    o.revision_plan as u32,
                    &propuesta,
                    huella,
                    &rutas,
                )?;

                let ultima_sub_id = propuesta.subtareas.last().map(|s| s.id.clone()).ok_or("Sin subtareas")?;

                let mut nuevas_tareas = Vec::with_capacity(propuesta.subtareas.len());
                for st in &propuesta.subtareas {
                    let mut ent = origen.entrada.clone();
                    ent.id = st.id.clone();
                    ent.criterio = st.objetivo.clone();
                    ent.depende_de = st.depende_de.clone();
                    for v in &mut ent.variantes {
                        v.manifiesto["objective"] = json!(crate::objetivo_texto::componer(&o.titulo, &st.objetivo));
                        v.manifiesto["authorized_files"] = json!(st.archivos);
                        if let Some(asigns) = v.manifiesto.get_mut("assignments").and_then(Value::as_array_mut) {
                            for a in asigns {
                                a["write_scope"] = json!(st.archivos);
                            }
                        }
                        let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone())
                            .map_err(|e| format!("Error en manifiesto de subtarea: {e}"))?;
                        validar_manifiesto(&m)?;
                    }
                    let mut t_nueva = Tarea::nueva(ent);
                    t_nueva.division_aplicada = true;
                    nuevas_tareas.push(t_nueva);
                }

                let cierre = &mut o.tareas[indice];
                cierre.entrada.depende_de = vec![ultima_sub_id];
                cierre.division_aplicada = true;
                cierre.motivo = res_aplicacion.cierre.motivo;

                o.tareas.splice(indice..indice, nuevas_tareas);
                o.revision_plan = res_aplicacion.nueva_revision_plan as u64;

                for t in &mut o.tareas {
                    t.intento_aprobado = false;
                }

                NuevoObjetivo {
                    cuenta_codex: o.cuenta_codex.clone(),
                    cuenta_claude: o.cuenta_claude.clone(),
                    cuenta_agy: o.cuenta_agy.clone(),
                    solicitud_id: o.id.clone(),
                    titulo: o.titulo.clone(),
                    politica: o.politica.clone(),
                    tareas: o.tareas.iter().map(|t| t.entrada.clone()).collect(),
                }.validar()?;

                Ok(())
            })?
        }
        "registrar_validacion_host" => {
            let mut obs_val = datos.get("observacion").ok_or("Falta 'observacion'")?.clone();
            let fecha = obs_val.as_object_mut().and_then(|obj| obj.remove("fecha"));
            let fecha_opt = match &fecha {
                Some(Value::String(f)) => Some(f.as_str()),
                Some(Value::Null) | None => None,
                _ => return Err("La fecha de observación debe ser texto".into()),
            };
            let entrada: crate::objetivo_validacion::ObservacionInput = serde_json::from_value(obs_val.clone())
                .map_err(|e| format!("Formato de observación de host inválido: {e}"))?;
            let obs_host = match fecha_opt {
                Some(f) if !f.trim().is_empty() => entrada.registrar_con_fecha(f.to_string())?,
                _ => entrada.registrar()?,
            };
            let obs_json = serde_json::to_value(&obs_host).map_err(|e| e.to_string())?;

            store.cambiar(id, "registrar_validacion_host", &mut |o| {
                if o.observaciones_host.len() >= crate::objetivo_validacion::RegistroValidacionHost::LIMITE_MAXIMO {
                    return Err("Se alcanzó el límite de 100 observaciones de host".into());
                }
                o.observaciones_host.push(obs_json.clone());
                Ok(())
            })?
        }
        _ => return Err(format!("Acción desconocida de objetivos: '{accion}'")),
    };

    serde_json::to_value(&modificado).map_err(|e| format!("Error serializando resultado: {e}"))
}

pub(crate) fn limpiar_fase_descartada(data: &Path, tarea: &Tarea) -> Vec<String> {
    let checkpoint = tarea.checkpoint.as_ref();
    let rama = tarea.rama_fase.as_deref().and_then(|r| r.strip_prefix("castor/fase/"));
    let intentos: std::collections::BTreeSet<_> = tarea.historial_misiones.iter().map(String::as_str)
        .chain(tarea.mision.as_deref())
        .chain(checkpoint.map(|c| c.run_id.as_str()))
        .chain(rama)
        .collect();
    let repo = tarea.entrada.variantes.get(tarea.variante)
        .and_then(|v| v.manifiesto.pointer("/project/repo")).and_then(Value::as_str).map(Path::new);
    intentos.into_iter().filter(|run| Uuid::parse_str(run).is_ok()).filter_map(|run| {
        let rama_fase = crate::fases_git::nombre_rama(run);
        let referencia = format!("refs/heads/{rama_fase}");
        let fase_conocida = rama == Some(run)
            || checkpoint.is_some_and(|c| c.run_id == run && c.base_rama.as_deref() == Some(referencia.as_str()));
        [
            crate::relevo_fase::borrar(data, run).err(),
            limpiar_intento_descartado(data, repo, run, &rama_fase, &referencia, fase_conocida).err(),
        ].into_iter().flatten().reduce(|a, b| format!("{a} {b}"))
            .map(|e| format!("Limpieza incompleta del intento {run}. {e}"))
    }).collect()
}

fn limpiar_intento_descartado(data: &Path, repo: Option<&Path>, run: &str, rama: &str, referencia: &str, fase_conocida: bool) -> Result<(), String> {
    use crate::{fases_git::FaseWorktree, safe_git::git_seguro};
    use std::{fs, io::ErrorKind};

    let meta = crate::scope_audit::ruta_segura(data, &format!("fases-meta/{run}.json"))?;
    let fase: Option<FaseWorktree> = match fs::read(&meta) {
        Ok(bytes) => Some(serde_json::from_slice(&bytes).map_err(|e| format!("Metadato de fase inválido: {e}"))?),
        Err(e) if e.kind() == ErrorKind::NotFound && !fase_conocida => return Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => return Err(format!("No se pudo leer el metadato de fase: {e}")),
    };
    let repo = repo.ok_or("Falta el repositorio de la fase")?.canonicalize()
        .map_err(|e| format!("No se pudo abrir el repositorio de la fase: {e}"))?;
    let ruta = crate::scope_audit::ruta_segura(data, &format!("fases-worktrees/{run}"))?;
    if fase.as_ref().is_some_and(|f| f.run_id != run || f.ruta() != ruta || f.rama != rama
        || Path::new(&f.repo).canonicalize().ok().as_ref() != Some(&repo)) {
        return Err("El metadato no coincide con el repositorio, worktree y rama del intento".into());
    }
    let ruta = data.canonicalize().map_err(|e| e.to_string())?.join("fases-worktrees").join(run);
    let ruta_txt = ruta.to_str().ok_or("La ruta del worktree no es UTF-8")?;
    if repo.starts_with(&ruta) || !crate::safe_git::es_ruta_de_git(&repo, &git_seguro(&repo, &["rev-parse", "--show-toplevel"])?) {
        return Err("El repositorio de la fase no coincide con la raíz Git esperada".into());
    }
    let lista = git_seguro(&repo, &["worktree", "list", "--porcelain", "-z"])?;
    let registro = lista.split("\0\0").enumerate()
        .find(|(_, entrada)| entrada.split('\0').next().and_then(|campo| campo.strip_prefix("worktree "))
            .is_some_and(|impresa| crate::safe_git::es_ruta_de_git(&ruta, impresa)));
    match registro {
        Some((i, entrada)) if i > 0 && entrada.split('\0').any(|campo| campo.strip_prefix("branch ") == Some(referencia)) => {
            git_seguro(&repo, &["worktree", "remove", "--force", "--", ruta_txt])
                .map_err(|e| format!("No se pudo borrar el worktree de la fase: {e}"))?;
        }
        None if !ruta.exists() => {}
        _ => return Err("La ruta no corresponde a un worktree registrado en la rama de la fase".into()),
    }
    let refs = git_seguro(&repo, &["for-each-ref", "--format=%(refname)", referencia])?;
    let borrar_rama = if refs.lines().any(|r| r == referencia) {
        git_seguro(&repo, &["branch", "-D", "--", rama]).map(|_| ())
            .map_err(|e| format!("No se pudo borrar la rama '{rama}': {e}"))
    } else {
        Ok(())
    };
    let borrar_meta = if fase.is_some() {
        fs::remove_file(meta).map_err(|e| format!("No se pudo borrar el metadato del checkpoint: {e}"))
    } else {
        Ok(())
    };
    let errores: Vec<_> = borrar_rama.err().into_iter().chain(borrar_meta.err()).collect();
    if errores.is_empty() { Ok(()) } else { Err(errores.join(". ")) }
}

#[cfg(test)]
#[path = "mutaciones_tests.rs"]
mod tests;
