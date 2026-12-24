//! Despacho concurrente: varias fases independientes del mismo objetivo corren a la vez,
//! cada una en su rama `castor/fase/<run_id>` y su worktree. Solo el hilo que llama toca el
//! almacén; los hilos de fase ejecutan al agente y devuelven su evidencia por un canal.
use super::intento::{aplicar_resultado, completar_evidencia, es_exito, evidencia_fallida, registrar_intento, ResultadoFase};
use super::*;
use crate::fases_git::FaseWorktree;
use crate::misiones_activas::ReservaMision;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

type Identidad = Result<(String, String), String>;

struct Vuelo<'a> {
    run_id: String,
    tarea_id: String,
    manifiesto: ManifiestoMision,
    fase: FaseWorktree,
    reserva: ReservaMision<'a>,
    identidad: Identidad,
    _prestamo: crate::secretos::Prestamo,
}

struct Terminado {
    run_id: String,
    evidencia: EvidenciaCorrida,
}

enum Lanzamiento {
    Lanzada,
    Saltada,
    SinPlaza,
}

/// Fases que este objetivo puede ejecutar a la vez. El modo supervisado pausa tras cada tarea,
/// así que siempre es 1.
pub(super) fn limite_efectivo(o: &Objetivo, misiones: &MisionesActivas) -> usize {
    if o.politica.modo == Modo::Supervisado {
        return 1;
    }
    let tope = if cfg!(test) { misiones.limite() } else { 4 };
    usize::from(o.politica.concurrencia_maxima_fases).max(1).min(tope).min(misiones.limite())
}

fn bloquear(store: &mut dyn ObjetivosStore, objetivo: &str, tid: &str, evento: &str, motivo: String) -> Result<(), String> {
    store.cambiar(objetivo, evento, &mut |obj| {
        if obj.pausado || obj.cancelado || obj.vencido { return Ok(()); }
        if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid && t.estado == EstadoTarea::Pendiente) {
            t.estado = EstadoTarea::EsperandoAprobacion;
            t.motivo = motivo.clone();
            if t.destrabador.ajuste_en_cola {
                t.destrabador.aplicadas = false;
                t.destrabador.ajuste_en_cola = false;
                t.destrabador.aviso = motivo.clone();
                let aviso = format!("Fase {tid}: {motivo}");
                if !obj.avisos.contains(&aviso) { obj.avisos.push(aviso); }
            }
        }
        Ok(())
    })?;
    Ok(())
}

fn ahora() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs()
}

