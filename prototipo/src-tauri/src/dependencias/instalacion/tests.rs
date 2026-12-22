use super::*;
use fiber_rs::{
    agents::ConfigAgentes,
    fases_git::FaseWorktree,
    isolation::{Aislamiento, SalidaAislada, SolicitudAislada},
    safe_git::{git_seguro, inicializar_repo_desechable},
};
use std::sync::Mutex;

struct Simulado {
    autorizado: bool,
    lock_ilegible: bool,
    cambia_gitignore: bool,
    escenario: &'static str,
    fallo: usize,
    eventos: Mutex<Vec<String>>,
}

// El motor instala con el intérprete de cada sistema.
const INTERPRETE: &str = if cfg!(windows) { "cmd" } else { "/bin/sh" };

impl Aislamiento for Simulado {
    fn nombre(&self) -> &'static str {
        "dependencias-simuladas"
    }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let mut eventos = self.eventos.lock().unwrap();
        let mut salida = SalidaAislada {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        };
        if sol.programa == INTERPRETE && sol.args.get(2).is_some_and(|a| a == "canary") {
            assert!(!sol.permitir_red);
            let tmp = Path::new(&sol.args[4]);
            assert_eq!(tmp.canonicalize().unwrap(), tmp);
            fs::write(tmp.join("canary"), "").unwrap();
            eventos.push("canario".into());
            salida.stdout = "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into();
        } else if sol.programa == INTERPRETE && sol.args.iter().any(|a| a.contains("bun install")) {
            assert!(sol.permitir_red);
            assert!(sol.args[1].contains("--ignore-scripts"));
            assert!(!sol.args[1].contains("--frozen-lockfile"));
            assert!(sol.cwd.join("package.json").is_file());
            eventos.push("instalar".into());
            if self.fallo == eventos.iter().filter(|e| *e == "instalar").count() {
                salida.exit_code = 1;
                salida.stderr = "No hay conexión al registro de paquetes".into();
            } else {
                fs::create_dir_all(sol.cwd.join("node_modules/react")).unwrap();
                fs::create_dir_all(sol.cwd.join(".quimera-deps/bun")).unwrap();
                fs::write(sol.cwd.join(".quimera-deps/bun/cache"), "cache").unwrap();
                if self.escenario != "sin_regenerar" {
                    fs::write(
                        sol.cwd.join("bun.lock"),
                        "lock generado por el ejecutor simulado",
                    ).unwrap();
                }
                if self.escenario == "ajeno" {
                    fs::write(sol.cwd.join("ajeno.txt"), "creado al instalar").unwrap();
                }
                if self.escenario == "manifiesto" || (self.escenario == "reparacion_manifiesto" && eventos.iter().filter(|e| *e == "instalar").count() == 1) {
                    fs::write(sol.cwd.join("package.json"), r#"{"name":"normalizado"}"#).unwrap();
                }
                if self.escenario == "lock_distinto" && eventos.iter().filter(|e| *e == "instalar").count() == 2 {
                    fs::write(sol.cwd.join("bun.lock"), "regenerado distinto en el candidato").unwrap();
                }
            }
        } else if sol.programa == "bun" {
            assert!(!sol.permitir_red);
            assert_eq!(sol.cwd.join("node_modules/react").is_dir(), self.autorizado);
            eventos.push("pruebas".into());
            if matches!(self.escenario, "canario" | "tmpdir" | "coverage" | "tmpdir_borrado") {
                let tmp = Path::new(&sol.env.iter().find(|(k, _)| k == "TMPDIR").unwrap().1);
                assert_eq!(tmp, sol.cwd.join(".fiber-tmp"));
                assert_eq!(tmp.canonicalize().unwrap(), tmp);
                if self.escenario != "canario" {
                    // Variante sin listener para entornos que prohíben abrir sockets locales.
                    fs::write(tmp.join("canary"), "").unwrap();
                }
                assert!(tmp.join("canary").is_file());
                fs::write(tmp.join("resultado-temporal"), "temporal de pruebas").unwrap();
                if self.escenario == "coverage" {
                    fs::create_dir_all(sol.cwd.join("coverage")).unwrap();
                    fs::write(sol.cwd.join("coverage/x"), "cobertura").unwrap();
                }
                if self.escenario == "tmpdir_borrado" {
                    fs::remove_dir_all(tmp).unwrap();
                }
            }
            if self.escenario == "lock_editado" {
                fs::write(sol.cwd.join("bun.lock"), "edición posterior a instalar").unwrap();
            }
            salida.stdout = "1 pass\n0 fail".into();
            if self.escenario == "reparacion_manifiesto" && eventos.iter().filter(|e| *e == "pruebas").count() == 1 {
                salida.exit_code = 1;
                salida.stdout = "0 pass\n1 fail".into();
            }
        } else {
            let prompt = sol.args.last().unwrap();
            if prompt.starts_with("Genera el plan") {
                salida.stdout = serde_json::json!({"result":r#"{"instrucciones_por_agente":{"uno":"Construir app"}}"#}).to_string();
            } else if sol.programa == "fake-codex" {
                eventos.push("implementar".into());
                assert_eq!(
                    prompt.contains("No escribas lockfiles a mano"),
                    self.autorizado
                );
                fs::write(
                    sol.cwd.join("package.json"),
                    r#"{"name":"mini","dependencies":{"react":"19.0.0"}}"#,
                )
                .unwrap();
                if matches!(self.escenario, "canario" | "tmpdir" | "coverage" | "tmpdir_borrado") {
                    fs::create_dir_all(sol.cwd.join("src")).unwrap();
                    fs::write(sol.cwd.join("src/App.tsx"), "export const App = () => <h1>Mini Tickets</h1>;\n").unwrap();
                    fs::write(sol.cwd.join("app.test.ts"), "import { test, expect } from 'bun:test';\ntest('app', () => expect(1).toBe(1));\n").unwrap();
                }
                if self.escenario == "reparacion_manifiesto" && eventos.iter().filter(|e| *e == "implementar").count() > 1 {
                    fs::write(sol.cwd.join("package.json"), r#"{"name":"reparado","dependencies":{"react":"19.0.0"}}"#).unwrap();
                }
                if self.cambia_gitignore {
                    fs::write(sol.cwd.join(".gitignore"), "secreto.txt\n").unwrap();
                }
                if self.lock_ilegible {
                    fs::write(sol.cwd.join("bun.lock"), "esto no es un lockfile").unwrap();
                }
                salida.stdout = r#"{"changed_files":["package.json"]}"#.into();
            } else {
                eventos.push("auditar".into());
                if self.autorizado {
                    assert!(sol.cwd.join("node_modules/react").is_dir());
                    assert_eq!(
                        fs::read_to_string(sol.cwd.join("bun.lock")).unwrap(),
                        "lock generado por el ejecutor simulado"
                    );
                }
                let revisados = if matches!(self.escenario, "canario" | "tmpdir" | "coverage" | "tmpdir_borrado") {
                    vec!["package.json", "src/App.tsx", "app.test.ts", "bun.lock"]
                } else { vec!["package.json", "bun.lock"] };
                salida.stdout = serde_json::json!({"result": serde_json::json!({"verdict":"PASS", "reviewed_files":revisados, "findings":[]}).to_string()}).to_string();
            }
        }
        Ok(salida)
    }
}

fn correr(autorizado: bool, lock_ilegible: bool, fallo: usize) -> (EvidenciaCorrida, Vec<String>) {
    correr_con_gitignore(autorizado, lock_ilegible, fallo, false)
}

fn correr_con_gitignore(
    autorizado: bool,
    lock_ilegible: bool,
    fallo: usize,
    cambia_gitignore: bool,
) -> (EvidenciaCorrida, Vec<String>) {
    correr_escenario(autorizado, lock_ilegible, fallo, cambia_gitignore, "normal")
}

fn correr_escenario(
    autorizado: bool,
    lock_ilegible: bool,
    fallo: usize,
    cambia_gitignore: bool,
    escenario: &'static str,
) -> (EvidenciaCorrida, Vec<String>) {
    let tmp = std::env::temp_dir().join(format!("instalar-app-{}", uuid::Uuid::new_v4()));
    let repo = tmp.join("repo");
    let data = tmp.join("datos/fiber");
    inicializar_repo_desechable(&repo).unwrap();
    let ignore_base = "# Reglas del proyecto\n*.log\n";
    fs::write(repo.join(".gitignore"), ignore_base).unwrap();
    git_seguro(&repo, &["add", ".gitignore"]).unwrap();
    git_seguro(&repo, &["commit", "-m", "Base de prueba con reglas de ignorar"]).unwrap();
    let base = fiber_rs::safe_git::head_sha(&repo).unwrap();
    fs::create_dir_all(&data).unwrap();
    let tmp = tmp.canonicalize().unwrap();
    let repo = repo.canonicalize().unwrap();
    let data = data.canonicalize().unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    let ruta_fase = fase.ruta().canonicalize().unwrap();
    let exclude = repo.join(".git/info/exclude");
    let exclude_antes = fs::read(&exclude).unwrap();
    let permiso = crate::dependencias::ruta_permiso(&repo, &data).unwrap();
    crate::dependencias::guardar_permiso(
        &permiso,
        &crate::dependencias::Permiso {
            automatico: autorizado,
            hash_generado: None,
        },
    )
    .unwrap();
    let alcance = if matches!(escenario, "canario" | "tmpdir" | "coverage" | "tmpdir_borrado") {
        vec!["package.json", "src/App.tsx", "app.test.ts"]
    } else if autorizado && !(lock_ilegible && escenario == "normal") { vec!["package.json"] } else { vec!["package.json", "bun.lock"] };
    let m: ManifiestoMision = serde_json::from_value(serde_json::json!({
        "schema":"orchestor.mission/v1", "project":{"id":"mini","repo":ruta_fase,"base_commit":base,"test_command":"bun test"},
        "objective":"Construir app", "assignments":[{"id":"uno","agent":"codex","write_scope":alcance}],
        "authorized_files": alcance, "budget":{"max_provider_invocations":12,"max_repairs":4}
    })).unwrap();
    let config = ConfigAgentes {
        claude_bin: "fake-claude".into(),
        codex_bin: "fake-codex".into(),
        agy_bin: "fake-agy".into(),
        home_dir: tmp.clone(),
        codex_home: tmp.join("codex"),
        claude_config_dir: tmp.join("claude"),
        agy_home: tmp.join("agy"),
        worktree: ruta_fase.clone(),
        permitir_llavero_agy: false,
    };
    let simulado = Arc::new(Simulado {
        autorizado,
        lock_ilegible,
        cambia_gitignore,
        escenario,
        fallo,
        eventos: Mutex::default(),
    });
    let usar = usar_preparador(&ruta_fase, &m.project.base_commit, &data).unwrap();
    assert_eq!(usar, autorizado);
    let aislamiento: Arc<dyn Aislamiento> = if usar {
        Arc::new(EntornoAutomatico {
            nativo: simulado.clone(),
            alcance: m.authorized_files.clone(),
        })
    } else {
        simulado.clone()
    };
    let mut ejecutor = EjecutorAgentes::nuevo(
        config,
        m.clone(),
        vec!["bun".into(), "test".into()],
        escenario == "canario",
        aislamiento,
    );
    if usar {
        ejecutor = ejecutor.con_preparador_dependencias(Arc::new(preparar));
    }
    let evidencia = ejecutor
        .ejecutar(
            &run,
            "mini",
            "Construir app",
            &Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
    let eventos = simulado.eventos.lock().unwrap().clone();
    if matches!(escenario, "canario" | "tmpdir" | "coverage" | "tmpdir_borrado") {
        use fiber_rs::objetivos::{EstadoTarea, NuevoObjetivo};
        use fiber_rs::objetivos_store::{ObjetivosStore, StorePorOperacion};
        // Despachar otra fase completa por el trabajador para recorrer aplicar_resultado.
        let mut original = m.clone();
        original.project.repo = repo.to_string_lossy().into_owned();
        let entrada: NuevoObjetivo = serde_json::from_value(serde_json::json!({
            "solicitud_id": uuid::Uuid::new_v4().to_string(), "titulo":"Mini Tickets",
            "politica":{"modo":"autonomo_controlado", "concurrencia_maxima_fases":2,
                "intentos_por_agente":3,"intentos_totales":6,"sustituciones":0,"estancamiento":2},
            "tareas":[{"id":"fase","criterio":"Construir app","variantes":[{
                "agente":"codex","manifiesto":original
            }]}]
        })).unwrap();
        let mut obj = entrada.construir();
        obj.pausado = false;
        obj.tareas[0].estado = EstadoTarea::Pendiente;
        obj.tareas[0].intento_aprobado = true;
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&obj).unwrap();
        assert!(fiber_rs::autonomia::paso_objetivo(&mut store, &ejecutor, &data,
            &fiber_rs::misiones_activas::MisionesActivas::nueva(2), &obj.id).unwrap());
        let verificada = store.obtener(&obj.id).unwrap();
        let tarea = &verificada.tareas[0];
        assert_eq!(tarea.estado, EstadoTarea::Verificada, "{}", tarea.motivo);
        assert_eq!(tarea.intentos, 1, "Un PASS no debe consumir reintentos");
        assert!(tarea.commit_fase.is_some());
        let ev = fiber_rs::objetivo_resultado::leer_resultado(&data, tarea.mision.as_deref().unwrap(), &original)
            .unwrap().unwrap();
        assert_eq!(ev.extra["archivos_instalacion"], serde_json::json!(["bun.lock"]));
        assert!(fiber_rs::fases_integracion::es_integracion_de_fase(&store, &obj.id, "fase"));
        let integrada = fiber_rs::fases_integracion::integrar_fase(&mut store, &data, &obj.id, "fase").unwrap();
        assert!(integrada.tareas[0].integrada_en.is_some());
        assert_eq!(fs::read_to_string(repo.join("bun.lock")).unwrap(), "lock generado por el ejecutor simulado");
    }
    if autorizado && fallo == 0 && !cambia_gitignore && matches!(escenario, "normal" | "manifiesto" | "canario" | "tmpdir" | "coverage" | "tmpdir_borrado") {
        assert_eq!(evidencia.status, "VERIFIED", "{:?}", evidencia.error);
        let exclusiones = fs::read_to_string(&exclude).unwrap();
        assert!(exclusiones.starts_with(std::str::from_utf8(&exclude_antes).unwrap()));
        assert!(exclusiones.lines().any(|linea| linea == "node_modules/"));
        assert!(exclusiones.lines().any(|linea| linea == ".quimera-deps/"));
        assert!(!evidencia.file_diffs.iter().any(|d| d.path.starts_with("node_modules/")));
        assert!(fase.ruta().join("node_modules/react").is_dir());
        assert_eq!(
            fs::read_to_string(fase.ruta().join("bun.lock")).unwrap(),
            "lock generado por el ejecutor simulado"
        );
        assert!(evidencia.file_diffs.iter().any(|d| d.path == "bun.lock"));
        let snapshot: fiber_rs::evidence::SnapshotAuditoria =
            serde_json::from_value(evidencia.extra["audit_snapshot"].clone()).unwrap();
        let alcance: Vec<String> = serde_json::from_value(evidencia.extra["audit_scope"].clone()).unwrap();
        snapshot.exigir(&ruta_fase, &alcance).unwrap();
        let commit = fase.confirmar("Fase simulada").unwrap();
        assert_eq!(git_seguro(&ruta_fase, &["rev-parse", "HEAD^{tree}"]).unwrap(), snapshot.arbol);
        assert_eq!(git_seguro(&ruta_fase, &["show", &format!("{commit}:bun.lock")]).unwrap(), "lock generado por el ejecutor simulado");
        let confirmados = git_seguro(&ruta_fase, &["ls-tree", "-r", "--name-only", &commit]).unwrap();
        assert!(!confirmados.lines().any(|ruta| ruta.starts_with("coverage/") || ruta.starts_with(".fiber-tmp/") || ruta.starts_with(".quimera-deps/") || ruta.starts_with("node_modules/")));
    }
    if !cambia_gitignore {
        assert_eq!(fs::read_to_string(ruta_fase.join(".gitignore")).unwrap(), ignore_base);
    }
    if !autorizado {
        assert_eq!(fs::read(&exclude).unwrap(), exclude_antes);
    }
    fase.eliminar_todo(&data);
    fs::remove_dir_all(tmp).unwrap();
    (evidencia, eventos)
}

#[test]
fn fase_bun_autorizada_con_canarios_y_tmpdir_llega_a_verified_y_confirma_lock() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, false, 0, false, "canario");
    assert_eq!(ev.status, "VERIFIED", "{:?}", ev.error);
    assert_eq!(eventos, ["implementar", "canario", "instalar", "canario", "instalar", "canario", "pruebas", "auditar"]);
}

