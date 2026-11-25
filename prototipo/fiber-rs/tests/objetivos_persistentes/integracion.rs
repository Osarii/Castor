use super::ayuda::*;
use super::recuperacion::crear_manifiesto_multi_archivos;
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use serde_json::json;
use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::mission::{AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto};
use fiber_rs::planificacion_fases::FasePrevista;
use fiber_rs::autonomia::{comando, paso, paso_objetivo};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivo_fases::crear_por_fases;
use fiber_rs::objetivo_reinicio::{recuperar, recuperar_objetivo};
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore, StorePorOperacion};
use fiber_rs::runner::EjecutorMision;
use uuid::Uuid;

#[test]
fn empalme_proponer_y_aplicar_division_real() {
    let dir = std::env::temp_dir().join(format!("castor-test-div-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let m = crear_manifiesto_multi_archivos(
        "p-div",
        vec!["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"],
    );
    let obj = NuevoObjetivo {
        cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
        solicitud_id: sid.clone(),
        titulo: "Objetivo Divisible".into(),
        politica: Politica::default(),
        tareas: vec![TareaInput {
            id: "principal".into(),
            criterio: "Implementar modularmente".into(),
            depende_de: Vec::new(),
            variantes: vec![Variante {
                agente: "codex".into(),
                manifiesto: serde_json::to_value(m).unwrap(),
            }],
            revision_manual: false,
            archivos_aceptacion: vec!["tests/aceptacion.test.js".into()],
            prueba_aceptacion: None, cuenta: None,
        }],
    };

    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Proponer división en 2 grupos
    let prop = comando(
        &dir,
        ejecutor.clone(),
        "proponer_division",
        json!({
        "id": sid,
        "tarea": "principal",
        "revision": 0,
        "grupos": 2
        }),
    )
    .unwrap();

    let huella = prop["huella"].as_str().unwrap().to_string();
    assert_ne!(huella, fiber_rs::contracts::sha256_hex("division-vacia"));
    assert_eq!(prop["subtareas"].as_array().unwrap().len(), 1);
    assert_eq!(prop["subtareas"][0]["id"], "principal-r0-p1");
    assert!(!prop["archivos_para_el_cierre"]
        .as_array()
        .unwrap()
        .is_empty());

    // Intentar aplicar con huella incorrecta debe fallar
    let err_huella = comando(
        &dir,
        ejecutor.clone(),
        "aplicar_division",
        json!({
        "id": sid,
        "tarea": "principal",
        "revision": 0,
        "huella": "huella_falsa_12345",
        "subtareas": prop["subtareas"],
        }),
    );
    assert!(err_huella.is_err());

    // Aplicar con huella legítima
    let aplicado = comando(
        &dir,
        ejecutor.clone(),
        "aplicar_division",
        json!({
        "id": sid,
        "tarea": "principal",
        "revision": 0,
        "huella": huella,
        "subtareas": prop["subtareas"],
        }),
    )
    .unwrap();

    assert_eq!(aplicado["revision_plan"], 1);
    assert_eq!(aplicado["tareas"].as_array().unwrap().len(), 2);
    assert_eq!(aplicado["tareas"][0]["entrada"]["id"], "principal-r0-p1");
    assert_eq!(aplicado["tareas"][1]["entrada"]["id"], "principal");
    assert_eq!(
        aplicado["tareas"][1]["entrada"]["depende_de"][0],
        "principal-r0-p1"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_comprobar_proveedores_y_plan_host() {
    let dir = std::env::temp_dir().join(format!("castor-test-diag-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Comprobar proveedores
    let diag_prov = comando(&dir, ejecutor.clone(), "comprobar_proveedores", json!({})).unwrap();
    assert!(diag_prov.get("codex").is_some());
    assert!(diag_prov.get("claude").is_some());
    assert!(diag_prov.get("antigravity").is_some());
    assert!(diag_prov.get("git_confiable").is_some());
    assert!(diag_prov.get("detalles").is_some());

    // Comprobar plan host con id
    let plan_host = comando(
        &dir,
        ejecutor.clone(),
        "comprobar_plan_host",
        json!({ "id": sid }),
    )
    .unwrap();
    assert!(plan_host.get("host_ok").is_some());
    assert!(plan_host.get("proveedores").is_some());
    assert!(plan_host.get("observaciones_host").is_some());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_registrar_validacion_host() {
    let dir = std::env::temp_dir().join(format!("castor-test-hostval-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Registrar observación válida
    let res = comando(
        &dir,
        ejecutor.clone(),
        "registrar_validacion_host",
        json!({
        "id": sid,
        "observacion": {
            "comprobacion": "recuperacion",
            "aprobada": true,
            "notas": "Recuperación tras cierre probada correctamente"
        }
        }),
    )
    .unwrap();

    assert_eq!(res["observaciones_host"].as_array().unwrap().len(), 1);
    assert_eq!(res["observaciones_host"][0]["comprobacion"], "recuperacion");
    assert_eq!(res["observaciones_host"][0]["aprobada"], true);

    // Intentar registrar con caracteres de control debe fallar
    let err_control = comando(
        &dir,
        ejecutor.clone(),
        "registrar_validacion_host",
        json!({
        "id": sid,
        "observacion": {
            "comprobacion": "continuidad",
            "aprobada": false,
            "notas": "Texto con control \u{0007} inválido"
        }
        }),
    );
    assert!(err_control.is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_objetivo_horario_ventanas_utc_y_espera_sin_fallar() {
    let dir = std::env::temp_dir().join(format!("castor-test-horario-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let mut obj = crear_entrada_prueba(&sid);
    obj.politica.ventanas_utc = vec![VentanaUtc::nueva(vec![1], 1, 2)];

    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();
    comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();

    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let misiones = MisionesActivas::nueva(2);

    // Ejecutar paso
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();

    // El ejecutor NO debió haber sido invocado (llamadas == 0)
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 0);

    // La tarea sigue en pendiente y no falló
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente);
    assert!(!o.vencido);
    assert!(!o.cancelado);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_preparar_reversion_y_confirmar_integracion() {
    let dir = std::env::temp_dir().join(format!("castor-test-rev-{}", Uuid::new_v4()));
    let repo_dir = std::env::temp_dir().join(format!("castor-repo-rev-{}", Uuid::new_v4()));
    let base = fiber_rs::safe_git::inicializar_repo_desechable(&repo_dir).unwrap();

    // Crear un commit candidato verificado
    fs::create_dir_all(repo_dir.join("src")).unwrap();
    fs::write(repo_dir.join("src/lib.rs"), "pub fn hola() {}").unwrap();
    fiber_rs::safe_git::git_seguro(&repo_dir, &["add", "."]).unwrap();
    fiber_rs::safe_git::git_seguro(&repo_dir, &["commit", "-m", "Commit candidato"]).unwrap();
    let cand = fiber_rs::safe_git::head_sha(&repo_dir).unwrap();

    let sid = Uuid::new_v4().to_string();
    let mision_id = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let mut m = crear_manifiesto_prueba("p-rev", "src/lib.rs");
    m.project.repo = repo_dir.to_string_lossy().into_owned();
    m.project.base_commit = base.clone();

    let obj = NuevoObjetivo {
        cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
        solicitud_id: sid.clone(),
        titulo: "Objetivo Reversión".into(),
        politica: Politica::default(),
        tareas: vec![
            TareaInput {
                id: "t-1".into(),
                criterio: "Tarea 1".into(),
                depende_de: Vec::new(),
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: serde_json::to_value(m.clone()).unwrap(),
                }],
                revision_manual: false,
                archivos_aceptacion: vec!["tests/a.js".into()],
                prueba_aceptacion: None, cuenta: None,
            },
            TareaInput {
                id: "t-2".into(),
                criterio: "Tarea 2".into(),
                depende_de: vec!["t-1".into()],
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: serde_json::to_value(m).unwrap(),
                }],
                revision_manual: false,
                archivos_aceptacion: vec!["tests/b.js".into()],
                prueba_aceptacion: None, cuenta: None,
            },
        ],
    };

    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Simulamos que t-1 fue verificada con la mision_id
    {
        let mut st = JsonObjetivosStore::abrir(&dir).unwrap();
        st.cambiar(&sid, "test_verificar", &mut |o| {
            o.tareas[0].estado = EstadoTarea::Verificada;
            o.tareas[0].mision = Some(mision_id.clone());
            Ok(())
        })
        .unwrap();
    }

    // Preparar reversión para t-1 con el candidato
    let res_rev = comando(
        &dir,
        ejecutor.clone(),
        "preparar_reversion",
        json!({
        "id": sid,
        "tarea": "t-1",
        "candidato": cand,
        }),
    )
    .unwrap();

    let rev_commit = res_rev["tareas"][0]["candidato_reversion"]["commit"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(fiber_rs::safe_git::es_sha_git(&rev_commit));

    // Confirmar integración para t-2 con una base que incluye la reversión debe ser rechazada
    let err_integ = comando(
        &dir,
        ejecutor.clone(),
        "confirmar_integracion",
        json!({
        "id": sid,
        "tarea": "t-2",
        "base_commit": rev_commit,
        }),
    );
    assert!(err_integ.is_err());
    assert!(err_integ
        .unwrap_err()
        .contains("reversión de una dependencia"));

    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&repo_dir);
}

#[test]
fn empalme_memoria_soluciones_integradas() {
    let dir = std::env::temp_dir().join(format!("castor-test-mem-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Marcar verificada
    {
        let mut st = JsonObjetivosStore::abrir(&dir).unwrap();
        st.cambiar(&sid, "test_verificar", &mut |o| {
            o.tareas[0].estado = EstadoTarea::Verificada;
            o.tareas[0].mision = Some(Uuid::new_v4().to_string());
            Ok(())
        })
        .unwrap();
    }

    let mem = comando(
        &dir,
        ejecutor.clone(),
        "memoria",
        json!({
        "proyecto": "proyecto-1",
        "base_commit": "0123456789abcdef0123456789abcdef01234567",
        }),
    )
    .unwrap();

    let lista = mem.as_array().unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0]["tarea"], "tarea-1");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn eliminar_quita_el_objetivo_salvo_con_agente_trabajando() {
    let dir = std::env::temp_dir().join(format!("castor-test-eliminar-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let o = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    store.crear(&o).unwrap();
    let mut ocupado = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    ocupado.tareas[0].estado = EstadoTarea::EnCurso;
    store.crear(&ocupado).unwrap();

    assert!(store
        .eliminar(&ocupado.id)
        .unwrap_err()
        .contains("cancélala"));
    store.eliminar(&o.id).unwrap();
    let ids: Vec<_> = store.listar().unwrap().into_iter().map(|x| x.id).collect();
    assert_eq!(ids, vec![ocupado.id.clone()]);
    assert!(store.eliminar(&o.id).is_err());
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn accion_eliminar_desde_el_comando() {
    let dir = std::env::temp_dir().join(format!("castor-test-eliminar-cmd-{}", Uuid::new_v4()));
    let o = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    JsonObjetivosStore::abrir(&dir).unwrap().crear(&o).unwrap();
    let ejecutor: Arc<dyn EjecutorMision> = Arc::new(EjecutorPrueba::nuevo(true));
    let r = comando(&dir, ejecutor.clone(), "eliminar", json!({ "id": o.id })).unwrap();
    assert_eq!(r["eliminado"], true);
    assert!(JsonObjetivosStore::abrir(&dir)
        .unwrap()
        .listar()
        .unwrap()
        .is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn objetivo_antiguo_sin_campos_nuevos_se_sigue_leyendo() {
    let mut json = serde_json::to_value(crear_entrada_prueba(&Uuid::new_v4().to_string()).construir()).unwrap();
    json.as_object_mut().unwrap().remove("fases_verificadas_corrida");
    json["politica"].as_object_mut().unwrap().remove("max_fases_por_corrida");
    for tarea in json["tareas"].as_array_mut().unwrap() {
        tarea.as_object_mut().unwrap().remove("checkpoint");
        tarea["entrada"].as_object_mut().unwrap().remove("prueba_aceptacion");
    }
    let leido: Objetivo = serde_json::from_value(json).unwrap();
    assert_eq!(leido.tareas[0].estado, EstadoTarea::Pendiente);
    assert_eq!(leido.tareas[0].checkpoint, None);
    assert_eq!(leido.tareas[0].entrada.prueba_aceptacion, None);
    let mut politica = serde_json::to_value(Politica::default()).unwrap();
    politica.as_object_mut().unwrap().remove("max_fases_por_corrida");
    assert_eq!(serde_json::from_value::<Politica>(politica).unwrap().max_fases_por_corrida, None);
}

fn preparar_recuperacion(aceptacion: Option<&str>) -> (std::path::PathBuf, std::path::PathBuf, String, String, Arc<EjecutorPrueba>) {
    let data = std::env::temp_dir().join(format!("recuperar-{}", Uuid::new_v4()));
    let repo = std::env::temp_dir().join(format!("recuperar-repo-{}", Uuid::new_v4()));
    let base = fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::write(repo.join("src/main.rs"), "cambio\n").unwrap();
    let sid = Uuid::new_v4().to_string();
    let run = Uuid::new_v4().to_string();
    let mut entrada = crear_entrada_prueba(&sid);
    let mut manifiesto = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
    manifiesto.project.repo = repo.to_string_lossy().into_owned();
    manifiesto.project.base_commit = base.clone();
    entrada.tareas[0].variantes[0].manifiesto = serde_json::to_value(manifiesto).unwrap();
    entrada.tareas[0].prueba_aceptacion = aceptacion.map(str::to_string);
    let mut objetivo = entrada.construir();
    objetivo.tareas[0].estado = EstadoTarea::Parcial;
    objetivo.tareas[0].mision = Some(run.clone());
    objetivo.tareas[0].checkpoint = Some(CheckpointTarea { run_id: run.clone(), archivos_tocados: vec!["src/main.rs".into()], base_commit: base, base_rama: Some("refs/heads/main".into()) });
    JsonObjetivosStore::abrir(&data).unwrap().crear(&objetivo).unwrap();
    guardar_resultado(&data, &EvidenciaCorrida {
        file_diffs: vec![], before_capture_id: None, after_capture_id: None, run_id: run.clone(), project_id: "proyecto-1".into(),
        mode: "mission".into(), status: "VERIFIED".into(), objective: "Construir persistencia limpia".into(), changed_files: vec!["src/main.rs".into()],
        provider_invocations: 1, receipts: vec![ReciboInvocacion { agent: "codex".into(), role: "implementer".into(), executable: "codex".into(), exit_code: 0, termination: "CONFIRMED".into(), start_ms: None, end_ms: None }],
        audit_verdict: Some("PASS".into()), reason: None, error: None, extra: json!({"test_output":"test fase::aceptacion ... ok"}),
    }).unwrap();
    (data, repo, sid, run, Arc::new(EjecutorPrueba::nuevo(true)))
}

#[test]
fn recuperar_ultima_verifica_sin_llamar_al_agente() {
    let (data, repo, sid, _, ejecutor) = preparar_recuperacion(None);
    let r = comando(&data, ejecutor.clone(), "recuperar_ultima", json!({"id":sid,"tarea":"tarea-1"})).unwrap();
    assert_eq!(r["tareas"][0]["estado"], "verificada");
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 0);
    let _ = fs::remove_dir_all(data); let _ = fs::remove_dir_all(repo);
}

#[test]
fn recuperar_ultima_rechaza_head_distinto() {
    let (data, repo, sid, _, ejecutor) = preparar_recuperacion(None);
    fiber_rs::safe_git::git_seguro(&repo, &["add", "."]).unwrap();
    fiber_rs::safe_git::git_seguro(&repo, &["commit", "-m", "cambio"] ).unwrap();
    assert!(comando(&data, ejecutor, "recuperar_ultima", json!({"id":sid,"tarea":"tarea-1"})).unwrap_err().contains("Plan obsoleto"));
    let _ = fs::remove_dir_all(data); let _ = fs::remove_dir_all(repo);
}

#[test]
fn recuperar_ultima_mantiene_parcial_si_falla_una_compuerta() {
    let (data, repo, sid, _, ejecutor) = preparar_recuperacion(Some("otra::aceptacion"));
    let r = comando(&data, ejecutor, "recuperar_ultima", json!({"id":sid,"tarea":"tarea-1"})).unwrap();
    assert_eq!(r["tareas"][0]["estado"], "parcial");
    assert!(r["tareas"][0]["motivo"].as_str().unwrap().contains("prueba_aceptacion"));
    assert!(JsonObjetivosStore::abrir(&data).unwrap().obtener(r["id"].as_str().unwrap()).unwrap().tareas[0].checkpoint.is_some());
    let _ = fs::remove_dir_all(data); let _ = fs::remove_dir_all(repo);
}

#[test]
fn max_fases_pausa_el_objetivo_y_continuar_reinicia() {
    let dir = std::env::temp_dir().join(format!("max-fases-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let mut entrada = crear_entrada_prueba(&sid);
    entrada.politica.max_fases_por_corrida = Some(1);
    let mut objetivo = entrada.construir();
    objetivo.pausado = false;
    JsonObjetivosStore::abrir(&dir).unwrap().crear(&objetivo).unwrap();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    assert!(paso_objetivo(&mut JsonObjetivosStore::abrir(&dir).unwrap(), ejecutor.as_ref(), &dir, &MisionesActivas::nueva(1), &sid).unwrap());
    let pausa = JsonObjetivosStore::abrir(&dir).unwrap().obtener(&sid).unwrap();
    assert!(pausa.pausado);
    assert_eq!(pausa.tareas[0].motivo, "Límite de fases por corrida alcanzado");
    assert_eq!(pausa.fases_verificadas_corrida, 1);
    comando(&dir, ejecutor, "continuar", json!({"id":sid})).unwrap();
    let reanudado = JsonObjetivosStore::abrir(&dir).unwrap().obtener(&sid).unwrap();
    assert!(!reanudado.pausado);
    assert_eq!(reanudado.fases_verificadas_corrida, 0);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn parcial_no_desbloquea_y_reanudacion_es_explicita() {
    let sid = Uuid::new_v4().to_string();
    let mut entrada = crear_entrada_prueba(&sid);
    entrada.tareas.push(TareaInput {
        id: "dependiente".into(), criterio: "esperar verificación".into(), depende_de: vec!["tarea-1".into()],
        variantes: entrada.tareas[0].variantes.clone(), revision_manual: false, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
    });
    let mut objetivo = entrada.construir();
    objetivo.pausado = false;
    objetivo.tareas[0].estado = EstadoTarea::Parcial;
    objetivo.tareas[0].checkpoint = Some(CheckpointTarea {
        run_id: Uuid::new_v4().to_string(), archivos_tocados: vec!["src/main.rs".into()],
        base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
        base_rama: None,
    });
    assert!(!objetivo.lista(1));
    objetivo.tareas[0].reanudar().unwrap();
    assert_eq!(objetivo.tareas[0].estado, EstadoTarea::Pendiente);
    assert!(objetivo.tareas[0].checkpoint.is_some());
    assert_eq!(serde_json::to_value(EstadoTarea::Parcial).unwrap(), "parcial");
}

#[test]
fn prueba_aceptacion_ausente_o_ignorada_no_verifica() {
    for salida in [None, Some("test fase::aceptacion ... ignored".to_string())] {
        let data = std::env::temp_dir().join(format!("castor-aceptacion-{}", Uuid::new_v4()));
        let repo = data.join("repo");
        let base = fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let mut manifiesto = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
        manifiesto.project.repo = repo.to_string_lossy().into_owned();
        manifiesto.project.base_commit = base;
        let manifiesto_lectura = manifiesto.clone();
        let mut entrada = crear_entrada_prueba(&Uuid::new_v4().to_string());
        entrada.tareas[0].variantes[0].manifiesto = serde_json::to_value(manifiesto).unwrap();
        entrada.tareas[0].prueba_aceptacion = Some("fase::aceptacion".into());
        let mut objetivo = entrada.construir();
        objetivo.pausado = false;
        let id = objetivo.id.clone();
        let mut store = JsonObjetivosStore::abrir(&data).unwrap();
        store.crear(&objetivo).unwrap();
        let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
        *ejecutor.salida_pruebas.lock().unwrap() = salida;

        assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &data, &MisionesActivas::nueva(1), &id).unwrap());
        let tarea = &store.obtener(&id).unwrap().tareas[0];
        assert_ne!(tarea.estado, EstadoTarea::Verificada);
        let resultado = fiber_rs::objetivo_resultado::leer_resultado(
            &data, tarea.mision.as_deref().unwrap(),
            &manifiesto_lectura,
        ).unwrap().unwrap();
        assert_eq!(resultado.reason.as_deref(), Some("PRUEBA_ACEPTACION_NO_VERIFICADA"));
        drop(store);
        let _ = fs::remove_dir_all(data);
    }
}
