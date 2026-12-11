use super::*;
use crate::{agents::EjecutorAgentes, fases_git::FaseWorktree, runner::EjecutorMision};

fn preparar_repo_node_e2e(con_dependencias: bool) -> (PathBuf, PathBuf, PathBuf, String) {
    let raiz = std::env::temp_dir().join(format!("fiber-e2e-node-{}", Uuid::new_v4()));
    let repo = raiz.join("repo");
    let data = raiz.join("data");
    fs::create_dir_all(&data).unwrap();
    inicializar_repo_desechable(&repo).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("tests")).unwrap();
    fs::write(repo.join("AGENTS.md"), "Reglas del proyecto\n").unwrap();
    let pkg = if con_dependencias {
        r#"{"name":"e2e-node","scripts":{"test":"node --test tests/*.test.mjs"},"devDependencies":{"dep":"1.0.0"}}"#
    } else {
        r#"{"name":"e2e-node","scripts":{"test":"node --test tests/*.test.mjs"}}"#
    };
    fs::write(repo.join("package.json"), pkg).unwrap();
    if con_dependencias {
        fs::write(repo.join("package-lock.json"), r#"{"lockfileVersion":3}"#).unwrap();
    }
    fs::write(repo.join("src/saludo.mjs"), "export function saludar() { return \"antes\"; }\n").unwrap();
    fs::write(
        repo.join("tests/a.test.mjs"),
        "import test from \"node:test\";\nimport assert from \"node:assert/strict\";\nimport { saludar } from \"../src/saludo.mjs\";\n\ntest(\"saluda con el texto actualizado\", () => {\n  assert.equal(saludar(), \"hola mundo\");\n});\n",
    ).unwrap();
    git_seguro(&repo, &["add", "."]).unwrap();
    git_seguro(&repo, &["commit", "-m", "base con AGENTS.md y node:test"]).unwrap();
    let base = git_seguro(&repo, &["rev-parse", "HEAD"]).unwrap();
    (raiz, repo, data, base)
}

fn config_y_manifiesto(raiz: &Path, worktree: &Path, base: &str) -> (ConfigAgentes, ManifiestoMision) {
    let cfg = ConfigAgentes {
        claude_bin: "fake-claude".into(),
        codex_bin: "fake-codex".into(),
        agy_bin: "fake-agy".into(),
        home_dir: raiz.join("home"),
        codex_home: raiz.join("codex"),
        claude_config_dir: raiz.join("claude"),
        agy_home: raiz.join("agy"),
        worktree: worktree.to_path_buf(),
        permitir_llavero_agy: false,
    };
    let manifiesto: ManifiestoMision = serde_json::from_value(serde_json::json!({
        "schema": "orchestor.mission/v1",
        "project": {
            "id": "p-node",
            "repo": worktree,
            "base_commit": base,
            "test_command": null
        },
        "objective": "Actualizar el saludo para que devuelva hola mundo.",
        "supervisor": "claude",
        "auditor": "claude",
        "assignments": [{
            "id": "codex-1",
            "agent": "codex",
            "write_scope": ["src/saludo.mjs"]
        }],
        "authorized_files": ["src/saludo.mjs"],
        "budget": {
            "max_provider_invocations": 6,
            "max_repairs": 1,
            "timeout_per_invocation_ms": 30000
        }
    })).unwrap();
    (cfg, manifiesto)
}

