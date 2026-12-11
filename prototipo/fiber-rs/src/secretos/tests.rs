use super::*;

#[test]
fn valida_nombre_valor_y_permiso_exactamente_una_vez() {
    for n in ["A", "a_CLAVE", "PATH", "LD_PRELOAD", "MI_PROXY", "API_BASE_URL", "CODEX_TOKEN"] { assert!(validar_nombre(n).is_err()); }
    assert!(validar_nombre("CLAVE_FALSA_1").is_ok());
    assert!(guardar("CLAVE_FALSA_1", "corta").is_err());
    assert!(guardar("CLAVE_FALSA_1", "falsa\nclave").is_err());
    guardar("CLAVE_FALSA_1", "valor-falso-123").unwrap();
    assert!(aprobar("CLAVE_FALSA_1", "obj", "t1", "pruebas", false).is_err());
    aprobar("CLAVE_FALSA_1", "obj", "t1", "pruebas", true).unwrap();
    assert_eq!(tomar("obj", "otra", "m0").len(), 0);
    assert!(listar().1.iter().any(|x| x.nombre == "CLAVE_FALSA_1"));
    let p = tomar("obj", "t1", "m1");
    assert_eq!(p.len(), 1);
    assert!(format!("{p:?}").contains("[REDACTADO]"));
    assert!(!format!("{p:?}").contains("valor-falso-123"));
    let turno = crate::turno_operador::TurnoOperador { secretos: p.clone(), ..Default::default() };
    assert!(!format!("{turno:?}").contains("valor-falso-123"));
    assert!(tomar("obj", "t1", "m2").is_empty());
    borrar("CLAVE_FALSA_1");
    assert!(contiene("valor-falso-123"));
    terminar("m1");
    assert!(!contiene("valor-falso-123"));
}

