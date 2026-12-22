//! Regresión del worker persistente de objetivos, `run_id` y actividad del agente.
use fiber_rs::{
    agents::{ConfigAgentes, EjecutorAgentes},
    autonomia::paso_objetivo,
    isolation::{Aislamiento, SalidaAislada, SolicitudAislada},
    mission::{AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto},
    objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante},
    objetivos_store::{ObjetivosStore, StorePorOperacion},
    runner::EjecutorMision,
};
use std::{path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}}};
use uuid::Uuid;

struct AislamientoFalso { codex_home: PathBuf }
impl Aislamiento for AislamientoFalso {
    fn nombre(&self) -> &'static str { "falso-actividad" }

    fn ejecutar(&self, solicitud: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let stdout = if solicitud.programa == "/bin/sh" {
            "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into()
        } else if solicitud.programa == "fake-claude" && solicitud.args.last().is_some_and(|s| s.starts_with("Genera el plan")) {
            r#"{"result":"{\"instrucciones_por_agente\":{}}"}"#.into()
        } else if solicitud.programa == "fake-codex" {
            assert!(solicitud.env.contains(&("CODEX_HOME".into(), self.codex_home.to_string_lossy().into_owned())));
            assert!(solicitud.escritura_rw.contains(&self.codex_home));
            std::fs::create_dir_all(solicitud.cwd.join("src")).unwrap();
            std::fs::write(solicitud.cwd.join("src/main.rs"), "cambio falso").unwrap();
            r#"{"changed_files":["src/main.rs"]}"#.into()
        } else if solicitud.programa == "fake-test" {
            "ORCHESTOR_CANARY_V1 ok".into()
        } else {
            r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/main.rs\"]}"}"#.into()
        };
        Ok(SalidaAislada { exit_code: 0, stdout, stderr: String::new() })
    }

    fn ejecutar_cancelable_con_lineas(
        &self,
        solicitud: &SolicitudAislada,
        cancelado: &AtomicBool,
        al_linea: &(dyn Fn(fiber_rs::isolation::CanalSalida, &str) + Send + Sync),
    ) -> Result<SalidaAislada, String> {
        if cancelado.load(Ordering::SeqCst) { return Err("CANCELLED".into()); }
        let salida = self.ejecutar(solicitud)?;
        for linea in salida.stdout.lines() { al_linea(fiber_rs::isolation::CanalSalida::Stdout, linea); }
        Ok(salida)
    }
}

#[test]
fn objetivo_escribe_jsonl_con_el_run_id_persistido() {
    let data = std::env::temp_dir().join(format!("actividad-objetivo-{}", Uuid::new_v4()));
    let repo = data.join("repo");
    let base_commit = fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let manifiesto = ManifiestoMision { turno: Default::default(), schema: "orchestor.mission/v1".into(), name: Some("Prueba".into()),
        project: ProyectoManifiesto { id: "proyecto".into(), repo: repo.to_string_lossy().into_owned(), base_commit, test_command: Some("true".into()) },
        objective: "Registrar actividad".into(), plantilla: None, datos_proyecto: None,
        assignments: vec![AsignacionMision { id: "impl".into(), agent: "codex".into(), write_scope: vec!["src/main.rs".into()], config: None }],
        authorized_files: vec!["src/main.rs".into()], budget: Some(PresupuestoManifiesto { max_provider_invocations: 3, max_repairs: Some(0), timeout_per_invocation_ms: Some(1000), silence_timeout_ms: None }),
        supervisor: Some("codex".into()), auditor: Some("antigravity".into()), supervisor_config: None, auditor_config: None };
    let id = Uuid::new_v4().to_string();
    let cuentas = fiber_rs::cuentas_agente::AlmacenCuentas::nuevo(&data, &data.join("home"));
    cuentas.crear("trabajo").unwrap();
    let codex_home = cuentas.ruta("trabajo").unwrap();
    let objetivo = NuevoObjetivo { cuenta_codex: Some("trabajo".into()), cuenta_claude: None, cuenta_agy: None, solicitud_id: id.clone(), titulo: "Actividad".into(),
        politica: Politica { permisos: None, modo: Modo::Supervisado, intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1, ventanas_utc: vec![], vence_en: None, max_invocaciones: Some(3), max_fases_por_corrida: None, concurrencia_maxima_fases: 1, repartir_cuentas: false, destrabador: Default::default() },
        tareas: vec![TareaInput { id: "tarea".into(), criterio: "verificado".into(), depende_de: vec![],
            variantes: vec![Variante { agente: "codex".into(), manifiesto: serde_json::to_value(manifiesto.clone()).unwrap() }], revision_manual: false, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None }] }.construir();
    let mut store = StorePorOperacion::nuevo(data.clone()); store.crear(&objetivo).unwrap();
    store.cambiar(&id, "continuar_test", &mut |o| { o.pausado = false; Ok(()) }).unwrap();

    let cfg = ConfigAgentes { claude_bin: "fake-claude".into(), codex_bin: "fake-codex".into(), agy_bin: "fake-agy".into(),
        home_dir: data.join("home"), codex_home: data.join("codex-home"), claude_config_dir: data.join("claude-config"), agy_home: data.join("agy-home"), worktree: PathBuf::from(&manifiesto.project.repo), permitir_llavero_agy: false};
    let ejecutor = EjecutorAgentes::nuevo(cfg, manifiesto, vec!["true".into()], false, Arc::new(AislamientoFalso { codex_home }))
        .con_directorio_actividad(Some(data.clone()));
    assert!(paso_objetivo(&mut store, &ejecutor, &data, &fiber_rs::misiones_activas::MisionesActivas::nueva(1), &id).unwrap());
    let run_id = store.obtener(&id).unwrap().tareas[0].mision.clone().unwrap();
    let actividad = fiber_rs::actividad_corrida::leer(&data, &run_id, 0).unwrap();
    assert!(actividad.total > 0);
    assert!(data.join("objetivos-actividad").join(format!("{run_id}.jsonl")).is_file());
    assert!(ejecutor.progreso(&run_id).is_some());
    let _ = std::fs::remove_dir_all(data);
}
