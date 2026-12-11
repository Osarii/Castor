use super::*;
use std::process::Command;
use crate::isolation::SalidaAislada;
use std::sync::Mutex;

fn run(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git").current_dir(repo).args(args).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn repo() -> (PathBuf, PathBuf, String) {
    let root = std::env::temp_dir().join(format!("quimera-prep-test-{}", Uuid::new_v4()));
    let repo = root.join("repo");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir(root.join("data")).unwrap();
    run(&repo, &["init"]);
    run(&repo, &["config", "user.name", "Test"]);
    run(&repo, &["config", "user.email", "test@local.invalid"]);
    fs::write(repo.join("castor.json"), br#"{"preparacion":["echo ok"],"red":true}"#).unwrap();
    run(&repo, &["add", "castor.json"]);
    run(&repo, &["commit", "-m", "base"]);
    let sha = run(&repo, &["rev-parse", "HEAD"]);
    (repo, root.join("data"), sha)
}

#[test]
fn parseo_limites_y_arbol_de_trabajo() {
    let (repo, data, sha) = repo();
    let first = estado(&repo, &sha, Some(&data)).unwrap();
    assert!(first.presente && !first.aprobado && first.red);
    fs::write(repo.join("castor.json"), br#"{"preparacion":["evil"]}"#).unwrap();
    assert_eq!(estado(&repo, &sha, Some(&data)).unwrap().preparacion, vec!["echo ok"]);
    assert!(plan_aprobado(&repo, &sha, Some(&data)).unwrap_err().contains("PREPARACION_SIN_APROBAR"));
    aprobar(&repo, &sha, first.hash.as_deref().unwrap(), &data).unwrap();
    assert!(estado(&repo, &sha, Some(&data)).unwrap().aprobado);
    assert!(aprobar(&repo, &sha, "viejo", &data).unwrap_err().contains("OBSOLETO"));
    for bad in [r#"{"timeout_segundos":0}"#, r#"{"red":true,"extra":1}"#, r#"{"preparacion":[""]}"#, r#"{"preparacion":["echo \u202e"]}"#] {
        fs::write(repo.join("castor.json"), bad).unwrap();
        run(&repo, &["add", "castor.json"]); run(&repo, &["commit", "-m", "bad"]);
        assert!(estado(&repo, &run(&repo, &["rev-parse", "HEAD"]), Some(&data)).is_err(), "{bad}");
    }
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[test]
fn aprobacion_compartida_y_cambio_exige_nueva() {
    let (repo, data, sha) = repo();
    let hash = estado(&repo, &sha, Some(&data)).unwrap().hash.unwrap();
    aprobar(&repo, &sha, &hash, &data).unwrap();
    let wt = repo.parent().unwrap().join("otro");
    run(&repo, &["worktree", "add", wt.to_str().unwrap(), &sha]);
    assert!(estado(&wt, &sha, Some(&data)).unwrap().aprobado);
    fs::write(repo.join("castor.json"), br#"{"preparacion":["echo nuevo"]}"#).unwrap();
    run(&repo, &["add", "castor.json"]); run(&repo, &["commit", "-m", "nuevo"]);
    assert!(!estado(&repo, &run(&repo, &["rev-parse", "HEAD"]), Some(&data)).unwrap().aprobado);
    revocar(&wt, &data).unwrap();
    assert!(!estado(&repo, &sha, Some(&data)).unwrap().aprobado);
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[test]
fn propone_dependencias_bloqueadas_sin_ejecutarlas_hasta_aprobar_la_version() {
    let (repo, data, original) = repo();
    assert!(estado_dependencias(&repo, &original, &data).unwrap().is_none());
    fs::remove_file(repo.join("castor.json")).unwrap();
    fs::write(repo.join("package.json"), br#"{"scripts":{"dev":"vite frontend"},"devDependencies":{"vite":"7.2.2"}}"#).unwrap();
    fs::write(repo.join("package-lock.json"), br#"{"lockfileVersion":3}"#).unwrap();
    run(&repo, &["add", "-A"]);
    run(&repo, &["commit", "-m", "paquete"]);
    let sha = run(&repo, &["rev-parse", "HEAD"]);
    let propuesta = estado_dependencias(&repo, &sha, &data).unwrap().unwrap();
    assert!(!propuesta.aprobado && propuesta.red);
    assert!(plan_aprobado(&repo, &sha, Some(&data)).unwrap().is_none());
    assert!(aprobar_dependencias(&repo, &original, &data).is_err());
    aprobar_dependencias(&repo, &sha, &data).unwrap();
    let worktree = repo.parent().unwrap().join("fase");
    run(&repo, &["worktree", "add", "--detach", worktree.to_str().unwrap(), &sha]);
    let plan = plan_aprobado(&worktree, &sha, Some(&data)).unwrap().unwrap();
    assert_eq!(plan.preparacion, propuesta.preparacion);
    assert_eq!(plan.preparacion, vec!["bun install --frozen-lockfile --ignore-scripts"]);
    run(&repo, &["commit", "--allow-empty", "-m", "nueva versión"]);
    let nuevo = run(&repo, &["rev-parse", "HEAD"]);
    assert!(plan_aprobado(&repo, &nuevo, Some(&data)).unwrap().is_none());
    revocar(&repo, &data).unwrap();
    assert!(plan_aprobado(&worktree, &sha, Some(&data)).unwrap().is_none());
    fs::remove_dir_all(repo.parent().unwrap()).unwrap();
}

#[test]
fn preparacion_automatica_exige_bloqueo_y_rechaza_comandos_personalizados() {
    let (repo, _, sha) = repo();
    let error = plan_automatico(&repo, &sha).unwrap_err();
    assert!(error.starts_with("PREPARACION_AUTOMATICA:") && error.contains("castor.json"));
    fs::remove_file(repo.join("castor.json")).unwrap();
    fs::write(repo.join("package.json"), br#"{"dependencies":{"vite":"7.2.2"}}"#).unwrap();
    run(&repo, &["add", "-A"]);
    run(&repo, &["commit", "-m", "Dependencias"]);
    let sin_bloqueo = run(&repo, &["rev-parse", "HEAD"]);
    assert!(plan_automatico(&repo, &sin_bloqueo).unwrap_err().contains("archivo de bloqueo"));
    fs::write(repo.join("bun.lock"), "{}").unwrap();
    run(&repo, &["add", "bun.lock"]);
    run(&repo, &["commit", "-m", "Bloqueo"]);
    let plan = plan_automatico(&repo, &run(&repo, &["rev-parse", "HEAD"])).unwrap().unwrap();
    assert_eq!(plan.preparacion, ["bun install --frozen-lockfile --ignore-scripts"]);
    assert!(plan.limpieza.is_empty());
    fs::remove_dir_all(repo.parent().unwrap()).unwrap();
}

#[derive(Default)]
struct Falso(Mutex<Vec<bool>>);
impl Aislamiento for Falso {
    fn nombre(&self) -> &'static str { "falso" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.0.lock().unwrap().push(sol.permitir_red);
        Ok(SalidaAislada { exit_code: 0, stdout: String::new(), stderr: String::new() })
    }
}

#[test]
fn red_solo_en_preparacion_y_limpieza_sin_cancelacion() {
    let (repo, _, _) = repo();
    let iso = Falso::default();
    let plan = Plan { preparacion: vec!["true".into()], limpieza: vec!["true".into()], timeout_segundos: 10, red: true };
    ejecutar(&plan, &repo, &iso, &AtomicBool::new(false), false, &|_, _| Ok(())).unwrap();
    ejecutar(&plan, &repo, &iso, &AtomicBool::new(true), true, &|_, _| Ok(())).unwrap();
    assert_eq!(*iso.0.lock().unwrap(), vec![true, false]);
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[test]
fn sin_archivo_no_requiere_aprobacion_y_limites_fallan() {
    let (repo, data, _) = repo();
    run(&repo, &["rm", "castor.json"]); run(&repo, &["commit", "-m", "sin config"]);
    let sha = run(&repo, &["rev-parse", "HEAD"]);
    assert!(plan_aprobado(&repo, &sha, Some(&data)).unwrap().is_none());
    for contenido in [
        format!(r#"{{"preparacion":["{}"]}}"#, "x".repeat(2001)),
        format!(r#"{{"preparacion":[{}]}}"#, vec!["\"true\""; 21].join(",")),
        format!(r#"{{"preparacion":["{}"]}}"#, "x".repeat(17_000)),
    ] {
        fs::write(repo.join("castor.json"), contenido).unwrap();
        run(&repo, &["add", "castor.json"]); run(&repo, &["commit", "-m", "invalido"]);
        assert!(estado(&repo, &run(&repo, &["rev-parse", "HEAD"]), Some(&data)).is_err());
    }
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[test]
fn detecta_cambios_en_git_y_archivos_no_ignorados() {
    let (repo, _, sha) = repo();
    let wt = repo.parent().unwrap().join("wt");
    run(&repo, &["worktree", "add", wt.to_str().unwrap(), &sha]);
    let git_antes = git_file(&wt).unwrap();
    verificar_limpio(&wt, &git_antes).unwrap();
    fs::write(wt.join("nuevo.txt"), "x").unwrap();
    assert!(verificar_limpio(&wt, &git_antes).unwrap_err().contains("ignorados por Git"));
    fs::remove_file(wt.join("nuevo.txt")).unwrap();
    fs::write(wt.join(".git"), "cambio").unwrap();
    assert!(verificar_limpio(&wt, &git_antes).unwrap_err().contains(".git"));
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[cfg(unix)]
#[test]
fn rechaza_symlinks_de_config_y_aprobaciones() {
    use std::os::unix::fs::symlink;
    let (repo, data, sha) = repo();
    let hash = estado(&repo, &sha, Some(&data)).unwrap().hash.unwrap();
    symlink(repo.join("castor.json"), data.join(ARCHIVO)).unwrap();
    assert!(!estado(&repo, &sha, Some(&data)).unwrap().aprobado);
    assert!(aprobar(&repo, &sha, &hash, &data).is_err());
    fs::remove_file(data.join(ARCHIVO)).unwrap();
    fs::remove_file(repo.join("castor.json")).unwrap();
    symlink("otro", repo.join("castor.json")).unwrap();
    run(&repo, &["add", "castor.json"]); run(&repo, &["commit", "-m", "symlink"]);
    assert!(estado(&repo, &run(&repo, &["rev-parse", "HEAD"]), Some(&data)).unwrap_err().contains("blob regular"));
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[test]
fn datos_ausentes_o_dentro_del_repo_no_aprueban() {
    let (repo, data, sha) = repo();
    let hash = estado(&repo, &sha, Some(&data)).unwrap().hash.unwrap();
    let dentro = repo.join("datos");
    fs::create_dir(&dentro).unwrap();
    assert!(aprobar(&repo, &sha, &hash, &dentro).is_err());
    assert!(!estado(&repo, &sha, Some(&dentro)).unwrap().aprobado);
    assert!(!estado(&repo, &sha, Some(&data.join("ausente"))).unwrap().aprobado);
    assert!(plan_aprobado(&repo, &sha, None).is_err());
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

/// Escribe en el archivo indicado por el comando (`escribe:<ruta>`) y falla con `falla`.
struct Guion;
impl Aislamiento for Guion {
    fn nombre(&self) -> &'static str { "guion" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let cmd = &sol.args[1];
        if let Some(ruta) = cmd.strip_prefix("escribe:") { fs::write(sol.cwd.join(ruta), "limpieza").unwrap(); }
        let codigo = i32::from(cmd == "falla");
        Ok(SalidaAislada { exit_code: codigo, stdout: String::new(), stderr: "detalle del fallo".into() })
    }
}

#[test]
fn la_limpieza_de_una_fase_no_puede_cambiar_el_resultado() {
    let (repo, _, sha) = repo();
    let wt = repo.parent().unwrap().join("fase");
    run(&repo, &["worktree", "add", wt.to_str().unwrap(), &sha]);
    let correr = |limpieza: &str, proteger: bool| {
        for resto in ["resultado.txt", "otro.txt"] { let _ = fs::remove_file(wt.join(resto)); }
        let plan = Plan { preparacion: vec![], limpieza: vec![limpieza.into()], timeout_segundos: 10, red: false };
        envolver(Some(&plan), &wt, &Guion, &AtomicBool::new(false), &|_, _| Ok(()), proteger, || {
            fs::write(wt.join("resultado.txt"), "del agente").unwrap();
            Ok(())
        }).unwrap().1
    };
    let limpio = correr("true", true);
    assert!(limpio.arbol_alterado.is_none() && limpio.error_limpieza.is_none());
    let fallo = correr("falla", true);
    assert!(fallo.arbol_alterado.is_none());
    assert!(fallo.error_limpieza.unwrap().contains("detalle del fallo"));
    // Mismo estado Git antes y después: se detecta por el contenido.
    assert!(correr("escribe:resultado.txt", true).arbol_alterado.is_some());
    assert!(correr("escribe:otro.txt", true).arbol_alterado.is_some());
    // En el candidato desechable no se exige.
    assert!(correr("escribe:resultado.txt", false).arbol_alterado.is_none());
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[test]
fn acepta_un_checkpoint_siempre_que_la_preparacion_lo_conserve() {
    let (repo, _, sha) = repo();
    let wt = repo.parent().unwrap().join("fase");
    run(&repo, &["worktree", "add", wt.to_str().unwrap(), &sha]);
    fs::write(wt.join("candidato.txt"), "implementación").unwrap();
    let mut plan = Plan { preparacion: vec!["true".into()], limpieza: vec![], timeout_segundos: 10, red: false };
    let cancelar = AtomicBool::new(false);
    let (contenido, _) = envolver(Some(&plan), &wt, &Guion, &cancelar, &|_, _| Ok(()), true, || {
        fs::read_to_string(wt.join("candidato.txt")).map_err(|e| e.to_string())
    }).unwrap();
    assert_eq!(contenido, "implementación");
    plan.preparacion = vec!["escribe:candidato.txt".into()];
    let error = envolver(Some(&plan), &wt, &Guion, &cancelar, &|_, _| Ok(()), true, || -> Result<(), String> {
        panic!("la preparación alteró el candidato")
    }).unwrap_err();
    assert!(error.contains("PREPARACION_INTEGRIDAD"), "{error}");
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[test]
fn la_preparacion_fallida_no_ejecuta_el_cuerpo() {
    let (repo, _, sha) = repo();
    let wt = repo.parent().unwrap().join("fase");
    run(&repo, &["worktree", "add", wt.to_str().unwrap(), &sha]);
    let plan = Plan { preparacion: vec!["falla".into()], limpieza: vec![], timeout_segundos: 10, red: false };
    let error = envolver(Some(&plan), &wt, &Guion, &AtomicBool::new(false), &|_, _| Ok(()), true, || -> Result<(), String> { panic!("no debe correr") }).unwrap_err();
    assert!(error.contains("PREPARACION_FALLIDA") && error.contains("detalle del fallo"), "{error}");
    let error = envolver(Some(&plan), &wt, &Guion, &AtomicBool::new(false), &|_, _| Err("SIN_CANARIO".into()), true, || -> Result<(), String> { panic!("no debe correr") }).unwrap_err();
    assert_eq!(error, "SIN_CANARIO");
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

#[cfg(target_os = "macos")]
#[test]
fn sandbox_real_confina_escritura_y_niega_red() {
    let (repo, _, sha) = repo();
    let wt = repo.parent().unwrap().join("fase");
    run(&repo, &["worktree", "add", wt.to_str().unwrap(), &sha]);
    let aislamiento = crate::isolation::aislamiento_nativo();
    let correr = |cmd: &str| {
        let plan = Plan { preparacion: vec![cmd.into()], limpieza: vec![], timeout_segundos: 20, red: false };
        ejecutar(&plan, &wt, aislamiento.as_ref(), &AtomicBool::new(false), false, &|_, _| Ok(()))
    };
    correr("echo ok > dentro.txt && echo ok > \"$TMPDIR/cache\" && test -d \"$BUN_INSTALL_CACHE_DIR\"").unwrap();
    assert!(wt.join("dentro.txt").exists());
    // Ni el repo del usuario ni un hermano del worktree (donde estaría el almacén) son escribibles.
    let fuera = repo.parent().unwrap().join("data/preparacion-aprobaciones.json");
    assert!(correr(&format!("echo x > '{}'", fuera.display())).is_err());
    assert!(!fuera.exists());
    let oyente = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let puerto = oyente.local_addr().unwrap().port();
    assert!(correr(&format!("/usr/bin/nc -z -w 2 127.0.0.1 {puerto}")).is_err());
    let _ = fs::remove_dir_all(repo.parent().unwrap());
}

/// Registra qué se lanzó; el supervisor no devuelve plan, así la misión termina tras una invocación.
#[derive(Default)]
struct Registro(Mutex<Vec<String>>);
impl Aislamiento for Registro {
    fn nombre(&self) -> &'static str { "registro" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let paso = if sol.programa == "/bin/sh" { sol.args[1].clone() } else { sol.programa.clone() };
        self.0.lock().unwrap().push(paso);
        Ok(SalidaAislada { exit_code: 0, stdout: String::new(), stderr: String::new() })
    }
}

#[test]
fn el_ejecutor_falla_cerrado_y_solo_prepara_el_worktree_de_fase() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    use crate::{agents::{ConfigAgentes, EjecutorAgentes}, runner::EjecutorMision};
    use std::sync::Arc;
    let (repo, data, _) = repo();
    fs::write(repo.join("castor.json"), br#"{"preparacion":["preparar"],"limpieza":["limpiar"]}"#).unwrap();
    run(&repo, &["add", "castor.json"]); run(&repo, &["commit", "-m", "pasos"]);
    let sha = run(&repo, &["rev-parse", "HEAD"]);
    let run_id = Uuid::new_v4().to_string();
    let fase = crate::fases_git::FaseWorktree::crear(&data, &repo, &run_id, &sha).unwrap();
    let correr = |worktree: &Path| {
        let manifiesto: crate::mission::ManifiestoMision = serde_json::from_value(serde_json::json!({
            "schema":"orchestor.mission/v1",
            "project":{"id":"p","repo":worktree,"base_commit":sha,"test_command":"true"},
            "objective":"o", "supervisor":"codex", "auditor":"claude",
            "assignments":[{"id":"a","agent":"codex","write_scope":["src/a.rs"]}],
            "authorized_files":["src/a.rs"],
            "budget":{"max_provider_invocations":3,"max_repairs":0,"timeout_per_invocation_ms":1000}
        })).unwrap();
        let base = data.parent().unwrap();
        let config = ConfigAgentes {
            claude_bin: "fake-claude".into(), codex_bin: "fake-codex".into(), agy_bin: "fake-agy".into(),
            home_dir: base.join("home"), codex_home: base.join("codex"), claude_config_dir: base.join("claude"),
            agy_home: base.join("agy"), worktree: worktree.into(),
            permitir_llavero_agy: false,
        };
        let registro = Arc::new(Registro::default());
        let ejecutor = EjecutorAgentes::nuevo(config, manifiesto, vec!["fake-test".into()], false, registro.clone())
            .con_directorio_actividad(Some(data.clone()));
        let resultado = ejecutor.ejecutar(&run_id, "p", "o", &Arc::new(AtomicBool::new(false)));
        let pasos = registro.0.lock().unwrap().clone();
        (resultado, pasos)
    };

    let (resultado, pasos) = correr(fase.ruta());
    assert!(resultado.unwrap_err().contains("PREPARACION_SIN_APROBAR"));
    assert!(pasos.is_empty(), "{pasos:?}");

    let hash = estado(&repo, &sha, Some(&data)).unwrap().hash.unwrap();
    aprobar(&repo, &sha, &hash, &data).unwrap();
    let (resultado, pasos) = correr(fase.ruta());
    assert_eq!(resultado.unwrap().status, "FAILED");
    assert_eq!(pasos, ["preparar", "fake-codex", "limpiar"]);

    // El repo propio del usuario (misión no concurrente) no se prepara.
    let (_, pasos) = correr(&repo);
    assert_eq!(pasos, ["fake-codex"]);
    fase.eliminar_todo(&data);
    let _ = fs::remove_dir_all(data.parent().unwrap());
}

#[test]
fn dependencias_aprobadas_preparan_worktree_del_implementador_sin_filtrar_node_modules_al_diff() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    use crate::{agents::{ConfigAgentes, EjecutorAgentes}, runner::EjecutorMision};
    use std::sync::Arc;
    struct AislamientoDeps(Mutex<Vec<String>>);
    impl Aislamiento for AislamientoDeps {
        fn nombre(&self) -> &'static str { "aislamiento-deps" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            if sol.args.get(1).map(String::as_str) == Some("bun install --frozen-lockfile --ignore-scripts") {
                fs::create_dir_all(sol.cwd.join("node_modules/dep")).unwrap();
                fs::write(sol.cwd.join("node_modules/dep/index.js"), "export const ok = 1;\n").unwrap();
                #[cfg(unix)]
                {
                    fs::create_dir_all(sol.cwd.join("node_modules/.bin")).unwrap();
                    let enlace = sol.cwd.join("node_modules/.bin/dep");
                    if !enlace.exists() {
                        std::os::unix::fs::symlink("../dep/index.js", enlace).unwrap();
                    }
                }
                self.0.lock().unwrap().push("deps".into());
                return Ok(SalidaAislada { exit_code: 0, stdout: String::new(), stderr: String::new() });
            }
            let prompt = sol.args.last().cloned().unwrap_or_default();
            if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"instrucciones_por_agente\":{\"codex-1\":\"edita src/a.js\"}}"}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-codex" {
                assert!(sol.cwd.join("node_modules/dep/index.js").is_file(), "el implementador debe ver node_modules");
                fs::write(sol.cwd.join("src/a.js"), "actualizado\n").unwrap();
                self.0.lock().unwrap().push("implementador".into());
                return Ok(SalidaAislada { exit_code: 0, stdout: r#"{"changed_files":["src/a.js"]}"#.into(), stderr: String::new() });
            }
            if sol.programa == "fake-test" {
                assert!(sol.cwd.join("node_modules/dep/index.js").is_file(), "el candidato debe ver node_modules");
                self.0.lock().unwrap().push("pruebas".into());
                return Ok(SalidaAislada { exit_code: 0, stdout: "passed=1 failed=0".into(), stderr: String::new() });
            }
            if sol.programa == "fake-claude" && prompt.contains("Audita ciclo") {
                assert!(!prompt.contains("node_modules"), "node_modules no debe entrar al diff del auditor");
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/a.js\"]}"}"#.into(),
                    stderr: String::new(),
                });
            }
            Err(format!("programa inesperado: {}", sol.programa))
        }
    }

    let (repo, data, _) = repo();
    fs::remove_file(repo.join("castor.json")).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::write(repo.join("src/a.js"), "base\n").unwrap();
    // Intencionalmente sin .gitignore para verificar que node_modules/ no contamine el alcance ni el diff.
    fs::write(repo.join("package.json"), br#"{"scripts":{"test":"node --test tests/*.test.mjs"},"devDependencies":{"dep":"1.0.0"}}"#).unwrap();
    fs::write(repo.join("package-lock.json"), br#"{"lockfileVersion":3}"#).unwrap();
    run(&repo, &["add", "-A"]);
    run(&repo, &["commit", "-m", "sin gitignore"]);
    let sha = run(&repo, &["rev-parse", "HEAD"]);
    assert!(plan_aprobado(&repo, &sha, Some(&data)).unwrap().is_none());

    aprobar_dependencias(&repo, &sha, &data).unwrap();
    let run_id = Uuid::new_v4().to_string();
    let fase = crate::fases_git::FaseWorktree::crear(&data, &repo, &run_id, &sha).unwrap();
    let manifiesto: crate::mission::ManifiestoMision = serde_json::from_value(serde_json::json!({
        "schema":"orchestor.mission/v1",
        "project":{"id":"p","repo":fase.ruta(),"base_commit":sha,"test_command":"true"},
        "objective":"Actualizar src/a.js", "supervisor":"claude", "auditor":"claude",
        "assignments":[{"id":"codex-1","agent":"codex","write_scope":["src/a.js"]}],
        "authorized_files":["src/a.js"],
        "budget":{"max_provider_invocations":6,"max_repairs":0,"timeout_per_invocation_ms":10000}
    })).unwrap();
    let base = data.parent().unwrap();
    let config = ConfigAgentes {
        claude_bin: "fake-claude".into(), codex_bin: "fake-codex".into(), agy_bin: "fake-agy".into(),
        home_dir: base.join("home"), codex_home: base.join("codex"), claude_config_dir: base.join("claude"),
        agy_home: base.join("agy"), worktree: fase.ruta().into(),
        permitir_llavero_agy: false,
    };
    let iso = Arc::new(AislamientoDeps(Mutex::new(Vec::new())));
    let ejecutor = EjecutorAgentes::nuevo(config, manifiesto, vec!["fake-test".into()], false, iso.clone())
        .con_directorio_actividad(Some(data.clone()));
    let evidencia = ejecutor.ejecutar(&run_id, "p", "Actualizar src/a.js", &Arc::new(AtomicBool::new(false))).unwrap();
    assert_eq!(evidencia.status, "VERIFIED", "{evidencia:?}");
    assert_eq!(evidencia.changed_files, vec!["src/a.js"]);
    let rutas_diff: Vec<&str> = evidencia.file_diffs.iter().map(|d| d.path.as_str()).collect();
    assert_eq!(rutas_diff, vec!["src/a.js"]);
    assert_eq!(*iso.0.lock().unwrap(), vec!["deps", "implementador", "deps", "pruebas"]);

    let commit = fase.confirmar("fase con deps").unwrap();
    let archivos_commit = run(fase.ruta(), &["show", "--pretty=", "--name-only", &commit]);
    assert!(archivos_commit.contains("src/a.js"), "{archivos_commit}");
    assert!(!archivos_commit.contains("node_modules"), "{archivos_commit}");

    fase.eliminar_todo(&data);
    let _ = fs::remove_dir_all(base);
}