#[test]
fn cache_sin_seguimiento_creada_por_pruebas_no_se_confirma_y_llega_a_verificada() {
    if compatibilidad() { return; }
    let (ev, _) = correr_escenario(true, false, 0, false, "coverage");
    assert_eq!(ev.status, "VERIFIED", "{ev:?}");
    assert!(!ev.changed_files.iter().any(|ruta| ruta.starts_with("coverage/")));
}

#[test]
fn corredor_que_elimina_su_tmpdir_llega_a_verificada() {
    if compatibilidad() { return; }
    let (ev, _) = correr_escenario(true, false, 0, false, "tmpdir_borrado");
    assert_eq!(ev.status, "VERIFIED", "{ev:?}");
}

#[test]
fn reparacion_edita_manifiesto_normalizado_y_reinstala_sin_reescribirlo() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, false, 0, false, "reparacion_manifiesto");
    assert_eq!(ev.status, "VERIFIED", "{ev:?}");
    assert_eq!(eventos.iter().filter(|e| *e == "implementar").count(), 2);
    assert_eq!(eventos.iter().filter(|e| *e == "instalar").count(), 4);
    assert!(ev.file_diffs.iter().any(|d| d.path == "package.json"));
}

#[test]
fn fase_bun_autorizada_con_temporales_simulados_confirma_solo_el_arbol_auditado() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, false, 0, false, "tmpdir");
    assert_eq!(ev.status, "VERIFIED", "{:?}", ev.error);
    assert_eq!(eventos, ["implementar", "instalar", "instalar", "pruebas", "auditar"]);
}

