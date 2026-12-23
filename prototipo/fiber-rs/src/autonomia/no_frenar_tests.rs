//! Lo que antes frenaba una fase sin motivo real: archivos de herramientas y un main que avanzó.
use super::*;
use crate::evidence::SnapshotAuditoria;

const ESQUEMAS: [&str; 4] = ["acl-manifests.json", "capabilities.json", "desktop-schema.json", "macOS-schema.json"];
const FASE: &[(&str, &str, &[&str])] = &[("fase", "app.txt", &[])];

/// Como el ejecutor real: declara todo lo modificado y captura el candidato antes de aprobarlo.
struct Auditado<F>(F);

impl<F> EjecutorMision for Auditado<F>
where F: Fn(&ManifiestoMision) -> Result<(), String> + Send + Sync {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> { unreachable!() }

    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        (self.0)(m)?;
        let repo = Path::new(&m.project.repo);
        let (snapshot, _) = SnapshotAuditoria::capturar(repo, &m.project.base_commit, &m.authorized_files)?;
        let mut evidencia = evidencia_fallida(run, m, String::new());
        evidencia.status = "VERIFIED".into();
        evidencia.audit_verdict = Some("PASS".into());
        evidencia.reason = None;
        evidencia.error = None;
        evidencia.changed_files = archivos_modificados(repo)?;
        evidencia.file_diffs = crate::evidence::diff_fase(repo, &m.project.base_commit)?;
        evidencia.extra = json!({ "audit_snapshot": snapshot, "audit_scope": m.authorized_files });
        Ok(evidencia)
    }
}

fn generar(repo: &Path, contenido: &str) {
    let carpeta = repo.join("src-tauri/gen/schemas");
    fs::create_dir_all(&carpeta).unwrap();
    for e in ESQUEMAS { fs::write(carpeta.join(e), contenido).unwrap(); }
}

fn implementar(m: &ManifiestoMision) -> Result<(), String> {
    let repo = Path::new(&m.project.repo);
    fs::write(repo.join("app.txt"), "agente").unwrap();
    generar(repo, "regenerado");
    Ok(())
}

fn tarea(store: &StorePorOperacion, id: &str) -> Tarea { store.obtener(id).unwrap().tareas.remove(0) }

fn en_commit(e: &Entorno, desde: &str) -> String {
    git_seguro(&e.repo, &["diff", "--name-only", desde, "HEAD"]).unwrap()
}

#[test]
fn una_fase_que_genera_esquemas_de_tauri_se_integra_sin_ellos() {
    for en_seguimiento in [false, true] {
        let e = Entorno::nuevo();
        if en_seguimiento {
            generar(&e.repo, "original");
            git_seguro(&e.repo, &["add", "-A"]).unwrap();
            git_seguro(&e.repo, &["commit", "-m", "esquemas"]).unwrap();
        }
        let base = head_sha(&e.repo).unwrap();
        let (mut store, o) = e.crear(ModoPermisos::Completo, FASE);
        e.paso(&mut store, &Auditado(implementar), &o.id, 1);
        let t = tarea(&store, &o.id);
        assert!(t.integrada_en.is_some(), "{}", t.motivo);
        assert_eq!(en_commit(&e, &base), "app.txt");
        assert!(archivos_modificados(&e.repo).unwrap().is_empty());
        let ev = evidencia_pruebas(&e, t.mision.as_deref().unwrap());
        assert_eq!(ev.changed_files, ["app.txt"]);
        assert_eq!(ev.file_diffs.iter().map(|d| d.path.as_str()).collect::<Vec<_>>(), ["app.txt"]);
    }
}

#[test]
fn los_esquemas_autorizados_entran_en_el_commit() {
    let e = Entorno::nuevo();
    let base = head_sha(&e.repo).unwrap();
    let (mut store, o) = e.crear(ModoPermisos::Completo, &[("fase", "src-tauri/gen/schemas/**", &[])]);
    e.paso(&mut store, &Auditado(|m: &ManifiestoMision| { generar(Path::new(&m.project.repo), "fase"); Ok(()) }), &o.id, 1);
    assert!(tarea(&store, &o.id).integrada_en.is_some());
    assert_eq!(en_commit(&e, &base).lines().count(), 4);
}

