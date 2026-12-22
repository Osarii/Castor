use super::*;
use crate::{objetivos_store::ObjetivosStore, registro_fallos::{Incidente, Evento, Subcausa}, runner::EjecutorMision, misiones_activas::MisionesActivas};
use serde_json::{json, Value};

fn repetida(incidentes: &[Incidente], rondas: usize) -> Option<&Incidente> {
    let mut reparaciones: Vec<&Incidente> = Vec::new();
    for i in incidentes.iter().filter(|i| i.evento == Evento::Reparacion && (i.motivo_crudo.starts_with("AUDITOR_REPAIR:") || i.motivo_crudo.contains("ARRANQUE_FALLIDO"))) {
        if i.ronda.is_some() && reparaciones.last().is_some_and(|anterior| anterior.ronda == i.ronda) { continue; }
        reparaciones.push(i);
    }
    let ultimas = reparaciones.get(reparaciones.len().checked_sub(rondas.max(1))?..)?;
    let ultima = *ultimas.last()?;
    let rutas = |i: &Incidente| i.motivo_crudo.split("; ").filter_map(|h| {
        let (_, segmento) = h.split_once("] ")?;
        let (ruta, _) = segmento.split_once(": ")?;
        ruta_relativa_valida(ruta).then(|| ruta.to_owned())
    }).collect::<Vec<_>>();
    let archivos = rutas(ultima);
    (ultima.motivo_crudo.split_once("ARRANQUE_FALLIDO").is_some_and(|(_, causa)|
        ultimas.iter().all(|i| i.motivo_crudo.split_once("ARRANQUE_FALLIDO").is_some_and(|(_, otra)| otra == causa)))
        || archivos.iter().any(|a| ultimas.iter().all(|i| rutas(i).contains(a))))
        .then_some(ultima)
}

fn fallo_real(i: &Incidente) -> bool {
    !matches!(i.subcausa, Subcausa::CanceladaPorOperador | Subcausa::MotivoVacio | Subcausa::Cuota)
        && i.evento != Evento::Descarte
        && !["Límite de fases por corrida", "Pendiente de autorización", "Requiere aprobación", "Misión verificada", "Aprobación del operador", "Pendiente de despacho", "Intentos del agente agotados", "Misión cancelada por el operador"].iter().any(|p| i.motivo_crudo.starts_with(p))
}

fn clave(i: &Incidente) -> String {
    format!("{}:{}:{:?}:{}", i.mision.as_deref().unwrap_or(""), i.intento, i.evento, i.motivo_crudo)
}

fn archivos(repo: &Path, dir: &Path, lista: &mut Vec<String>) -> Result<(), String> {
    for entrada in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let tipo = entrada.file_type().map_err(|e| e.to_string())?;
        let ruta = entrada.path();
        let relativa = ruta.strip_prefix(repo).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
        if relativa.split('/').any(|p| matches!(p, ".git" | "node_modules" | "target")) { continue; }
        if tipo.is_dir() { archivos(repo, &ruta, lista)?; }
        else if tipo.is_file() { lista.push(relativa); }
    }
    Ok(())
}

fn contexto(data: &Path, o: &Objetivo, i: usize, m: &ManifiestoMision, incidente: &Incidente, repo: &Path) -> Result<Value, String> {
    use std::io::Read;
    let t = &o.tareas[i];
    let mut lista = Vec::new();
    archivos(repo, repo, &mut lista)?;
    lista.sort();
    let numero = t.entrada.id.strip_prefix("fase-").and_then(|n| n.parse::<usize>().ok()).unwrap_or(i + 1);
    let mut documentos = serde_json::Map::new();
    for ruta in [format!("docs/bloqueos/f{numero}.md"), format!("docs/decisiones/f{numero}.md"), "package.json".into(), "quimera.arranque.json".into()] {
        if let Ok(abs) = ruta_segura(repo, &ruta) {
            if abs.is_file() {
                let mut bytes = Vec::new();
                fs::File::open(abs).map_err(|e| e.to_string())?.take(128 * 1024).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
                documentos.insert(ruta, json!(String::from_utf8_lossy(&bytes)));
            }
        }
    }
    let ev = incidente.mision.as_deref().and_then(|run| crate::evidence::leer_evidencia(data, run).ok().or_else(|| crate::objetivo_resultado::leer_evidencia(data, run).ok().flatten()));
    let mut entrada = json!({
        "incidente": incidente, "motivo_crudo": t.motivo,
        "hallazgos": ev.as_ref().map(|e| &e.extra["audit_findings"]),
        "criterio": t.entrada.criterio, "objetivo": m.objective,
        "plan_fase": m.datos_proyecto.as_ref().and_then(|d| d.get("plan_fase")),
        "authorized_files": m.authorized_files, "comando_pruebas": m.project.test_command,
        "prueba_aceptacion": t.entrada.prueba_aceptacion, "documentos": documentos, "archivos": lista,
        "ajuste_anterior": t.ajuste_proximo_intento.as_ref().map(|a| &a.texto).or(t.destrabador.ajuste_anterior.as_ref())
    });
    crate::secretos::redactar_json(&mut entrada);
    Ok(entrada)
}