#[test]
fn archivo_ajeno_creado_por_instalacion_no_amplia_el_alcance() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, false, 0, false, "ajeno");
    assert!(!eventos.iter().any(|e| e == "auditar"));
    assert!(ev.error.unwrap().contains("ajeno.txt"));
}

#[test]
fn candidato_debe_reproducir_el_lock_generado_en_la_fase() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, false, 0, false, "lock_distinto");
    assert!(!eventos.iter().any(|e| e == "auditar"));
    assert!(ev.error.unwrap().contains("bun.lock"));
}

#[test]
fn lock_editado_despues_de_instalar_se_rechaza() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, false, 0, false, "lock_editado");
    assert!(!eventos.iter().any(|e| e == "auditar"));
    assert!(ev.error.unwrap().contains("CANDIDATE_CHANGED_DURING_TESTS"));
}

#[test]
fn lock_manual_que_no_regenera_la_instalacion_sigue_fuera_del_alcance() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, true, 0, false, "sin_regenerar");
    assert!(!eventos.iter().any(|e| e == "auditar"));
    assert!(ev.error.unwrap().contains("bun.lock"));
}

#[test]
fn manifiesto_normalizado_por_instalacion_conserva_su_contenido_exacto() {
    if compatibilidad() { return; }
    let (ev, eventos) = correr_escenario(true, false, 0, false, "manifiesto");
    assert_eq!(eventos.last().map(String::as_str), Some("auditar"));
    assert!(!ev.error.unwrap_or_default().contains("fuera del alcance"));
}