#[test]
fn un_archivo_ajeno_junto_a_los_esquemas_sigue_frenando() {
    let e = Entorno::nuevo();
    let base = head_sha(&e.repo).unwrap();
    let (mut store, o) = e.crear(ModoPermisos::Completo, FASE);
    e.paso(&mut store, &Auditado(|m: &ManifiestoMision| {
        fs::write(Path::new(&m.project.repo).join("nuevo.txt"), "ajeno").unwrap();
        implementar(m)
    }), &o.id, 1);
    let t = tarea(&store, &o.id);
    assert!(t.integrada_en.is_none());
    assert!(evidencia_pruebas(&e, &t.historial_misiones[0]).error.unwrap().contains("nuevo.txt"));
    assert_eq!(head_sha(&e.repo).unwrap(), base);
}

#[test]
fn una_fase_verificada_que_quedo_sin_commit_se_entrega_sin_los_esquemas() {
    let e = Entorno::nuevo();
    let base = head_sha(&e.repo).unwrap();
    let (mut store, o) = e.crear(ModoPermisos::Completo, FASE);
    let run = Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(&e.data, &e.repo, &run, &base).unwrap();
    let mut m: ManifiestoMision = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    m.project.repo.clone_from(&fase.ruta);
    let ev = Auditado(implementar).ejecutar_manifiesto(&m, &run, &Default::default()).unwrap();
    guardar_resultado(&e.data, &ev).unwrap();
    store.cambiar(&o.id, "corte", &mut |o| {
        o.tareas[0].estado = EstadoTarea::Verificada;
        o.tareas[0].mision = Some(run.clone());
        Ok(())
    }).unwrap();
    crate::fases_reconciliar::reconciliar(&mut store, &e.data).unwrap();
    let t = tarea(&store, &o.id);
    let commit = t.commit_fase.expect(&t.motivo);
    assert_eq!(git_seguro(&e.repo, &["diff", "--name-only", &base, &commit]).unwrap(), "app.txt");
}

#[test]
fn un_esquema_regenerado_en_el_proyecto_no_frena_la_integracion_ni_se_descarta() {
    let e = Entorno::nuevo();
    generar(&e.repo, "original");
    git_seguro(&e.repo, &["add", "-A"]).unwrap();
    git_seguro(&e.repo, &["commit", "-m", "esquemas"]).unwrap();
    let (mut store, o) = e.crear(ModoPermisos::Completo, FASE);
    let esquema = e.repo.join("src-tauri/gen/schemas/desktop-schema.json");
    fs::write(&esquema, "abierto por la persona").unwrap();
    e.paso(&mut store, &Auditado(implementar), &o.id, 1);
    let t = tarea(&store, &o.id);
    assert!(t.integrada_en.is_some(), "{}", t.motivo);
    assert_eq!(fs::read_to_string(esquema).unwrap(), "abierto por la persona");
    assert_eq!(archivos_modificados(&e.repo).unwrap(), ["src-tauri/gen/schemas/desktop-schema.json"]);
}

const CUOTA: &str = "CUOTA_AGOTADA: codex; cuota de prueba";

/// Deja trabajo a medias, hace avanzar el proyecto con `avance` y corta por cuota; al volver termina.
fn motor_con_corte<'a>(e: &'a Entorno, base: &'a str, avance: &'a (dyn Fn(&Entorno) + Send + Sync), llamadas: &'a std::sync::atomic::AtomicUsize)
    -> Auditado<impl Fn(&ManifiestoMision) -> Result<(), String> + Send + Sync + 'a> {
    Auditado(move |m: &ManifiestoMision| {
        let archivo = Path::new(&m.project.repo).join(&m.authorized_files[0]);
        assert_eq!(m.project.base_commit, base, "la fase sigue sobre su base original");
        if llamadas.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
            fs::write(archivo, "a medias").unwrap();
            avance(e);
            return Err(CUOTA.into());
        }
        assert_eq!(fs::read_to_string(&archivo).unwrap(), "a medias");
        fs::write(archivo, "terminado").unwrap();
        Ok(())
    })
}