/// Despacha fases independientes hasta el límite configurado y espera a que todas terminen.
/// Devuelve si se lanzó alguna.
pub(super) fn paso_concurrente(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
    objetivo_id: &str,
) -> Result<bool, String> {
    let o = store.obtener(objetivo_id)?;
    if o.ejecucion_automatica() && !o.pausado
        && o.tareas.iter().any(|t| t.entrada.revision_manual || Objetivo::espera_inicio_legado(t)) {
        store.cambiar(objetivo_id, "plan_automatico", &mut |o| {
            if !o.pausado && !o.cancelado && !o.vencido { o.desbloquear_plan_automatico(); }
            Ok(())
        })?;
    }
    let (tx, rx) = mpsc::channel::<Terminado>();
    let mut en_vuelo: Vec<Vuelo> = Vec::new();
    let mut lanzadas = false;
    let mut error: Option<String> = None;

    std::thread::scope(|s| {
        let mut revisar = true;
        let mut version_vista = crate::objetivos_store::version_cambios();
        let mut ultima_revision = std::time::Instant::now();
        loop {
            if error.is_none() && revisar {
                if let Err(e) = crate::destrabador::procesar(store, ejecutor, data_dir, misiones, objetivo_id) {
                    // Es una ayuda opcional: su tropiezo no detiene las fases ni deja sin guardar las que corren.
                    eprintln!("Destrabador: {e}");
                }
                version_vista = crate::objetivos_store::version_cambios();
                ultima_revision = std::time::Instant::now();
                revisar = false;
                if let Err(e) = store.obtener(objetivo_id)
                    .and_then(|o| if o.vencio(ahora()) { Ok(()) } else {
                        crate::fases_integracion::integrar_pendientes(store, data_dir, &o)
                    })
                    .and_then(|()| llenar(s, store, ejecutor, data_dir, misiones, objetivo_id, &tx, &mut en_vuelo, &mut lanzadas)) {
                    error = Some(e);
                }
            }
            if en_vuelo.is_empty() {
                break;
            }
            match rx.recv_timeout(Duration::from_millis(500)) {
                Ok(terminado) => {
                    let Some(pos) = en_vuelo.iter().position(|v| v.run_id == terminado.run_id) else { continue };
                    let vuelo = en_vuelo.swap_remove(pos);
                    if let Err(e) = finalizar(store, data_dir, objetivo_id, vuelo, terminado.evidencia) {
                        error.get_or_insert(e);
                    }
                    revisar = true;
                }
                Err(RecvTimeoutError::Timeout) => {
                    if crate::objetivos_store::version_cambios() != version_vista
                        || ultima_revision.elapsed() >= Duration::from_secs(1)
                    {
                        revisar = true;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    match error {
        Some(e) => Err(e),
        None => Ok(lanzadas),
    }
}

#[allow(clippy::too_many_arguments)]
fn llenar<'scope, 'env, 'a>(
    s: &'scope std::thread::Scope<'scope, 'env>,
    store: &mut dyn ObjetivosStore,
    ejecutor: &'env dyn EjecutorMision,
    data_dir: &'env Path,
    misiones: &'a MisionesActivas,
    objetivo_id: &str,
    tx: &Sender<Terminado>,
    en_vuelo: &mut Vec<Vuelo<'a>>,
    lanzadas: &mut bool,
) -> Result<(), String> {
    loop {
        let o = store.obtener(objetivo_id)?;
        if o.tareas.iter().filter(|t| t.estado == EstadoTarea::EnCurso).count() >= limite_efectivo(&o, misiones)
            || o.pausado || o.cancelado || o.vencido {
            return Ok(());
        }
        if o.vencio(ahora()) {
            store.cambiar(objetivo_id, "plazo_vencido", &mut |obj| { obj.vencido = true; obj.pausado = true; Ok(()) })?;
            return Ok(());
        }
        if o.tareas.iter().any(|t| t.estado == EstadoTarea::Bloqueada) {
            return Ok(());
        }
        let ocupados = proyectos_ocupados_por_otros(store, objetivo_id)?;
        let mut lanzada_en_vuelta = false;
        for i in 0..o.tareas.len() {
            if !o.lista(i) || !o.en_horario(ahora()) || !crate::fase_concurrencia::elegible_concurrente(&o, i) {
                continue;
            }
            let t = &o.tareas[i];
            let Some(pid) = t.entrada.variantes.get(t.variante)
                .and_then(|v| v.manifiesto.pointer("/project/id")).and_then(Value::as_str) else { continue };
            if ocupados.contains(pid) {
                continue;
            }
            if !o.permite_intento(i) {
                if !o.presupuesto_agotado() { return Ok(()); }
                super::despacho::fallar_por_presupuesto(store, objetivo_id, &t.entrada.id)?;
                lanzada_en_vuelta = true;
                break;
            }
            if !t.entrada.depende_de.is_empty() && t.base_integrada.is_none() {
                if o.ejecucion_automatica() {
                    if let Err(e) = completar_base_integrada(store, &o, i) {
                        bloquear(store, objetivo_id, &t.entrada.id, "integracion_pendiente", format!("BLOQUEO: {e}"))?;
                    }
                    lanzada_en_vuelta = true;
                    break;
                }
                bloquear(store, objetivo_id, &t.entrada.id, "integracion_pendiente",
                    "BLOQUEO: integre la rama de la dependencia con confirmar_integracion antes de ejecutar esta fase".into())?;
                lanzada_en_vuelta = true;
                break;
            }
            match lanzar(s, store, ejecutor, data_dir, misiones, &o, i, tx, en_vuelo)? {
                Lanzamiento::Lanzada => { *lanzadas = true; lanzada_en_vuelta = true; break; }
                Lanzamiento::Saltada => { lanzada_en_vuelta = true; break; }
                Lanzamiento::SinPlaza => return Ok(()),
            }
        }
        if !lanzada_en_vuelta {
            return Ok(());
        }
    }
}

// Algunos planes guardaron el commit de integración sin registrar la base de cada dependiente.
fn completar_base_integrada(store: &mut dyn ObjetivosStore, o: &Objetivo, i: usize) -> Result<(), String> {
    let t = &o.tareas[i];
    if t.checkpoint.is_some() { return Err("La fase conserva trabajo sobre otra base Git".into()); }
    let repo = t.entrada.variantes.get(t.variante).and_then(|v| v.manifiesto.pointer("/project/repo"))
        .and_then(Value::as_str).ok_or("Falta el repositorio de la fase")?;
    let ruta = Path::new(repo);
    let base = crate::safe_git::head_sha(ruta)?;
    for previa in o.tareas.iter().filter(|p| t.entrada.depende_de.contains(&p.entrada.id)) {
        let integrada = previa.integrada_en.as_deref()
            .ok_or_else(|| format!("Falta el registro de integración de '{}'", previa.entrada.id))?;
        if !conserva_integracion(ruta, previa, integrada, &base, &base)? {
            return Err(format!("La rama actual no conserva la integración de '{}'", previa.entrada.id));
        }
    }
    let mut variantes = t.entrada.variantes.clone();
    for v in &mut variantes {
        if v.manifiesto.pointer("/project/repo").and_then(Value::as_str) != Some(repo) {
            return Err("Las variantes de la fase no comparten repositorio".into());
        }
        v.manifiesto["project"]["base_commit"] = json!(base);
        validar_manifiesto(&serde_json::from_value(v.manifiesto.clone()).map_err(|e| e.to_string())?)?;
    }
    store.cambiar(&o.id, "base_integracion_automatica", &mut |actual| {
        if actual.revision_plan != o.revision_plan || !actual.lista(i) || actual.tareas.get(i) != Some(t) {
            return Ok(());
        }
        actual.tareas[i].base_integrada = Some(base.clone());
        actual.tareas[i].entrada.variantes = variantes.clone();
        actual.revision_plan += 1;
        Ok(())
    })?;
    Ok(())
}

/// La base contiene lo que integró la fase previa y el proyecto no lo revirtió después.
fn conserva_integracion(repo: &Path, previa: &Tarea, integrada: &str, base: &str, actual: &str) -> Result<bool, String> {
    Ok(crate::safe_git::es_ancestro(repo, integrada, base)?
        && !previa.candidato_reversion.as_ref().is_some_and(|r| {
            crate::safe_git::es_ancestro(repo, &r.commit, actual).unwrap_or(true)
        }))
}

/// Con el proyecto por delante, lo guardado solo sirve si sus dependencias siguen siendo las de su base.
fn exigir_dependencias_del_checkpoint(o: &Objetivo, i: usize, repo: &Path, base: &str) -> Result<(), String> {
    if !crate::fase_silencio::exigir_base_vigente(repo, base)? { return Ok(()); }
    let actual = crate::safe_git::head_sha(repo)?;
    for previa in o.tareas.iter().filter(|p| o.tareas[i].entrada.depende_de.contains(&p.entrada.id)) {
        let Some(integrada) = previa.integrada_en.as_deref() else { continue };
        if !conserva_integracion(repo, previa, integrada, base, &actual)? {
            return Err(format!("La integración de '{}' cambió después de guardar este trabajo, que sigue disponible", previa.entrada.id));
        }
    }
    Ok(())
}

/// Proyectos con tareas en curso en OTROS objetivos: allí no se conocen los alcances, así que no se comparten.
fn proyectos_ocupados_por_otros(store: &dyn ObjetivosStore, objetivo_id: &str) -> Result<std::collections::BTreeSet<String>, String> {
    let mut ocupados = std::collections::BTreeSet::new();
    for otro in store.listar()?.into_iter().filter(|x| x.id != objetivo_id) {
        for t in otro.tareas.iter().filter(|t| t.estado == EstadoTarea::EnCurso) {
            if let Some(pid) = t.entrada.variantes.get(t.variante).and_then(|v| v.manifiesto.pointer("/project/id")).and_then(Value::as_str) {
                ocupados.insert(pid.to_string());
            }
        }
    }
    Ok(ocupados)
}

#[allow(clippy::too_many_arguments)]
fn lanzar<'scope, 'env, 'a>(
    s: &'scope std::thread::Scope<'scope, 'env>,
    store: &mut dyn ObjetivosStore,
    ejecutor: &'env dyn EjecutorMision,
    data_dir: &'env Path,
    misiones: &'a MisionesActivas,
    o: &Objetivo,
    i: usize,
    tx: &Sender<Terminado>,
    en_vuelo: &mut Vec<Vuelo<'a>>,
) -> Result<Lanzamiento, String> {
    let tarea = &o.tareas[i];
    let leido = tarea.entrada.variantes.get(tarea.variante)
        .ok_or_else(|| format!("no existe la variante {}", tarea.variante))
        .and_then(|v| {
            let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone()).map_err(|e| e.to_string())?;
            validar_manifiesto(&m)?;
            Ok((v, m))
        });
    let (variante, manifiesto) = match leido {
        Ok(leido) => leido,
        Err(e) => {
            bloquear(store, &o.id, &tarea.entrada.id, "manifiesto_invalido", format!("BLOQUEO: el plan guardado de esta fase no es válido: {e}"))?;
            return Ok(Lanzamiento::Saltada);
        }
    };
    let run_id = Uuid::new_v4().to_string();

    let reserva = match misiones.reservar_fase(&manifiesto.project.id, &run_id) {
        Ok(r) => r,
        Err(_) => return Ok(Lanzamiento::SinPlaza),
    };
    let copia = crate::actividad_corrida::EtapaActividad::iniciar(data_dir, &run_id, "copia", None);
    let recuperado = if tarea.checkpoint.is_none() {
        tarea.mision.as_deref().map(|run| crate::fase_silencio::recuperar(data_dir, &manifiesto, run)).transpose().map(Option::flatten)
    } else { Ok(None) };
    let checkpoint = tarea.checkpoint.as_ref().or(recuperado.as_ref().ok().and_then(Option::as_ref));
    let retomada = match recuperado.as_ref().map_err(Clone::clone).and_then(|_| {
        checkpoint.map(|c| {
            exigir_dependencias_del_checkpoint(o, i, Path::new(&manifiesto.project.repo), &c.base_commit)?;
            crate::fase_silencio::retomar(data_dir, &manifiesto, c, &run_id)
        }).transpose()
    }) {
        Ok(fase) => fase,
        Err(e) => {
            bloquear(store, &o.id, &tarea.entrada.id, "checkpoint_no_disponible", format!("BLOQUEO: no se pudo continuar desde el trabajo guardado: {e}. Puedes elegir «Empezar de cero»."))?;
            return Ok(Lanzamiento::Saltada);
        }
    };
    let checkpoint_retomado = retomada.as_ref().and(checkpoint);
    #[cfg(test)]
    let antes = std::time::Instant::now();
    let fase = match retomada.map(Ok).unwrap_or_else(|| FaseWorktree::crear(data_dir, Path::new(&manifiesto.project.repo), &run_id, &manifiesto.project.base_commit)) {
        Ok(f) => f,
        Err(e) => {
            bloquear(store, &o.id, &tarea.entrada.id, "fase_sin_worktree", format!("BLOQUEO: no se pudo crear el worktree de la fase: {e}"))?;
            return Ok(Lanzamiento::Saltada);
        }
    };
    #[cfg(test)]
    crate::banco_escala::SUMA_WORKTREES_US.fetch_add(antes.elapsed().as_micros() as u64, std::sync::atomic::Ordering::Relaxed);
    let mut manifiesto_ajustado = manifiesto.clone();
    if let Some(ajuste) = &tarea.ajuste_proximo_intento {
        let preparar = (|| {
            ajuste.preparar(&mut manifiesto_ajustado)?;
            if checkpoint_retomado.is_some() && manifiesto.authorized_files != manifiesto_ajustado.authorized_files {
                crate::fase_silencio::verificar_cambio_alcance(data_dir, &fase, &manifiesto, &manifiesto_ajustado)?;
            }
            Ok::<_, String>(())
        })();
        if let Err(e) = preparar {
            crate::fase_silencio::devolver(data_dir, &fase, checkpoint_retomado)?;
            bloquear(store, &o.id, &tarea.entrada.id, "checkpoint_no_disponible",
                format!("BLOQUEO: no se pudo aplicar el ajuste al trabajo guardado: {e}"))?;
            return Ok(Lanzamiento::Saltada);
        }
    }
    let mut prompt_relevo = None;
    if let Some(relevo) = crate::relevo_fase::Relevo::entre_intentos(data_dir, tarea, checkpoint) {
        prompt_relevo = relevo.para_prompt();
        if prompt_relevo.is_some() {
            if let Err(e) = relevo.guardar(data_dir, &run_id) {
                crate::fase_silencio::devolver(data_dir, &fase, checkpoint_retomado)?;
                bloquear(store, &o.id, &tarea.entrada.id, "relevo_no_disponible",
                    format!("BLOQUEO: no se pudo guardar el relevo antes de iniciar: {e}"))?;
                return Ok(Lanzamiento::Saltada);
            }
        }
    }

    let recursos = match crate::destrabador::copiar_recursos(fase.ruta(), &tarea.destrabador.recursos,
        &manifiesto_ajustado.authorized_files, o.politica.destrabador.max_bytes) {
        Ok(rutas) => rutas,
        Err(e) => {
            crate::fase_silencio::devolver(data_dir, &fase, checkpoint_retomado)?;
            bloquear(store, &o.id, &tarea.entrada.id, "recurso_destrabador", format!("BLOQUEO: Destrabador: {e}"))?;
            return Ok(Lanzamiento::Saltada);
        }
    };
    let mut turno = match registrar_intento(store, &o.id, i, &run_id, &variante.agente, ahora(), &manifiesto_ajustado, Some(&fase)) {
        Ok(turno) => turno,
        Err(e) => {
            crate::destrabador::borrar_recursos(&recursos);
            let _ = crate::relevo_fase::borrar(data_dir, &run_id);
            crate::fase_silencio::devolver(data_dir, &fase, checkpoint_retomado)?;
            return if e.contains("cambió antes del despacho") { Ok(Lanzamiento::SinPlaza) } else { Err(e) };
        }
    };
    turno.fallo_pruebas_anterior = super::intento::contexto_pruebas(data_dir, tarea, &manifiesto);
    turno.notas.extend(super::intento::pista_comando_negado(data_dir, tarea, &manifiesto));
    turno.relevo_anterior = prompt_relevo;
    turno.secretos = crate::secretos::tomar(&o.id, &tarea.entrada.id, &run_id);
    let prestamo = crate::secretos::Prestamo::de(&run_id);

    let mut manifiesto_fase = manifiesto_ajustado.clone();
    manifiesto_fase.turno = turno;
    manifiesto_fase.project.repo = fase.ruta.clone();
    let identidad = super::despacho::identidad_git_fase(fase.ruta());
    let archivos_antes = crate::safe_git::archivos_modificados(fase.ruta());
    copia.registrar_fin("Copia de trabajo preparada", false);
    drop(copia);
    let cuentas = crate::fase_concurrencia::cuenta_para_tarea(o, i);
    let prueba = tarea.entrada.prueba_aceptacion.clone();
    let cancelar = reserva.cancelar.clone();
    let tx = tx.clone();
    let hilo_run = run_id.clone();
    let hilo_identidad = identidad.clone();
    let ruta = fase.ruta.clone();

    let lanzado = std::thread::Builder::new().name("quimera-fase".into()).spawn_scoped(s, move || {
        crate::relevo_fase::preparar_sesion(Path::new(&ruta));
        let cuentas_ref = [cuentas[0].as_deref(), cuentas[1].as_deref(), cuentas[2].as_deref()];
        let ejecucion = catch_unwind(AssertUnwindSafe(|| {
            ejecutor.ejecutar_manifiesto_con_cuenta(&manifiesto_fase, &hilo_run, &cancelar, cuentas_ref, data_dir)
        }));
        let mut evidencia = match ejecucion {
            Ok(r) => r.unwrap_or_else(|err| evidencia_fallida(&hilo_run, &manifiesto_fase, err)),
            Err(_) => evidencia_fallida(&hilo_run, &manifiesto_fase, "FASE_PANIC: el ejecutor de la fase terminó con un pánico".into()),
        };
        completar_evidencia(&mut evidencia, Path::new(&ruta), archivos_antes, &hilo_identidad, prueba.as_deref());
        let alcance = evidencia.alcance_con_instalacion(&manifiesto_fase.authorized_files);
        crate::generados::limpiar_evidencia(&mut evidencia, Path::new(&ruta), &alcance);
        if cancelar.load(std::sync::atomic::Ordering::SeqCst) && evidencia.status == "VERIFIED" {
            evidencia.status = "CANCELLED".into();
            evidencia.reason = Some("RUN_CANCELLED".into());
        }
        if evidencia.status != "VERIFIED" {
            let _ = super::intento::completar_candidato(&mut evidencia, Path::new(&ruta), &manifiesto_fase.project.base_commit, &alcance);
        }
        crate::secretos::redactar_evidencia(&mut evidencia);
        crate::relevo_fase::guardar_cierre(data_dir, &hilo_run, Path::new(&ruta), &evidencia.changed_files,
            (evidencia.status != "VERIFIED").then(|| evidencia.reason.as_deref().unwrap_or(&evidencia.status)));
        if let Err(e) = guardar_resultado(data_dir, &evidencia) {
            evidencia.status = "FAILED".into();
            evidencia.reason = Some("RESULT_WRITE".into());
            evidencia.error = Some(e);
        }
        let _ = tx.send(Terminado { run_id: hilo_run, evidencia });
    });
    if let Err(e) = lanzado {
        let _ = crate::relevo_fase::borrar(data_dir, &run_id);
        crate::fase_silencio::devolver(data_dir, &fase, checkpoint_retomado)?;
        store.cambiar(&o.id, "fase_sin_hilo", &mut |obj| {
            super::intento::revertir_sin_hilo(obj, o, i, &run_id);
            Ok(())
        })?;
        return Err(format!("No se pudo iniciar el hilo de la fase: {e}"));
    }
    en_vuelo.push(Vuelo {
        run_id, tarea_id: tarea.entrada.id.clone(), manifiesto: manifiesto_ajustado,
        fase, reserva, identidad, _prestamo: prestamo,
    });
    Ok(Lanzamiento::Lanzada)
}

fn finalizar(store: &mut dyn ObjetivosStore, data_dir: &Path, objetivo_id: &str, vuelo: Vuelo, mut evidencia: EvidenciaCorrida) -> Result<(), String> {
    let actual = store.obtener(objetivo_id)?;
    let cancelada = actual.cancelado || vuelo.reserva.cancelar.load(std::sync::atomic::Ordering::SeqCst);
    let reanudar = cancelada && (crate::corrida_silencio::reanudacion_solicitada(&actual, &vuelo.tarea_id)
        || actual.tareas.iter().any(|t| t.entrada.id == vuelo.tarea_id && t.destrabador.cancelando.as_deref() == Some(&vuelo.run_id)));
    let alcance = evidencia.alcance_con_instalacion(&vuelo.manifiesto.authorized_files);
    let mut commit = None;
    if !cancelada && es_exito(&evidencia, &vuelo.manifiesto) {
        // `confirmar` hace `add -A`: se revisa todo lo modificado antes de crear el commit.
        let confirmado = crate::safe_git::archivos_modificados(vuelo.fase.ruta())
            .and_then(|archivos| crate::secretos::revisar_archivos(vuelo.fase.ruta(), &archivos))
            .and_then(|()| {
                let mensaje = format!("Fase {} ({})", vuelo.tarea_id, vuelo.run_id);
                let arbol = evidencia.extra.pointer("/audit_snapshot/arbol").and_then(Value::as_str);
                vuelo.fase.confirmar_fase(&mensaje, arbol, &alcance)
            });
        match confirmado {
            Ok(sha) => commit = Some(sha),
            Err(e) => {
                evidencia.status = "FAILED".into();
                evidencia.reason = Some("FASE_COMMIT_FALLIDO".into());
                evidencia.error = Some(e);
                let _ = super::intento::completar_candidato(&mut evidencia, vuelo.fase.ruta(), &vuelo.fase.base_commit, &alcance);
                crate::relevo_fase::guardar_cierre(data_dir, &vuelo.run_id, vuelo.fase.ruta(), &evidencia.changed_files,
                    evidencia.reason.as_deref());
                guardar_resultado(data_dir, &evidencia)?;
            }
        }
    }
    let mut error_checkpoint = None;
    let checkpoint = if commit.is_none() {
        let desde_pruebas = !cancelada && !matches!(evidencia.reason.as_deref(),
            Some(crate::mission_orchestration::FALLO_PRUEBAS | "MAX_REPAIRS_EXCEEDED" | "REPAIR_NO_CHANGES" | "REPAIR_REPEATED_CAUSE" | "AUDITOR_BLOCK" | "AUDITOR_REPAIR"));
        match crate::fase_silencio::conservar_en_alcance(data_dir, &vuelo.fase, desde_pruebas, &alcance) {
            Ok(c) => c,
            Err(e) => { error_checkpoint = Some(e); None }
        }
    } else {
        None
    };
    let nueva_base = if commit.is_none() && checkpoint.is_none() {
        store.obtener(objetivo_id).ok().and_then(|obj| {
            obj.tareas.iter().any(|t| t.integrada_en.is_some()).then(|| {
                let repo = Path::new(&vuelo.manifiesto.project.repo);
                crate::safe_git::head_sha(repo).ok().filter(|head| {
                    head != &vuelo.manifiesto.project.base_commit
                        && crate::safe_git::es_ancestro(repo, &vuelo.manifiesto.project.base_commit, head).unwrap_or(false)
                })
            }).flatten()
        })
    } else {
        None
    };
    let conservar_parcial = reanudar || evidencia.status == "AUDIT_INCOMPLETE"
        || crate::corrida_silencio::motivo(&evidencia).is_some()
        || crate::cuota_espera::es_evidencia(&evidencia);
    let fallo_sin_commit = commit.is_none() && !conservar_parcial && checkpoint.is_none() && error_checkpoint.is_none();
    let resultado = ResultadoFase { rama: vuelo.fase.rama.clone(), commit };
    let mut descartada = false;
    let guardado = store.cambiar(objetivo_id, "resultado_intento", &mut |obj| {
        let i = obj.tareas.iter().position(|t| t.entrada.id == vuelo.tarea_id)
            .ok_or("La tarea desapareció antes de reconciliar su resultado")?;
        let cancelada = vuelo.reserva.cancelar.load(std::sync::atomic::Ordering::SeqCst);
        descartada = obj.cancelado || cancelada;
        if !descartada && checkpoint.is_some() {
            obj.tareas[i].checkpoint = checkpoint.clone();
        }
        aplicar_resultado(obj, i, &evidencia, &vuelo.manifiesto, &vuelo.run_id, &vuelo.identidad, Some(&resultado), cancelada, data_dir)?;
        let tarea = &mut obj.tareas[i];
        if checkpoint.is_some() {
            tarea.checkpoint = checkpoint.clone();
        } else if !conservar_parcial {
            tarea.checkpoint = None;
        }
        if let Some(error) = &error_checkpoint {
            tarea.estado = EstadoTarea::EsperandoAprobacion;
            tarea.motivo = format!("BLOQUEO: no se pudo guardar el punto de control: {error}. El trabajo sigue en la copia de la fase; revisa la causa antes de continuar.");
        }
        if !descartada && fallo_sin_commit && obj.tareas.iter().any(|t| t.integrada_en.is_some()) {
            if let Some(base) = &nueva_base {
                let tarea = &mut obj.tareas[i];
                let mut invalido = None;
                for variante in &mut tarea.entrada.variantes {
                    variante.manifiesto["project"]["base_commit"] = Value::String(base.clone());
                    let valido = serde_json::from_value::<ManifiestoMision>(variante.manifiesto.clone())
                        .map_err(|e| e.to_string()).and_then(|m| validar_manifiesto(&m));
                    if let Err(e) = valido { invalido = Some(e); }
                }
                if let Some(e) = invalido {
                    tarea.estado = EstadoTarea::EsperandoAprobacion;
                    tarea.motivo = format!("BLOQUEO: el manifiesto no es válido contra la nueva base {base}: {e}");
                }
            }
        }
        Ok(())
    });
    if guardado.is_ok() {
        if !descartada && resultado.commit.is_some() {
            vuelo.fase.quitar_worktree(); // La rama conserva el resultado hasta la integración.
        } else if cancelada && checkpoint.is_some() && !reanudar {
            vuelo.fase.quitar_worktree();
            let _ = crate::safe_git::git_seguro(Path::new(&vuelo.fase.repo), &["branch", "-D", &vuelo.fase.rama]);
        } else if error_checkpoint.is_none() && checkpoint.is_none() && ((descartada && !reanudar) || fallo_sin_commit) {
            vuelo.fase.eliminar_todo(data_dir);
        }
    }
    drop(vuelo.reserva);
    guardado.map(|_| ())
}

#[cfg(test)]
#[path = "concurrente_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "completo_tests.rs"]
mod completo_tests;