/// Invocado por el despacho, después del registro. Los dobles no activan el rol por defecto.
pub fn procesar(store: &mut dyn ObjetivosStore, ejecutor: &dyn EjecutorMision, data: &Path,
    misiones: &MisionesActivas, id: &str) -> Result<bool, String> {
    let mut cambio = false;
    let o = store.obtener(id)?;
    if !o.politica.destrabador.activado || !ejecutor.destrabador_disponible() || o.cancelado || o.vencido { return Ok(false); }
    for i in 0..o.tareas.len() {
        let o = store.obtener(id)?;
        let t = &o.tareas[i];
        if !o.politica.destrabador.activado || o.cancelado || o.vencido { break; }
        if !matches!(t.estado, EstadoTarea::EnCurso | EstadoTarea::EsperandoAprobacion | EstadoTarea::Bloqueada | EstadoTarea::AuditoriaIncompleta | EstadoTarea::FallidaAuditoria | EstadoTarea::Fallida | EstadoTarea::Parcial) { continue; }
        let Some(v) = t.entrada.variantes.get(t.variante) else { continue };
        let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone()).map_err(|e| e.to_string())?;
        let run = t.mision.as_deref().or(t.checkpoint.as_ref().map(|c| c.run_id.as_str()));
        let incidentes = crate::registro_fallos::de_mision(data, &m.project.id, &t.entrada.id, run);
        let actividad_sin_run = format!("{}-{}", id, t.entrada.id);
        let actividad = run.unwrap_or(&actividad_sin_run);
        let repeticion = repetida(&incidentes, o.politica.destrabador.rondas);
        if t.estado == EstadoTarea::EnCurso {
            if repeticion.is_some() && t.destrabador.incidentes.len() >= o.politica.destrabador.max_intervenciones as usize
                && t.destrabador.aviso != "Se agotaron las intervenciones del destrabador." {
                let mut historial = t.destrabador.clone();
                historial.aviso = "Se agotaron las intervenciones del destrabador.".into();
                guardar(store, id, i, t, &historial)?;
            }
            if let Some(run) = run.filter(|_| repeticion.is_some() && t.destrabador.cancelando.is_none()
                && t.destrabador.incidentes.len() < o.politica.destrabador.max_intervenciones as usize) {
                store.cambiar(id, "destrabador_detener", &mut |actual| {
                    if actual.tareas.get(i) != Some(t) { return Err("La fase cambió".into()); }
                    actual.tareas[i].destrabador.cancelando = Some(run.into());
                    Ok(())
                })?;
                if !crate::despacho_real::cancelar_fase_activa(misiones, data, id, &t.entrada.id)
                    .is_ok_and(|v| v["cancelada"] == true) {
                    store.cambiar(id, "destrabador_detencion_no_confirmada", &mut |actual| {
                        actual.tareas[i].destrabador.cancelando = None;
                        Ok(())
                    })?;
                }
            }
            continue;
        }
        let incidente = if run.is_some() && t.destrabador.cancelando.as_deref() == run {
            repeticion
        } else if matches!(t.estado, EstadoTarea::EsperandoAprobacion | EstadoTarea::Bloqueada | EstadoTarea::AuditoriaIncompleta) {
            incidentes.iter().rev().find(|i| i.motivo_crudo == crate::registro_fallos::recortar(&crate::secretos::redactar(&t.motivo), 2000) && fallo_real(i))
        } else if matches!(t.estado, EstadoTarea::FallidaAuditoria | EstadoTarea::Fallida | EstadoTarea::Parcial) {
            repeticion
        } else { None };
        let Some(incidente) = incidente else { continue };
        let clave = clave(incidente);
        if t.destrabador.incidentes.contains(&clave) || (t.destrabador.aviso == "Se agotaron las intervenciones del destrabador." && t.destrabador.incidentes.len() >= o.politica.destrabador.max_intervenciones as usize) { continue; }
        let mut historial = t.destrabador.clone();
        historial.cancelando = None;
        historial.recursos.clear();
        historial.acciones.clear();
        historial.aplicadas = false;
        historial.ajuste_en_cola = false;
        historial.aviso.clear();
        let etapa = crate::actividad_corrida::EtapaActividad::iniciar(data, actividad, "destrabador", None);
        if historial.incidentes.len() >= o.politica.destrabador.max_intervenciones as usize {
            historial.aviso = "Se agotaron las intervenciones del destrabador.".into();
        } else {
            // Reservar la intervención antes de invocar al proveedor: un reinicio no la repite.
            historial.incidentes.push(clave);
            historial.diagnostico = incidente.motivo_crudo.clone();
            guardar(store, id, i, t, &historial)?;
            let mut reclamada = t.clone();
            reclamada.destrabador = historial.clone();
            let fase = crate::fases_git::listar_fases(data).into_iter().find(|f| Some(f.run_id.as_str()) == run && f.repo == m.project.repo);
            let repo = fase.as_ref().map(|f| f.ruta()).filter(|p| p.is_dir()).unwrap_or(Path::new(&m.project.repo));
            let propuesta = contexto(data, &o, i, &m, incidente, repo)
                .and_then(|entrada| ejecutor.diagnosticar_bloqueo(&m, &o.politica.destrabador, &entrada, actividad, &t.cuentas_intento));
            let resultado = propuesta.and_then(|p| {
                let mut valor = serde_json::to_value(p).map_err(|e| e.to_string())?;
                crate::secretos::redactar_json(&mut valor);
                let p: Propuesta = serde_json::from_value(valor).map_err(|e| e.to_string())?;
                historial.diagnostico = crate::registro_fallos::recortar(&crate::secretos::redactar(&p.diagnostico), 2000);
                historial.aviso = crate::registro_fallos::recortar(&crate::secretos::redactar(&p.aviso_persona), 2000);
                let motor = crate::arranque_proyecto::fallo_arranque_motor(&incidente.motivo_crudo)
                    || incidente.motivo_crudo.contains("AUDIT_DIFF_TRUNCADO")
                    || incidente.evidencia.codigo_salida == Some(69) || incidente.motivo_crudo.to_lowercase().contains("xcode") || incidente.clasificacion == crate::registro_fallos::Culpa::Motor
                    && !matches!(incidente.subcausa, Subcausa::CriterioImposiblePorAlcance | Subcausa::ReparacionSinSalida);
                if p.culpa != Culpa::Proyecto || motor || incidente.clasificacion == crate::registro_fallos::Culpa::Entorno {
                    if historial.aviso.is_empty() { historial.aviso = historial.diagnostico.clone(); }
                    return Ok(false);
                }
                let actual = store.obtener(id)?;
                if actual.tareas.get(i) != Some(&reclamada)
                    || actual.politica.destrabador != o.politica.destrabador || actual.cancelado || actual.vencido {
                    return Err("La fase cambió mientras se diagnosticaba".into());
                }
                let plan = p.validar(&actual, i, &m, repo)?;
                historial.acciones = p.acciones.clone();
                if let Some(ajuste) = plan.ajuste {
                    historial.recursos = plan.recursos;
                    historial.aplicadas = true;
                    historial.ajuste_en_cola = true;
                    crate::fases_integracion::reintentar_destrabador(store, data, id, &t.entrada.id, ajuste, historial.clone(), &actual)?;
                    return Ok(true);
                }
                if plan.reauditar {
                    crate::autonomia::reauditar_destrabador(data, id, &t.entrada.id)?;
                    let actual = store.obtener(id)?;
                    historial.aplicadas = actual.tareas[i].estado == EstadoTarea::Verificada;
                    if !historial.aplicadas {
                        historial.aviso = format!("La nueva auditoría no resolvió el bloqueo. {}", actual.tareas[i].motivo);
                    }
                    return Ok(historial.aplicadas);
                }
                if historial.aviso.is_empty() { historial.aviso = historial.diagnostico.clone(); }
                Ok(false)
            });
            match resultado {
                Ok(aplicada) => { cambio |= aplicada; }
                Err(e) => {
                    historial.aplicadas = false;
                    historial.ajuste_en_cola = false;
                    historial.recursos.clear();
                    historial.acciones.clear();
                    historial.aviso = format!("Destrabador: {}", crate::secretos::redactar(&e));
                }
            }
        }
        if !historial.aplicadas || historial.recursos.is_empty() {
            let actual = store.obtener(id)?;
            if let Some(tarea) = actual.tareas.get(i).filter(|tarea| tarea.entrada.id == t.entrada.id) {
                if tarea.destrabador.incidentes == historial.incidentes || tarea == t {
                    guardar(store, id, i, tarea, &historial)?;
                }
            }
        }
        etapa.registrar_fin_con_causa("Destrabador", !historial.aplicadas,
            Some(&format!("{}\n{}\n{}", historial.diagnostico, historial.aviso, if historial.aplicadas { serde_json::to_string(&historial.acciones).unwrap_or_default() } else { String::new() })));
    }
    Ok(cambio)
}

fn guardar(store: &mut dyn ObjetivosStore, id: &str, i: usize, t: &crate::objetivos::Tarea, historial: &Historial) -> Result<(), String> {
    store.cambiar_con_detalle(id, "destrabador", json!({"fase": t.entrada.id, "diagnostico": historial.diagnostico, "aviso": historial.aviso}), &mut |actual| {
        if actual.tareas.get(i) != Some(t) { return Err("La fase cambió".into()); }
        actual.tareas[i].destrabador = historial.clone();
        if !historial.aviso.is_empty() {
            let aviso = format!("Fase {}: {}. {}", t.entrada.id, historial.diagnostico, historial.aviso);
            if !actual.avisos.contains(&aviso) { actual.avisos.push(aviso); }
        }
        Ok(())
    }).map(|_| ())
}
