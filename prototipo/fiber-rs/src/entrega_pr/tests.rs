use super::*;
use crate::evidence::{diff_fase, EvidenciaCorrida, ReciboInvocacion};
use crate::objetivos::{NuevoObjetivo, Politica as PoliticaObjetivo, TareaInput, Variante};
use crate::safe_git::inicializar_repo_desechable;
use serde_json::json;
use uuid::Uuid;

struct Caso { root: PathBuf, repo: PathBuf, remote: PathBuf, data: PathBuf, id: String, task: String, sha: String, base: String, policy: Politica }

impl Drop for Caso { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.root); } }

impl Caso {
    fn new(fase: bool) -> Self {
        let root = std::env::temp_dir().join(format!("quimera-pr-{}", Uuid::new_v4()));
        let repo = root.join("repo"); let remote = root.join("remote.git"); let data = root.join("data");
        let _ = inicializar_repo_desechable(&repo).unwrap();
        std::fs::write(repo.join("mod.txt"), "antes\n").unwrap();
        std::fs::write(repo.join("del.txt"), "borrar\n").unwrap();
        git_seguro(&repo, &["add", "."]).unwrap();
        git_seguro(&repo, &["commit", "-m", "Base con archivos"]).unwrap();
        let base = head_sha(&repo).unwrap();
        git_seguro(&root, &["clone", "--bare", repo.to_str().unwrap(), remote.to_str().unwrap()]).unwrap();
        git_seguro(&repo, &["remote", "add", "origin", remote.to_str().unwrap()]).unwrap();
        std::fs::write(repo.join("mod.txt"), "después\n").unwrap();
        std::fs::write(repo.join("nuevo.txt"), "nuevo\n").unwrap();
        std::fs::remove_file(repo.join("del.txt")).unwrap();
        let diffs = diff_fase(&repo, &base).unwrap();
        assert_eq!(diffs.len(), 3);
        git_seguro(&repo, &["add", "-A"]).unwrap();
        git_seguro(&repo, &["commit", "-m", "Cambio verificado"]).unwrap();
        let sha = head_sha(&repo).unwrap();
        let id = Uuid::new_v4().to_string(); let mission = Uuid::new_v4().to_string(); let task = "fase-1".to_string();
        let manifest = json!({"schema":"castor.mission/v1","project":{"id":"proyecto","repo":repo,"base_commit":base},
            "objective":"criterio","assignments":[],"authorized_files":["mod.txt","nuevo.txt","del.txt"]});
        let mut objetivo = NuevoObjetivo { cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
            solicitud_id: id.clone(), titulo: "Cambio verificado".into(), politica: PoliticaObjetivo::default(),
            tareas: vec![TareaInput { id: task.clone(), criterio: "criterio".into(), depende_de: vec![],
                variantes: vec![Variante { agente: "codex".into(), manifiesto: manifest }], revision_manual: false,
                archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None }] }.construir();
        objetivo.tareas[0].estado = EstadoTarea::Verificada;
        objetivo.tareas[0].mision = Some(mission.clone());
        if fase { objetivo.tareas[0].commit_fase = Some(sha.clone()); }
        StorePorOperacion::nuevo(data.clone()).crear(&objetivo).unwrap();
        let ev = EvidenciaCorrida { file_diffs: diffs, before_capture_id: None, after_capture_id: None,
            run_id: mission, project_id: "proyecto".into(), mode: "mission".into(), status: "VERIFIED".into(),
            objective: "criterio".into(), changed_files: vec!["mod.txt".into(), "nuevo.txt".into(), "del.txt".into()],
            provider_invocations: 1, receipts: vec![ReciboInvocacion { agent: "codex".into(), role: "implementer".into(),
                executable: "codex".into(), exit_code: 0, termination: "CONFIRMED".into(), start_ms: None, end_ms: None, uso: None, modelo: None, costo_api: None, rtk_tokens_ahorrados: None, contexto_codex: None, fecha_ms: None }],
            audit_verdict: Some("PASS".into()), reason: None, error: None, extra: json!({}) };
        crate::objetivo_resultado::guardar_resultado(&data, &ev).unwrap();
        let gh = root.join("gh");
        std::fs::write(&gh, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\nif [ -f '{}' ]; then rm '{}'; echo 'fallo temporal' >&2; exit 1; fi\necho 'https://github.com/local/prueba/pull/1'\n", root.join("args").display(), root.join("fail").display(), root.join("fail").display())).unwrap();
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap(); }
        Self { root, repo, remote, data, id, task, sha, base, policy: Politica { permitir_remoto_local: true, gh_bin: gh } }
    }
    fn plan(&self) -> Plan { preparar(&self.policy, &self.data, &self.id, &self.task, None, None).unwrap() }
    fn confirmation(&self, p: &Plan) -> Confirmacion { Confirmacion { confirmado: true, url: p.url.clone(), rama: p.rama.clone(), commit: p.commit.clone(), huella: p.huella.clone() } }
    fn publish(&self, c: &Confirmacion) -> Result<Resultado, String> { publicar(&self.policy, &self.data, &self.id, &self.task, None, None, c) }
}

