use super::*;

#[test]
fn solicitud_antepone_binarios_locales_al_runtime_y_path_heredado() {
    let temp = Temporal::crear();
    let proceso = Proceso { cwd: temp.0.join("frontend"), tipo: Tipo::Bun {
        script: "dev".into(), comando: "vite".into(), vite: true, dependencias: true,
    } };
    let aislamiento = crate::isolation::aislamiento_nativo();
    let cancelar = AtomicBool::new(false);
    let entorno = Entorno { cache_local: false, repo: &temp.0, aislamiento: &*aislamiento,
        cancelar: &cancelar, tiempo_ms: 1000, puertos: [60845, 0, 0, 0] };
    let sol = entorno.solicitud(&proceso, Path::new("/runtime/bin/bun"), vec![], 60845);
    let path = sol.env.iter().find(|(k, _)| k == "PATH").unwrap();
    let mut rutas = std::env::split_paths(&path.1);
    assert_eq!(rutas.next().unwrap(), proceso.cwd.join("node_modules/.bin"));
    assert_eq!(rutas.next().unwrap(), Path::new("/runtime/bin"));
    assert!(!sol.permitir_red);
    assert_eq!(sol.escritura_rw, vec![temp.0.clone()]);
}

#[test]
fn solicitud_pide_al_lanzador_no_abrir_la_ventana_nativa() {
    let temp = Temporal::crear();
    let proceso = Proceso { cwd: temp.0.clone(), tipo: Tipo::Bun {
        script: "quimera:dev".into(), comando: "bun --bun arranque.ts".into(), vite: false, dependencias: true,
    } };
    let aislamiento = crate::isolation::aislamiento_nativo();
    let cancelar = AtomicBool::new(false);
    let entorno = Entorno { cache_local: false, repo: &temp.0, aislamiento: &*aislamiento,
        cancelar: &cancelar, tiempo_ms: 1000, puertos: [60845, 0, 0, 0] };
    let sol = entorno.solicitud(&proceso, Path::new("/runtime/bin/bun"), vec![], 60845);
    for clave in ["QUIMERA_VERIFICACION", "QUIMERA_SIN_TAURI"] {
        assert!(sol.env.iter().any(|(k, v)| k == clave && v == "1"), "falta {clave}");
    }
}

#[test]
fn la_copia_visual_conserva_la_cache_local_sin_copiar_node_modules() {
    let raiz = std::env::temp_dir().join(format!("cache-vista-{}", uuid::Uuid::new_v4()));
    crate::safe_git::inicializar_repo_desechable(&raiz).unwrap();
    fs::write(raiz.join(".gitignore"), ".quimera-deps/\nnode_modules/\n").unwrap();
    fs::write(raiz.join("package.json"), "{}").unwrap();
    fs::create_dir_all(raiz.join(".quimera-deps/bun/react")).unwrap();
    fs::write(raiz.join(".quimera-deps/bun/react/index.js"), "react").unwrap();
    fs::create_dir_all(raiz.join("node_modules/react")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/no/leer", raiz.join(".quimera-deps/bun/enlace")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("react", raiz.join(".quimera-deps/bun/alias")).unwrap();
    con_copia_fase(&raiz, |copia| {
        assert!(!copia.join(".quimera-deps/bun").exists());
        Ok(())
    }).unwrap();
    con_copia_fase_preparada(&raiz, true, |copia| {
        assert_eq!(fs::read_to_string(copia.join(".quimera-deps/bun/react/index.js")).unwrap(), "react");
        assert!(fs::symlink_metadata(copia.join("node_modules/react")).unwrap().is_symlink());
        assert_eq!(copia.join("node_modules/react").canonicalize().unwrap(), raiz.join("node_modules/react").canonicalize().unwrap());
        assert!(fs::symlink_metadata(copia.join(".quimera-deps/bun/enlace")).is_err());
        #[cfg(unix)]
        assert_eq!(fs::read_to_string(copia.join(".quimera-deps/bun/alias/index.js")).unwrap(), "react");
        Ok(())
    }).unwrap();
    fs::remove_dir_all(raiz).unwrap();
}

struct Temporal(PathBuf);
impl Temporal {
    fn crear() -> Self {
        let ruta = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&ruta).unwrap();
        Self(ruta)
    }
}
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn detecta_frontend_en_subcarpeta_y_backend_fastapi() {
    let repo = Temporal::crear();
    for nombre in ["frontend", "backend"] {
        std::fs::create_dir(repo.0.join(nombre)).unwrap();
    }
    std::fs::write(
        repo.0.join("frontend/package.json"),
        r#"{"scripts":{"dev":"vite"}}"#,
    )
    .unwrap();
    std::fs::write(
        repo.0.join("backend/main.py"),
        "from fastapi import Body, Depends, FastAPI\napp = FastAPI()",
    )
    .unwrap();
    let a = Arranque::detectar(&repo.0);
    assert_eq!(a.principal.unwrap().cwd, repo.0.join("frontend"));
    assert!(
        matches!(a.backend.unwrap().tipo, Tipo::Uvicorn { modulo } if modulo == "backend.main:app")
    );
    assert_eq!(
        comandos_diseno(&repo.0).0.as_deref(),
        Some("cd frontend && bun --bun run dev")
    );
    std::fs::remove_file(repo.0.join("frontend/package.json")).unwrap();
    assert_eq!(
        comandos_diseno(&repo.0).0.as_deref(),
        Some("python3 -m uvicorn backend.main:app --host 127.0.0.1 --port 8000")
    );
}