fn vuelve_la_cuota(store: &mut StorePorOperacion, id: &str) {
    store.cambiar(id, "cuota_disponible", &mut |o| {
        o.pausado = false;
        for t in &mut o.tareas { t.espera_cuota = None; }
        Ok(())
    }).unwrap();
}

fn ejecutar_hasta_terminar(e: &Entorno, store: &mut StorePorOperacion, motor: &dyn EjecutorMision, id: &str) {
    e.paso(store, motor, id, 1);
    if store.obtener(id).unwrap().tareas.iter().any(|t| t.estado == EstadoTarea::Pendiente) {
        vuelve_la_cuota(store, id);
        e.paso(store, motor, id, 1);
    }
}

#[test]
fn una_fase_cortada_por_cuota_se_retoma_e_integra_aunque_main_haya_avanzado() {
    let e = Entorno::nuevo();
    let base = e.commit("app.txt", "inicial");
    let (mut store, o) = e.crear(ModoPermisos::Completo, FASE);
    let llamadas = Default::default();
    ejecutar_hasta_terminar(&e, &mut store, &motor_con_corte(&e, &base, &|e| { e.commit("otro.txt", "de la persona"); }, &llamadas), &o.id);
    let t = tarea(&store, &o.id);
    assert!(t.integrada_en.is_some(), "{}", t.motivo);
    assert_eq!(llamadas.load(std::sync::atomic::Ordering::SeqCst), 2);
    assert_eq!(fs::read_to_string(e.repo.join("app.txt")).unwrap(), "terminado");
    assert_eq!(fs::read_to_string(e.repo.join("otro.txt")).unwrap(), "de la persona");
}

#[test]
fn un_choque_real_al_integrar_lo_retomado_pausa_sin_perder_el_trabajo() {
    let e = Entorno::nuevo();
    let base = e.commit("app.txt", "inicial");
    let (mut store, o) = e.crear(ModoPermisos::Completo, FASE);
    let llamadas = Default::default();
    let avance = |e: &Entorno| { e.commit("app.txt", "de la persona"); };
    let motor = motor_con_corte(&e, &base, &avance, &llamadas);
    ejecutar_hasta_terminar(&e, &mut store, &motor, &o.id);

    let actual = store.obtener(&o.id).unwrap();
    let t = &actual.tareas[0];
    assert!(actual.pausado && t.integrada_en.is_none());
    assert_eq!(t.estado, EstadoTarea::Verificada);
    assert!(t.motivo.starts_with("CONFLICTO_INTEGRACION") && t.motivo.contains("app.txt"), "{}", t.motivo);
    let rama = t.rama_fase.clone().unwrap();
    assert!(actual.avisos.iter().any(|a| a.contains(&rama)), "{:?}", actual.avisos);
    assert_eq!(git_seguro(&e.repo, &["show", &format!("{rama}:app.txt")]).unwrap(), "terminado");
    assert_eq!(fs::read_to_string(e.repo.join("app.txt")).unwrap(), "de la persona");
    assert!(archivos_modificados(&e.repo).unwrap().is_empty());

    // Reanudar sin resolverlo no repite la fase ni acumula avisos.
    vuelve_la_cuota(&mut store, &o.id);
    e.paso(&mut store, &motor, &o.id, 1);
    let otra = store.obtener(&o.id).unwrap();
    assert!(otra.pausado);
    assert_eq!(otra.avisos, actual.avisos);
    assert_eq!(llamadas.load(std::sync::atomic::Ordering::SeqCst), 2);

    // La persona une la rama y reanuda.
    git_seguro(&e.repo, &["merge", "-X", "theirs", "-m", "Resuelto a mano", &rama]).unwrap();
    vuelve_la_cuota(&mut store, &o.id);
    e.paso(&mut store, &motor, &o.id, 1);
    assert!(tarea(&store, &o.id).integrada_en.is_some());
    assert_eq!(fs::read_to_string(e.repo.join("app.txt")).unwrap(), "terminado");
}