#[test]
fn serial_y_fase_publican_diff_real_sin_hook() {
    for fase in [false, true] {
        let c = Caso::new(fase);
        if fase { git_seguro(&c.repo, &["commit", "--allow-empty", "-m", "Integración posterior"]).unwrap(); }
        let marker = c.root.join("hook-ejecutado");
        std::fs::write(c.repo.join(".git/hooks/pre-push"), format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(c.repo.join(".git/hooks/pre-push"), std::fs::Permissions::from_mode(0o755)).unwrap(); }
        let p = c.plan();
        assert_eq!(p.archivos.len(), 3);
        assert_eq!(p.commit, c.sha);
        assert!(p.hooks.contains(&"pre-push".to_string()));
        assert_ne!(p.rama, p.rama_base);
        assert_eq!(c.publish(&c.confirmation(&p)).unwrap().pr, "https://github.com/local/prueba/pull/1");
        assert!(!marker.exists());
        assert!(std::fs::read_to_string(c.root.join("args")).unwrap().contains("--head"));
    }
}

#[test]
fn rechaza_titulo_y_cuerpo_con_clave_privada() {
    let c = Caso::new(false);
    let valor = "valor-pr-falso-123";
    let mut store = StorePorOperacion::nuevo(c.data.clone());
    store.cambiar(&c.id, "prueba", &mut |o| { o.titulo = valor.into(); o.tareas[0].entrada.criterio = valor.into(); Ok(()) }).unwrap();
    crate::secretos::guardar("CLAVE_PR_FALSA", valor).unwrap();
    assert!(preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err().contains("clave privada"));
    crate::secretos::borrar("CLAVE_PR_FALSA");
}

#[test]
fn rechaza_confirmacion_cambios_y_config_peligrosa() {
    let c = Caso::new(false); let p = c.plan();
    let mut x = c.confirmation(&p); x.confirmado = false; assert!(c.publish(&x).is_err());
    for field in 0..4 {
        let mut x = c.confirmation(&p);
        match field { 0 => x.huella = "otra".into(), 1 => x.url = "otra".into(), 2 => x.commit = c.base.clone(), _ => x.rama = "otra".into() }
        assert!(c.publish(&x).is_err());
    }
    for (key, value) in [("core.sshCommand", "sh"), ("credential.helper", "sh"), ("url.https://otro/.insteadOf", "foo"), ("core.hooksPath", "hooks")] {
        git_seguro(&c.repo, &["config", "--local", key, value]).unwrap();
        let error = preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err();
        assert!(error.to_ascii_lowercase().contains(&key.to_ascii_lowercase()), "{error}");
        git_seguro(&c.repo, &["config", "--local", "--unset", key]).unwrap();
    }
}

#[test]
fn falla_cerrado_si_evidencia_o_commit_cambian() {
    let c = Caso::new(false); let p = c.plan();
    git_seguro(&c.repo, &["commit", "--allow-empty", "-m", "Otro padre"]).unwrap();
    assert!(preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err().contains("padre"));
    assert!(c.publish(&c.confirmation(&p)).is_err());
    let c = Caso::new(true);
    let mut store = StorePorOperacion::nuevo(c.data.clone());
    store.cambiar(&c.id, "test", &mut |o| { o.tareas[0].estado = EstadoTarea::Fallida; Ok(()) }).unwrap();
    assert!(preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err().contains("verificada"));
    assert!(candidatos(&c.data, &c.id).unwrap().is_empty());
}