#[test]
fn detecta_backend_bun_y_prioriza_el_lanzador_integral() {
    let repo = Temporal::crear();
    std::fs::create_dir(repo.0.join("backend")).unwrap();
    std::fs::write(
        repo.0.join("backend/package.json"),
        r#"{"scripts":{"start":"bun main.ts"}}"#,
    )
    .unwrap();
    let a = Arranque::detectar(&repo.0);
    assert!(a.principal.is_none());
    assert_eq!(a.backend.unwrap().cwd, repo.0.join("backend"));
    std::fs::write(
        repo.0.join("package.json"),
        r#"{"scripts":{"quimera:dev":"bun iniciar.ts"}}"#,
    )
    .unwrap();
    let a = Arranque::detectar(&repo.0);
    assert!(a.completo);
    assert!(a.backend.is_none());
    assert_eq!(
        comandos_diseno(&repo.0).0.as_deref(),
        Some("bun --bun run quimera:dev")
    );
}

#[test]
fn conserva_la_salida_real_del_backend_que_sale_antes_de_escuchar() {
    struct BackendFallido;
    impl Aislamiento for BackendFallido {
        fn nombre(&self) -> &'static str {
            "simulado"
        }
        fn ejecutar(
            &self,
            sol: &SolicitudAislada,
        ) -> Result<crate::isolation::SalidaAislada, String> {
            assert!(!sol.permitir_red);
            assert_eq!(sol.modo, ModoAislamiento::RecorridoLocal([8123, 0, 0, 0]));
            assert_eq!(sol.args, ["--bun", "run", "dev"]);
            Ok(crate::isolation::SalidaAislada {
                exit_code: 17,
                stdout: "ruido de stdout\n".repeat(1000),
                stderr: format!("$ vite {}\nNo se pudo abrir la base SQLite de la copia.", "ruido\n".repeat(1000)),
            })
        }
    }
    let temp = Temporal::crear();
    let backend = Proceso {
        cwd: temp.0.clone(),
        tipo: Tipo::Bun {
            script: "dev".into(),
            comando: "bun server.ts".into(),
            vite: false,
            dependencias: false,
        },
    };
    let entorno = Entorno {
        cache_local: false,
        repo: &temp.0,
        aislamiento: &BackendFallido,
        cancelar: &AtomicBool::new(false),
        tiempo_ms: 1000,
        puertos: [8123, 0, 0, 0],
    };
    let error = entorno
        .con_proceso::<()>(&backend, "127.0.0.1:8123".parse().unwrap(), |_| {
            panic!("El servicio simulado no puede abrir un puerto")
        })
        .unwrap_err();
    assert!(error.contains("Código de salida 17"));
    assert!(error.contains("base SQLite"));
}