#[test]
fn fase_completa_node_test_con_aislamiento_de_prueba() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    struct AislamientoFaseNode {
        pruebas_vistas: Mutex<Vec<Vec<String>>>,
        preparaciones: Mutex<usize>,
    }
    impl Aislamiento for AislamientoFaseNode {
        fn nombre(&self) -> &'static str { "fase-node-prueba" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            if sol.args.get(1).map(String::as_str) == Some("bun install --frozen-lockfile --ignore-scripts") {
                fs::create_dir_all(sol.cwd.join("node_modules/dep")).unwrap();
                fs::write(sol.cwd.join("node_modules/dep/index.js"), "export const v = 1;\n").unwrap();
                *self.preparaciones.lock().unwrap() += 1;
                return Ok(SalidaAislada { exit_code: 0, stdout: String::new(), stderr: String::new() });
            }
            let prompt = sol.args.last().cloned().unwrap_or_default();
            if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"instrucciones_por_agente\":{\"codex-1\":\"actualiza src/saludo.mjs\"}}"}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-codex" {
                assert!(sol.cwd.join("node_modules/dep/index.js").is_file());
                fs::write(sol.cwd.join("src/saludo.mjs"), "export function saludar() { return \"hola mundo\"; }\n").unwrap();
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"changed_files":["src/saludo.mjs"]}"#.into(),
                    stderr: String::new(),
                });
            }
            if Path::new(&sol.programa).file_name().and_then(|n| n.to_str()) == Some("node") {
                assert!(!sol.permitir_red);
                assert_eq!(sol.args, vec!["--test", "tests/a.test.mjs"]);
                assert!(sol.cwd.join("AGENTS.md").is_file());
                assert!(sol.cwd.join("node_modules/dep/index.js").is_file());
                assert!(fs::read_to_string(sol.cwd.join("src/saludo.mjs")).unwrap().contains("hola mundo"));
                self.pruebas_vistas.lock().unwrap().push(sol.args.clone());
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: "# tests 1\n# pass 1\n# fail 0\n".into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-claude" && prompt.contains("Audita ciclo") {
                assert!(prompt.contains("Diff real:"));
                assert!(prompt.contains("saludo.mjs"));
                assert!(prompt.contains("passed=1, failed=0"));
                assert!(!prompt.contains("node_modules"));
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/saludo.mjs\"]}"}"#.into(),
                    stderr: String::new(),
                });
            }
            Err(format!("programa inesperado: {} {:?}", sol.programa, sol.args))
        }
    }

    let (raiz, repo, data, base) = preparar_repo_node_e2e(true);
    crate::preparacion::aprobar_dependencias(&repo, &base, &data).unwrap();
    let run_id = Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(&data, &repo, &run_id, &base).unwrap();

    let cmd = crate::contexto_proyecto::comando_pruebas(fase.ruta()).unwrap();
    assert_eq!(cmd, "node --test tests/*.test.mjs");
    let argv = crate::trusted_runner::argv_pruebas(&cmd).unwrap();

    let (cfg, manifiesto) = config_y_manifiesto(&raiz, fase.ruta(), &base);
    let aislamiento = Arc::new(AislamientoFaseNode {
        pruebas_vistas: Mutex::new(Vec::new()),
        preparaciones: Mutex::new(0),
    });
    let ejecutor = EjecutorAgentes::nuevo(cfg, manifiesto, argv, false, aislamiento.clone())
        .con_directorio_actividad(Some(data.clone()));
    let ev = ejecutor.ejecutar(&run_id, "p-node", "Actualizar el saludo", &Arc::new(AtomicBool::new(false))).unwrap();

    assert_eq!(ev.status, "VERIFIED", "{ev:?}");
    assert_eq!(ev.audit_verdict.as_deref(), Some("PASS"));
    assert_eq!(ev.changed_files, vec!["src/saludo.mjs"]);
    let rutas_diff: Vec<&str> = ev.file_diffs.iter().map(|d| d.path.as_str()).collect();
    assert_eq!(rutas_diff, vec!["src/saludo.mjs"]);
    assert_eq!(*aislamiento.preparaciones.lock().unwrap(), 2);
    assert_eq!(*aislamiento.pruebas_vistas.lock().unwrap(), vec![vec!["--test".to_string(), "tests/a.test.mjs".to_string()]]);

    fase.eliminar_todo(&data);
    let _ = fs::remove_dir_all(&raiz);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "requiere sandbox-exec y node"]
fn fase_completa_node_test_con_sandbox_y_node_reales() {
    struct AislamientoHibridoNode;
    impl Aislamiento for AislamientoHibridoNode {
        fn nombre(&self) -> &'static str { "hibrido-node-real" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            let prompt = sol.args.last().cloned().unwrap_or_default();
            if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"instrucciones_por_agente\":{\"codex-1\":\"actualiza src/saludo.mjs\"}}"}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-codex" {
                fs::write(sol.cwd.join("src/saludo.mjs"), "export function saludar() { return \"hola mundo\"; }\n").unwrap();
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"changed_files":["src/saludo.mjs"]}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-claude" && prompt.contains("Audita ciclo") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/saludo.mjs\"]}"}"#.into(),
                    stderr: String::new(),
                });
            }
            crate::isolation::macos::AislamientoMacOs.ejecutar(sol)
        }
    }

    let (raiz, repo, data, base) = preparar_repo_node_e2e(false);
    let run_id = Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(&data, &repo, &run_id, &base).unwrap();

    let cmd = crate::contexto_proyecto::comando_pruebas(fase.ruta()).unwrap();
    assert_eq!(cmd, "node --test tests/*.test.mjs");
    let argv = crate::trusted_runner::argv_pruebas(&cmd).unwrap();

    let (cfg, manifiesto) = config_y_manifiesto(&raiz, fase.ruta(), &base);
    let ejecutor = EjecutorAgentes::nuevo(cfg, manifiesto, argv, true, Arc::new(AislamientoHibridoNode))
        .con_directorio_actividad(Some(data.clone()));
    let ev = ejecutor.ejecutar(&run_id, "p-node", "Actualizar el saludo", &Arc::new(AtomicBool::new(false))).unwrap();

    assert_eq!(ev.status, "VERIFIED", "{ev:?}");
    assert_eq!(ev.audit_verdict.as_deref(), Some("PASS"));
    assert_eq!(ev.changed_files, vec!["src/saludo.mjs"]);

    fase.eliminar_todo(&data);
    let _ = fs::remove_dir_all(&raiz);
}