#[test]
fn instalacion_autorizada_con_alcance_acotado_llega_a_la_auditoria_sin_cambiar_gitignore() {
    if compatibilidad() { return; }
    let (evidencia, eventos) = correr(true, false, 0);
    assert_eq!(eventos.last().map(String::as_str), Some("auditar"));
    assert!(!evidencia.file_diffs.iter().any(|d| d.path == ".gitignore"));
    assert!(!evidencia.error.as_deref().unwrap_or_default().contains("fuera del alcance"));
}

#[test]
fn gitignore_cambiado_por_el_agente_sin_autorizacion_sigue_rechazado() {
    if compatibilidad() { return; }
    let (evidencia, eventos) = correr_con_gitignore(true, false, 0, true);
    assert!(!eventos.iter().any(|e| e == "auditar"));
    let error = evidencia.error.unwrap();
    assert!(error.contains(".gitignore"), "{error}");
}

#[test]
fn instala_en_la_fase_y_el_candidato_antes_de_probar_y_auditar() {
    if compatibilidad() { return; }
    let (_, eventos) = correr(true, false, 0);
    assert_eq!(
        eventos,
        ["implementar", "instalar", "instalar", "pruebas", "auditar"]
    );
}

#[test]
fn sin_autorizacion_no_genera_plan_ni_instala() {
    if compatibilidad() { return; }
    let (_, eventos) = correr(false, false, 0);
    assert_eq!(eventos, ["implementar", "pruebas", "auditar"]);
}