#[test]
fn rechaza_parche_distinto_y_commit_de_dos_padres() {
    let c = Caso::new(false);
    let o = StorePorOperacion::nuevo(c.data.clone()).obtener(&c.id).unwrap();
    let t = &o.tareas[0];
    let m: ManifiestoMision = serde_json::from_value(t.entrada.variantes[0].manifiesto.clone()).unwrap();
    let mut ev = crate::objetivo_resultado::leer_resultado(&c.data, t.mision.as_deref().unwrap(), &m).unwrap().unwrap();
    ev.file_diffs[0].patch.push_str("cambio ajeno");
    crate::objetivo_resultado::guardar_resultado(&c.data, &ev).unwrap();
    assert!(preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err().contains("parche"));
    let len = ev.file_diffs[0].patch.len() - "cambio ajeno".len();
    ev.file_diffs[0].patch.truncate(len);
    crate::objetivo_resultado::guardar_resultado(&c.data, &ev).unwrap();
    let tree = git_seguro(&c.repo, &["rev-parse", &format!("{}^{{tree}}", c.sha)]).unwrap();
    let merge = git_seguro(&c.repo, &["commit-tree", &tree, "-p", &c.base, "-p", &c.sha, "-m", "Fusión"]).unwrap();
    git_seguro(&c.repo, &["update-ref", "refs/heads/main", &merge]).unwrap();
    assert!(preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err().contains("exactamente un padre"));
}

#[test]
fn rama_existente_y_reintento_gh() {
    let c = Caso::new(false); let p = c.plan();
    git_seguro(&c.repo, &["push", c.remote.to_str().unwrap(), &format!("{}:refs/heads/{}", c.base, p.rama)]).unwrap();
    assert!(c.publish(&c.confirmation(&p)).unwrap_err().contains("otro commit"));
    git_seguro(&c.remote, &["update-ref", "-d", &format!("refs/heads/{}", p.rama)]).unwrap();
    std::fs::write(c.root.join("fail"), "1").unwrap();
    assert!(c.publish(&c.confirmation(&p)).unwrap_err().contains("Rama subida; PR no creado"));
    assert_eq!(c.publish(&c.confirmation(&p)).unwrap().pr, "https://github.com/local/prueba/pull/1");
}

#[test]
fn produccion_rechaza_remoto_local_y_token_sin_filtrar() {
    let c = Caso::new(false);
    let policy = Politica { permitir_remoto_local: false, gh_bin: c.policy.gh_bin.clone() };
    assert!(preparar(&policy, &c.data, &c.id, &c.task, None, None).is_err());
    assert!(!github("https://usuario:secreto@github.com/a/b", false).unwrap_err().contains("secreto"));
    assert_eq!(sanear_error("fatal https://usuario:secreto@github.com/a/b"), "fatal https://github.com/a/b");
}

#[test]
fn rechaza_diff_fuera_del_alcance_aunque_coincida_con_el_commit() {
    let c = Caso::new(false);
    let mut store = StorePorOperacion::nuevo(c.data.clone());
    store.cambiar(&c.id, "test", &mut |o| {
        o.tareas[0].entrada.variantes[0].manifiesto["authorized_files"] = json!(["mod.txt", "nuevo.txt"]);
        Ok(())
    }).unwrap();
    // `changed_files` no menciona el archivo fuera de alcance (ya estaba sucio antes de la misión).
    let o = store.obtener(&c.id).unwrap();
    let m: ManifiestoMision = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    let ruta = c.data.join("objetivos-resultados").join(format!("{}.json", o.tareas[0].mision.as_deref().unwrap()));
    let mut ev: EvidenciaCorrida = serde_json::from_slice(&std::fs::read(&ruta).unwrap()).unwrap();
    ev.changed_files.retain(|f| m.authorized_files.contains(f));
    crate::objetivo_resultado::guardar_resultado(&c.data, &ev).unwrap();
    assert!(preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err().contains("fuera del alcance"));
}

#[test]
fn urls_de_github_aceptadas_y_rechazadas() {
    for url in ["https://github.com/a/b.git", "https://github.com/a/.github", "git@github.com:a/b", "ssh://git@github.com/a/b.git"] {
        assert!(github(url, false).is_ok(), "{url}");
    }
    for url in ["ext::sh -c x", "https://github.com.atacante.test/a/b", "http://github.com/a/b", "https://github.com/a/..", "https://github.com/a/b/c", "/tmp/repo.git"] {
        assert!(github(url, false).is_err(), "{url}");
    }
    assert!(!sanear_error("https://u:cla@ve@github.com/a").contains("ve@"));
}

#[test]
fn rechaza_publicar_si_el_historial_tiene_una_clave() {
    let c = Caso::new(false);
    // La bóveda es global entre pruebas: la clave falsa solo aparece en el autor de este commit.
    git_seguro(&c.repo, &["commit", "--amend", "--no-edit", "--author=autor-falso-424242 <a@local.invalid>"]).unwrap();
    crate::secretos::guardar("CLAVE_EN_HISTORIAL", "autor-falso-424242").unwrap();
    let error = preparar(&c.policy, &c.data, &c.id, &c.task, None, None).unwrap_err();
    crate::secretos::borrar("CLAVE_EN_HISTORIAL");
    assert!(error.contains("clave privada"), "{error}");
}