#[test]
fn redacta_codificaciones_y_archivos() {
    let valor = "falso/clave+123";
    guardar("CLAVE_FALSA_2", valor).unwrap();
    for forma in formas(valor) { assert!(!redactar(&forma).contains(&forma), "forma no redactada"); }
    let dir = std::env::temp_dir().join(format!("secretos-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("prueba.txt"), format!("dato={valor}")).unwrap();
    assert!(revisar_archivos(&dir, &["prueba.txt".into()]).unwrap_err().starts_with("SECRETO_EN_ARCHIVO:"));
    let mut grande = vec![b'a'; 256 * 1024 - 5];
    grande.extend_from_slice(valor.as_bytes());
    std::fs::write(dir.join("grande.txt"), grande).unwrap();
    assert!(revisar_archivos(&dir, &["grande.txt".into()]).unwrap_err().starts_with("SECRETO_EN_ARCHIVO:"));
    std::fs::remove_dir_all(dir).unwrap();
    borrar("CLAVE_FALSA_2");
}

#[test]
fn no_persiste_valor_en_actividad_evidencia_ni_resultado() {
    use crate::actividad_corrida::{agregar_eventos, PasoActividad};
    use crate::evidence::{guardar_evidencia, EvidenciaCorrida};
    let valor = "falso-persistir-456";
    guardar("CLAVE_FALSA_3", valor).unwrap();
    let dir = std::env::temp_dir().join(format!("secretos-datos-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let paso = PasoActividad { id: "1".into(), tipo: "salida".into(), titulo: valor.into(), subtitulo: None, ruta: None, duracion_ms: None, fallo: false, en_curso: false, cuerpo_tipo: Some("texto".into()), cuerpo: Some(format!("{} {}", valor, STANDARD.encode(valor))), comando: None, codigo_salida: None, rol: None, agente: None, ts: None, truncado: false };
    agregar_eventos(&dir, &run, &[paso]).unwrap();
    let ev = EvidenciaCorrida { file_diffs: vec![], before_capture_id: None, after_capture_id: None, run_id: run.clone(), project_id: "falso".into(), mode: "mission".into(), status: "FAILED".into(), objective: valor.into(), changed_files: vec![], provider_invocations: 0, receipts: vec![], audit_verdict: None, reason: Some(valor.into()), error: Some(STANDARD.encode(valor)), extra: serde_json::json!({"salida":valor}) };
    guardar_evidencia(&dir, &ev).unwrap();
    crate::objetivo_resultado::guardar_resultado(&dir, &ev).unwrap();
    for carpeta in ["objetivos-actividad", "evidence", "objetivos-resultados"] {
        for item in std::fs::read_dir(dir.join(carpeta)).unwrap() {
            let texto = std::fs::read_to_string(item.unwrap().path()).unwrap();
            assert!(!texto.contains(valor) && !texto.contains(&STANDARD.encode(valor)));
        }
    }
    borrar("CLAVE_FALSA_3");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn no_corta_media_clave_ni_renombra_campos_y_limita_proveedores() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    let valor = "falso-limite-0123456789";
    guardar("CLAVE_FALSA_4", valor).unwrap();
    let dir = std::env::temp_dir().join(format!("secretos-corte-{}", uuid::Uuid::new_v4()));
    let paso = crate::actividad_corrida::PasoActividad { id: "1".into(), tipo: "salida".into(), titulo: "t".into(), subtitulo: None, ruta: None, duracion_ms: None, fallo: false, en_curso: false, cuerpo_tipo: Some("texto".into()), cuerpo: Some(format!("{}{valor}", "x".repeat(4090))), comando: None, codigo_salida: None, rol: None, agente: None, ts: None, truncado: false };
    crate::actividad_corrida::agregar_eventos(&dir, "m1", &[paso]).unwrap();
    assert!(!std::fs::read_to_string(dir.join("objetivos-actividad/m1.jsonl")).unwrap().contains("falso-"));
    let repo = dir.join("repo");
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    std::fs::write(repo.join("a.txt"), format!("{}\n{valor}\n", "x".repeat(32 * 1024 - 140))).unwrap();
    assert!(!crate::evidence::diff_fase(&repo, &base).unwrap()[0].patch.contains("falso-"));
    std::fs::write(repo.join("package-lock.json"), format!("{}\n{valor}\n", "x".repeat(45_000))).unwrap();
    let err = crate::evidence::diff_fase_autorizado(&repo, &base, &["package-lock.json".into()]).unwrap_err();
    assert_eq!(err, "SECRETO_EN_ARCHIVO: package-lock.json");
    guardar("CLAVE_FALSA_5", "campo-igual").unwrap();
    let mut json = serde_json::json!({"campo-igual": "campo-igual"});
    redactar_json(&mut json);
    assert_eq!(json["campo-igual"], "[SECRETO:CLAVE_FALSA_5]");
    guardar("OPENAI_API_KEY", "falsa-de-proveedor-1").unwrap();
    assert!(aprobar("OPENAI_API_KEY", "o9", "t9", "implementador", true).is_err());
    aprobar("OPENAI_API_KEY", "o9", "t9", "pruebas", true).unwrap();
    #[cfg(unix)] {
        std::os::unix::fs::symlink("/dev/zero", repo.join("enlace")).unwrap();
        revisar_archivos(&repo, &["enlace".into()]).unwrap();
    }
    for n in ["CLAVE_FALSA_4", "CLAVE_FALSA_5", "OPENAI_API_KEY"] { borrar(n); }
    std::fs::remove_dir_all(dir).unwrap();
}

/// Misión completa con agentes falsos que repiten la clave: nada de la carpeta de datos la conserva.
#[test]
fn mision_completa_no_deja_la_clave_en_ningun_archivo_y_sigue_redactando_si_se_borra() {
    use crate::agents::{ConfigAgentes, EjecutorAgentes};
    use crate::isolation::{Aislamiento, CanalSalida, SalidaAislada, SolicitudAislada};
    use crate::objetivos::{NuevoObjetivo, Politica, TareaInput, Variante};
    use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    const VALOR: &str = "falsa-mision-completa-31337";
    struct Eco { vistos: std::sync::Mutex<Vec<(String, bool)>> }
    impl Aislamiento for Eco {
        fn nombre(&self) -> &'static str { "eco" }
        fn ejecutar(&self, s: &SolicitudAislada) -> Result<SalidaAislada, String> {
            let con_clave = s.env.iter().any(|(n, v)| n == "CLAVE_MISION" && v == VALOR);
            assert!(s.args.iter().all(|a| !a.contains(VALOR)), "la clave nunca va en argumentos ni prompts");
            self.vistos.lock().unwrap().push((s.programa.clone(), con_clave));
            let prompt = s.args.last().cloned().unwrap_or_default();
            // El usuario borra la clave mientras corre la misión.
            if s.programa == "fake-test" { borrar("CLAVE_MISION"); }
            let stdout = if prompt.starts_with("Genera el plan") {
                serde_json::json!({"result": format!(r#"{{"instrucciones_por_agente":{{"codex":"usa {VALOR}"}}}}"#)}).to_string()
            } else if s.programa == "fake-codex" {
                std::fs::create_dir_all(s.cwd.join("src")).unwrap();
                std::fs::write(s.cwd.join("src/a.js"), "cambio inocuo\n").unwrap();
                format!("{{\"text\":\"veo {VALOR}\"}}")
            } else if s.programa == "fake-test" {
                format!("test result: ok. 1 passed; 0 failed; {VALOR} {}", STANDARD.encode(VALOR))
            } else {
                serde_json::json!({"result": format!(r#"{{"verdict":"PASS","reviewed_files":["src/a.js"],"findings":[{{"file":"src/a.js","message":"{VALOR}","severity":"low"}}]}}"#)}).to_string()
            };
            Ok(SalidaAislada { exit_code: 0, stdout, stderr: format!("aviso {VALOR}") })
        }
        fn ejecutar_cancelable_con_lineas(&self, s: &SolicitudAislada, _: &AtomicBool, f: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
            let salida = self.ejecutar(s)?;
            f(CanalSalida::Stdout, &salida.stdout);
            f(CanalSalida::Stderr, &salida.stderr);
            Ok(salida)
        }
    }

    let raiz = std::env::temp_dir().join(format!("secretos-mision-{}", uuid::Uuid::new_v4()));
    let (repo, data) = (raiz.join("repo"), raiz.join("data"));
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let manifiesto = serde_json::json!({
        "schema":"orchestor.mission/v1",
        "project":{"id":"p","repo":repo,"base_commit":base,"test_command":"fake-test"},
        "objective":"objetivo", "supervisor":"claude", "auditor":"claude",
        "assignments":[{"id":"a","agent":"codex","write_scope":["src/a.js"]}],
        "authorized_files":["src/a.js"],
        "budget":{"max_provider_invocations":3,"max_repairs":0}
    });
    let id = uuid::Uuid::new_v4().to_string();
    let mut objetivo = NuevoObjetivo { cuenta_codex: None, cuenta_claude: None, cuenta_agy: None, solicitud_id: id.clone(), titulo: "t".into(),
        politica: Politica::default(),
        tareas: vec![TareaInput { id: "f1".into(), criterio: "c".into(), depende_de: vec![], revision_manual: false, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
            variantes: vec![Variante { agente: "codex".into(), manifiesto: manifiesto.clone() }] }] }.construir();
    objetivo.pausado = false;
    let mut store = JsonObjetivosStore::abrir(&data).unwrap();
    store.crear(&objetivo).unwrap();
    guardar("CLAVE_MISION", VALOR).unwrap();
    aprobar("CLAVE_MISION", &id, "f1", "pruebas", true).unwrap();

    let falso = Arc::new(Eco { vistos: Default::default() });
    let config = ConfigAgentes { claude_bin: "fake-claude".into(), codex_bin: "fake-codex".into(), agy_bin: "fake-agy".into(), home_dir: raiz.join("home"),
        codex_home: raiz.join("codex"), claude_config_dir: raiz.join("claude"), agy_home: raiz.join("agy"), worktree: repo.clone(),
        permitir_llavero_agy: false};
    let ejecutor = EjecutorAgentes::nuevo(config, serde_json::from_value(manifiesto).unwrap(), vec!["fake-test".into()], false, falso.clone())
        .con_directorio_actividad(Some(data.clone()));
    crate::autonomia::paso(&mut store, &ejecutor, &data, &crate::misiones_activas::MisionesActivas::nueva(1)).unwrap();

    let final_ = store.obtener(&id).unwrap();
    assert_eq!(final_.tareas[0].estado, crate::objetivos::EstadoTarea::Verificada, "{}", final_.tareas[0].motivo);
    assert!(!listar().1.iter().any(|p| p.objetivo == id), "el permiso es de un solo uso");
    let vistos = falso.vistos.lock().unwrap();
    assert!(vistos.iter().any(|(programa, con)| programa == "fake-test" && *con), "{vistos:?}");
    assert!(vistos.iter().all(|(programa, con)| programa == "fake-test" || !con), "{vistos:?}");
    let mut pendientes = vec![data.clone()];
    let mut revisados = 0;
    while let Some(dir) = pendientes.pop() {
        for item in std::fs::read_dir(dir).unwrap().flatten() {
            if item.path().is_dir() { pendientes.push(item.path()); continue; }
            let texto = String::from_utf8_lossy(&std::fs::read(item.path()).unwrap()).into_owned();
            assert!(!texto.contains(VALOR) && !texto.contains(&STANDARD.encode(VALOR)), "{}", item.path().display());
            revisados += 1;
        }
    }
    assert!(revisados >= 4, "{revisados}");
    // Terminada la misión y borrada la clave, ya no queda ni en la lista de redacción.
    assert!(!contiene(VALOR));
    drop(store);
    let _ = std::fs::remove_dir_all(raiz);
}