#[test]
fn una_base_que_no_es_ancestro_frena_con_su_causa_y_se_retoma_al_volver() {
    let e = Entorno::nuevo();
    let base = e.commit("app.txt", "inicial");
    let (mut store, o) = e.crear(ModoPermisos::Completo, FASE);
    let llamadas = Default::default();
    let avance = |e: &Entorno| { git_seguro(&e.repo, &["commit", "--amend", "-m", "historia reescrita"]).unwrap(); };
    let motor = motor_con_corte(&e, &base, &avance, &llamadas);
    ejecutar_hasta_terminar(&e, &mut store, &motor, &o.id);
    let t = tarea(&store, &o.id);
    assert_eq!(t.estado, EstadoTarea::EsperandoAprobacion);
    assert!(t.motivo.contains("La base cambió") && t.motivo.contains("ya no contiene el commit") && t.motivo.contains("Empezar de cero"), "{}", t.motivo);
    assert_eq!(llamadas.load(std::sync::atomic::Ordering::SeqCst), 1, "no gasta otro intento");
    let copia = e.data.join("fases-worktrees").join(&t.checkpoint.unwrap().run_id);
    assert_eq!(fs::read_to_string(copia.join("app.txt")).unwrap(), "a medias");

    git_seguro(&e.repo, &["reset", "--hard", &base]).unwrap();
    crate::fases_integracion::comando_de_fase(&e.data, "reintentar_fase",
        &json!({"id": o.id, "tarea": "fase", "confirmado": true})).unwrap().unwrap();
    vuelve_la_cuota(&mut store, &o.id);
    e.paso(&mut store, &motor, &o.id, 1);
    let t = tarea(&store, &o.id);
    assert!(t.integrada_en.is_some(), "{}", t.motivo);
}

#[test]
fn no_se_retoma_sobre_una_dependencia_que_el_proyecto_ya_revirtio() {
    let e = Entorno::nuevo();
    let (mut store, o) = e.crear(ModoPermisos::Completo, &FASES[..2]);
    let motor = Auditado(|m: &ManifiestoMision| {
        escribir(m);
        if m.objective == "fase-2" { Err(CUOTA.into()) } else { Ok(()) }
    });
    e.paso(&mut store, &motor, &o.id, 1);
    let checkpoint = store.obtener(&o.id).unwrap().tareas[1].checkpoint.clone().unwrap();
    let revertido = e.commit("uno.txt", "sin la fase 1");
    store.cambiar(&o.id, "reversion", &mut |o| {
        o.tareas[0].candidato_reversion = Some(crate::objetivos::CandidatoReversion { commit: revertido.clone(), referencia: "r".into() });
        o.tareas[1].estado = EstadoTarea::Pendiente;
        Ok(())
    }).unwrap();
    vuelve_la_cuota(&mut store, &o.id);
    e.paso(&mut store, &Auditado(|_: &ManifiestoMision| panic!("no debe correr")), &o.id, 1);
    let t = &store.obtener(&o.id).unwrap().tareas[1];
    assert_eq!(t.estado, EstadoTarea::EsperandoAprobacion);
    assert!(t.motivo.contains("La integración de 'fase-1' cambió"), "{}", t.motivo);
    assert!(e.data.join("fases-worktrees").join(checkpoint.run_id).join("dos.txt").is_file());
}

#[test]
fn la_comprobacion_previa_admite_main_adelantado_solo_con_trabajo_guardado() {
    let e = Entorno::nuevo();
    let (_, o) = e.crear(ModoPermisos::Completo, FASE);
    let m: ManifiestoMision = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    let env = ["HOME", "PATH", "ORCHESTOR_CODEX_BIN", "ORCHESTOR_CLAUDE_BIN"].into_iter()
        .map(|clave| (clave.to_string(), "/ausente/agente".to_string())).collect();
    e.commit("otro.txt", "de la persona");
    let estricta = crate::agents::ejecutor_desde_env(m.clone(), &env).err().unwrap();
    assert!(estricta.contains("El repositorio cambió"), "{estricta}");
    let guardada = crate::agents::prevalidar_fase_guardada(m.clone(), &env).unwrap_err();
    assert!(guardada.contains("AGENT_NOT_INSTALLED"), "{guardada}");
    git_seguro(&e.repo, &["checkout", "--orphan", "otra"]).unwrap();
    git_seguro(&e.repo, &["commit", "-m", "historia aparte"]).unwrap();
    assert!(crate::agents::prevalidar_fase_guardada(m, &env).unwrap_err().contains("La base cambió"));
}
