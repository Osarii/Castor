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