#[test]
fn vite_instalado_no_encontrado_es_fallo_del_motor_pero_un_error_de_codigo_no() {
    struct Fallido(i32);
    impl Aislamiento for Fallido {
        fn nombre(&self) -> &'static str { "simulado" }
        fn ejecutar(&self, _: &SolicitudAislada) -> Result<crate::isolation::SalidaAislada, String> {
            Ok(crate::isolation::SalidaAislada {
                exit_code: self.0, stdout: String::new(),
                stderr: if self.0 == 127 { "vite: command not found" } else { "SyntaxError en App.svelte" }.into(),
            })
        }
    }
    let temp = Temporal::crear();
    fs::create_dir_all(temp.0.join("node_modules/.bin")).unwrap();
    fs::write(temp.0.join("node_modules/.bin/vite"), "instalado").unwrap();
    let proceso = Proceso { cwd: temp.0.clone(), tipo: Tipo::Bun { script: "dev".into(), comando: "vite".into(), vite: true, dependencias: true } };
    for codigo in [127, 1] {
        let entorno = Entorno { cache_local: false, repo: &temp.0, aislamiento: &Fallido(codigo),
            cancelar: &AtomicBool::new(false), tiempo_ms: 1000, puertos: [8123, 0, 0, 0] };
        let error = entorno.con_proceso::<()>(&proceso, "127.0.0.1:8123".parse().unwrap(), |_| panic!("no escucha")).unwrap_err();
        assert!(error.contains(&format!("causa=exit {codigo}")), "{error}");
        assert_eq!(fallo_arranque_motor(&error), codigo == 127, "{error}");
    }
}

#[test]
fn vite_se_ejecuta_directo_con_bun_sin_shebang_node_y_conserva_banderas() {
    let repo = Temporal::crear();
    fs::create_dir_all(repo.0.join("node_modules/vite/bin")).unwrap();
    fs::write(repo.0.join("node_modules/vite/bin/vite.js"), "// vite").unwrap();
    assert_eq!(
        args_bun_script(
            &repo.0,
            &repo.0,
            "dev",
            "vite --host 127.0.0.1 --port ${PORT:-5173}",
            true,
            52832,
        ),
        [
            "--bun",
            "node_modules/vite/bin/vite.js",
            "--host",
            "127.0.0.1",
            "--port",
            "52832",
            "--strictPort",
        ]
    );
    assert_eq!(
        args_bun_script(
            &repo.0,
            &repo.0,
            "dev",
            "bun --bun ./node_modules/.bin/vite --config cliente/vite.config.ts --port ${PORT:-5173}",
            true,
            52832,
        ),
        [
            "--bun",
            "node_modules/vite/bin/vite.js",
            "--config",
            "cliente/vite.config.ts",
            "--host",
            "127.0.0.1",
            "--port",
            "52832",
            "--strictPort",
        ]
    );
    assert_eq!(
        args_bun_script(&repo.0, &repo.0, "dev", "vite --version", true, 60845),
        [
            "--bun",
            "node_modules/vite/bin/vite.js",
            "--version",
            "--host",
            "127.0.0.1",
            "--port",
            "60845",
            "--strictPort",
        ]
    );
    assert!(es_script_vite("bun --bun ./node_modules/.bin/vite --host 127.0.0.1"));
}

