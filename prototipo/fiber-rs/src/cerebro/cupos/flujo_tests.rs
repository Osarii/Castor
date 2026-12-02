use super::*;
use crate::{agents::ConfigAgentes, evidence::EvidenciaCorrida, isolation::{Aislamiento, SalidaAislada, SolicitudAislada},
    mission::ManifiestoMision, mission_orchestration::ProveedorMision, objetivos::{NuevoObjetivo, Politica, TareaInput, Variante, EstadoTarea, UsoIntento}};
use std::sync::{Arc, atomic::{AtomicBool, AtomicU32, Ordering}};

#[test]
fn comando_proveedor_recibo_espera_y_continuar_sin_sustitucion() {
    for (p, texto, codigo) in [
        ("codex", "ERROR: You’ve hit your usage limit. Upgrade to Pro (https://chatgpt.com/explore/pro), visit https://chatgpt.com/settings/usage to purchase more credits or try again at 10:06 PM.", 1),
        ("claude", r#"{"is_error":true,"result":"usage limit"}"#, 0),
        ("agy", "RESOURCE_EXHAUSTED", 1),
    ] { comprobar_flujo(p, texto, codigo); }
}

fn comprobar_flujo(p: &str, texto: &str, codigo: i32) {
    struct SinCuota(AtomicU32, String, i32);
    impl Aislamiento for SinCuota {
        fn nombre(&self) -> &'static str { "prueba-cupos" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            assert!(sol.args.windows(2).any(|a| matches!(a[0].as_str(), "-m" | "--model") && a[1] == "economico"));
            Ok(SalidaAislada { exit_code: self.2, stdout:String::new(), stderr:self.1.clone() })
        }
    }
    let raiz = std::env::temp_dir().join(format!("flujo-cupos-{}", uuid::Uuid::new_v4()));
    let data = raiz.join("cerebro");
    comando(&data, "cupos_guardar", json!({"config":{"recordar":true,"diario":10,"escalera":{(p):["economico","caro"]}}})).unwrap();
    let cfg = ConfigAgentes { claude_bin:"no-ejecutar".into(), codex_bin:"no-ejecutar".into(), agy_bin:"no-ejecutar".into(),
        home_dir:raiz.clone(), codex_home:raiz.join("codex"), claude_config_dir:raiz.join("claude"), agy_home:raiz.join("agy"),
        worktree:raiz.clone(), permitir_llavero_agy:false, permitir_llavero_claude:false };
    let m: ManifiestoMision = serde_json::from_value(json!({"schema":"orchestor.e2e-manifest/v1","project":{
        "id":"p","repo":raiz,"base_commit":"a".repeat(40),"test_command":"true"},"objective":"Resolver",
        "supervisor":p,"auditor":p,
        "assignments":[{"id":"a","agent":"codex","write_scope":["src/**"]}],"authorized_files":["src/**"]})).unwrap();
    let falso = Arc::new(SinCuota(AtomicU32::new(0), texto.into(), codigo));
    let proveedor = crate::proveedor_real::ProveedorMisionReal::nuevo(cfg.clone(), falso.clone(), vec![], false, Arc::new(AtomicBool::new(false)));
    let _ambito = super::super::ambito(Some(&raiz));
    let error = proveedor.supervisar(&m).unwrap_err();
    assert!(error.starts_with("CEREBRO_CUPOS_ESPERA:"));
    assert!(proveedor.supervisar(&m).is_err());
    if p == "claude" { assert!(proveedor.redactar("prueba de plantilla").is_err(), "El redactor respeta el mismo bloqueo"); }
    assert!(comprobar_mision(&cfg, &m).is_err());
    let disponible = if p == "agy" { "claude" } else { "agy" };
    let mut mixta = m.clone(); mixta.supervisor = Some(disponible.into()); mixta.auditor = Some(disponible.into());
    let k = clave("codex", &cfg.codex_home);
    super::almacen::cambiar(&data, |d| { d.cuentas.insert(k, Cuenta { proveedor:"codex".into(), bloqueo:Some(Bloqueo { hasta:None, desde_ms:ahora_ms() }), ..Default::default() }); Ok(()) }).unwrap();
    assert!(comprobar_mision(&cfg, &mixta).is_err(), "Una cuenta implementadora bloqueada frena antes de llamar al supervisor disponible");
    use crate::runner::EjecutorMision;
    let ejecutor = crate::agents::EjecutorAgentes::nuevo(cfg.clone(), mixta, vec![], false, falso.clone())
        .con_directorio_actividad(Some(raiz.clone()));
    assert!(ejecutor.ejecutar("no-lanzar", "p", "Resolver", &Arc::new(AtomicBool::new(false))).unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"));
    assert_eq!(falso.0.load(Ordering::SeqCst), 1, "No vuelve al proveedor bloqueado");
    assert_eq!(proveedor.recibos().len(), 1);
    assert_eq!(proveedor.recibos()[0].modelo.as_deref(), Some("economico"));
    assert_eq!(proveedor.recibos()[0].exit_code, codigo, "El recibo conserva el código real aunque el JSON sea error");
    assert_eq!(proveedor.recibos()[0].agent, p);
    let mut o = NuevoObjetivo { solicitud_id:uuid::Uuid::new_v4().to_string(), titulo:"Cupos".into(), cuenta_codex:None,
        cuenta_claude:None, cuenta_agy:None, politica:Politica::default(), tareas:vec![TareaInput { id:"a".into(), criterio:"Resolver".into(),
            depende_de:vec![], variantes:vec![Variante { agente:"codex".into(), manifiesto:serde_json::to_value(&m).unwrap() }],
            revision_manual:false, archivos_aceptacion:vec![], prueba_aceptacion:None, cuenta:None }] }.construir();
    let id = uuid::Uuid::new_v4().to_string();
    o.pausado = false; o.invocaciones_reservadas = 3;
    let t = &mut o.tareas[0]; t.estado = EstadoTarea::EnCurso; t.mision = Some(id.clone()); t.intentos = 1; t.intentos_agente = 1;
    t.uso_intentos.push(UsoIntento { mision:id.clone(), agente:"codex".into(), reservadas:3, reservadas_por_proveedor:Default::default(), uso_observado:None });
    let ev = EvidenciaCorrida { run_id:id, project_id:"p".into(), mode:"mission".into(), status:"FAILED".into(), objective:"Resolver".into(),
        changed_files:vec![], provider_invocations:1, receipts:proveedor.recibos(), audit_verdict:None, reason:Some("SUPERVISOR_FAILED".into()),
        error:Some(error), extra:json!({}), file_diffs:vec![], before_capture_id:None, after_capture_id:None };
    assert!(conciliar(&mut o, 0, &ev));
    assert!(o.pausado); assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(o.tareas[0].variante, 0); assert_eq!(o.tareas[0].intentos, 0); assert_eq!(o.tareas[0].intentos_agente, 0); assert_eq!(o.invocaciones_reservadas, 1);
    assert!(!conciliar(&mut o, 0, &ev), "La conciliación es idempotente");
    use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
    let mut store = JsonObjetivosStore::abrir(&raiz).unwrap(); store.crear(&o).unwrap(); drop(store);
    let error = crate::autonomia::comando(&raiz, Arc::new(crate::runner::EjecutorFailClosed), "aprobar_tarea", json!({"id":o.id,"tarea":"a","confirmado":true}));
    // Aprobar nunca cambia de proveedor; el guardia vuelve a comprobar cuota antes del próximo CLI.
    assert!(error.is_ok(), "{error:?}");
    let guardado = JsonObjetivosStore::abrir(&raiz).unwrap().obtener(&o.id).unwrap();
    assert!(guardado.lista(0)); assert_eq!(guardado.tareas[0].variante, 0);
    assert!(proveedor.supervisar(&m).is_err());
    assert_eq!(falso.0.load(Ordering::SeqCst), 1);
    std::fs::remove_dir_all(raiz).unwrap();
}