#[test]
fn regenera_el_lock_ilegible_sin_reparaciones() {
    if compatibilidad() { return; }
    let (_, eventos) = correr(true, true, 0);
    assert_eq!(
        eventos,
        ["implementar", "instalar", "instalar", "pruebas", "auditar"]
    );
}

#[test]
fn falla_la_preparacion_sin_pruebas_auditoria_ni_reparaciones() {
    if compatibilidad() { return; }
    let (evidencia, eventos) = correr(true, false, 1);
    assert_eq!(eventos, ["implementar", "instalar"]);
    assert_eq!(evidencia.reason.as_deref(), Some("PREPARACION_FALLIDA"));
    let error = evidencia.error.unwrap();
    assert!(
        error.contains("No se pudieron instalar las dependencias:"),
        "{error}"
    );
    assert!(error.contains("No hay conexión"), "{error}");
}

#[test]
fn el_adaptador_automatico_reutiliza_la_cache_de_cargo_y_conserva_las_pruebas_sin_red() {
    if compatibilidad() { return; }
    let repo = std::env::temp_dir().join(format!("cache-pruebas-{}", uuid::Uuid::new_v4()));
    inicializar_repo_desechable(&repo).unwrap();
    fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname='mini'\nversion='0.1.0'\n",
    )
    .unwrap();
    let sol = SolicitudAislada {
        limpiar_descendientes: false,
        programa: "cargo".into(),
        args: vec!["test".into()],
        cwd: repo.clone(),
        lectura_rx: vec![repo.clone()],
        escritura_rw: vec![repo.clone()],
        denegadas: vec![],
        permitir_red: false,
        permitir_llavero_agy: false,
        modo: ModoAislamiento::ContenedorEstricto,
        env: vec![(
            "TMPDIR".into(),
            repo.join(".fiber-tmp").to_string_lossy().into_owned(),
        )],
        timeout_ms: None,
        silence_timeout_ms: None,
    };
    let adaptador = EntornoAutomatico {
        nativo: Arc::from(aislamiento_nativo()),
        alcance: vec!["**".into()],
    };
    let adaptada = adaptador.solicitud(&sol).unwrap();
    assert_eq!(adaptada.programa, "cargo");
    assert_eq!(adaptada.args, ["test", "--offline"]);
    assert!(!adaptada.permitir_red);
    assert!(
        adaptada.env.contains(&(
            "CARGO_HOME".into(),
            repo.join(".quimera-deps/cargo")
                .to_string_lossy()
                .into_owned()
        ))
    );
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn el_fallo_al_instalar_en_el_candidato_tampoco_gasta_reparaciones() {
    if compatibilidad() { return; }
    let (evidencia, eventos) = correr(true, false, 2);
    assert_eq!(eventos, ["implementar", "instalar", "instalar"]);
    assert_eq!(evidencia.reason.as_deref(), Some("PREPARACION_FALLIDA"));
    assert!(
        evidencia
            .error
            .unwrap()
            .contains("No se pudieron instalar las dependencias:")
    );
}

// Aísla la bandera heredada del resto de pruebas, que verifican el comportamiento nuevo.
fn compatibilidad() -> bool {
    if fiber_rs::dependencias_stack::instalacion_en_fase() { return false; }
    let hilo = std::thread::current();
    let salida = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", hilo.name().unwrap(), "--nocapture"])
        .env("QUIMERA_INSTALACION_EN_FASE", "1").output().unwrap();
    assert!(salida.status.success(), "{}\n{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr));
    true
}