#[test]
fn detecta_arranque_ts_en_raiz_cuando_falta_quimera_dev() {
    let repo = Temporal::crear();
    fs::write(
        repo.0.join("package.json"),
        r#"{"scripts":{"dev":"vite --host 127.0.0.1 --port ${PORT:-5173}"},"devDependencies":{"vite":"7.1.4"}}"#,
    )
    .unwrap();
    fs::write(repo.0.join("arranque.ts"), "console.log('ok')").unwrap();
    let a = Arranque::detectar(&repo.0);
    assert!(a.completo);
    assert!(a.backend.is_none());
    assert_eq!(
        comandos_diseno(&repo.0).0.as_deref(),
        Some("bun --bun arranque.ts")
    );
    // Si quimera:dev sí existe en package.json, conserva prioridad sobre arranque.ts.
    fs::write(
        repo.0.join("package.json"),
        r#"{"scripts":{"quimera:dev":"bun iniciar.ts","dev":"vite"}}"#,
    )
    .unwrap();
    assert_eq!(
        comandos_diseno(&repo.0).0.as_deref(),
        Some("bun --bun run quimera:dev")
    );
}

#[test]
fn ignora_quimera_dev_por_defecto_si_aun_no_existe_arranque_ts() {
    let repo = Temporal::crear();
    fs::write(
        repo.0.join("package.json"),
        r#"{"scripts":{"quimera:dev":"bun --bun arranque.ts","dev":"bun --bun ./node_modules/.bin/vite --host 127.0.0.1 --port ${PORT:-5173}"},"devDependencies":{"vite":"7.1.4"}}"#,
    )
    .unwrap();
    // Sin arranque.ts, cae a dev (Vite) en lugar de fallar con archivo inexistente.
    let sin_archivo = Arranque::detectar(&repo.0);
    assert!(!sin_archivo.completo);
    assert_eq!(comandos_diseno(&repo.0).0.as_deref(), Some("bun --bun run dev"));
    // En cuanto el agente crea arranque.ts, usa bun --bun run quimera:dev.
    fs::write(repo.0.join("arranque.ts"), "console.log('ok')").unwrap();
    let con_archivo = Arranque::detectar(&repo.0);
    assert!(con_archivo.completo);
    assert_eq!(
        comandos_diseno(&repo.0).0.as_deref(),
        Some("bun --bun run quimera:dev")
    );
}

#[test]
fn avisa_que_falta_arranque_ts_y_solo_con_el_hay_lanzador() {
    let repo = Temporal::crear();
    fs::write(repo.0.join("package.json"),
        r#"{"scripts":{"quimera:dev":"bun --bun arranque.ts","dev":"vite"}}"#).unwrap();
    fs::create_dir(repo.0.join("backend")).unwrap();
    fs::write(repo.0.join("backend/server.ts"), "").unwrap();
    assert!(!tiene_lanzador(&repo.0));
    let aviso = con_app(&repo.0, &AtomicBool::new(false), 1_000, |_, _| Ok(())).unwrap_err();
    assert!(aviso.contains("backend sin comando") && aviso.contains("arranque.ts, pero ese archivo todavía no existe"), "{aviso}");
    fs::write(repo.0.join("arranque.ts"), "").unwrap();
    assert!(tiene_lanzador(&repo.0));
}

#[test]
fn la_espera_de_arranque_se_extiende_mientras_el_backend_compila() {
    use std::time::{Duration, Instant};
    let inicio = Instant::now();
    assert_eq!(limite_arranque(inicio, None), inicio + Duration::from_secs(15));
    let a_los_60 = inicio + Duration::from_secs(60);
    assert_eq!(limite_arranque(inicio, Some(a_los_60)), a_los_60 + Duration::from_secs(20));
    let tarde = inicio + Duration::from_secs(400);
    assert_eq!(limite_arranque(inicio, Some(tarde)), inicio + Duration::from_secs(300));
    assert!(compila_en_log("   Compiling axum-core v0.5.6"));
    assert!(compila_en_log("    Finished `dev` profile [unoptimized] target(s) in 41s"));
    assert!(!compila_en_log("error: could not compile `servidor`"));
    assert!(!compila_en_log("listening on 127.0.0.1:8787"));
}
