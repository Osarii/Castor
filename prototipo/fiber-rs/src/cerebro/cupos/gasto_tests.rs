use super::*;
use crate::{agents::{construir_solicitud_rol, ConfigAgentes, RolAgente}, isolation::{SalidaAislada, SolicitudAislada}};
use std::sync::atomic::{AtomicU32, Ordering};

struct Entorno { raiz: PathBuf, data: PathBuf, cfg: ConfigAgentes }
impl Entorno {
    fn nuevo() -> Self {
        let raiz = std::env::temp_dir().join(format!("gasto-{}", uuid::Uuid::new_v4()));
        let cfg = ConfigAgentes { claude_bin: "no-ejecutar".into(), codex_bin: "no-ejecutar".into(), agy_bin: "no-ejecutar".into(),
            home_dir: raiz.clone(), codex_home: raiz.join("codex"), claude_config_dir: raiz.join("claude"), agy_home: raiz.join("agy"),
            worktree: raiz.clone(), permitir_llavero_agy: false, permitir_llavero_claude: false };
        Self { data: raiz.join("cerebro"), raiz, cfg }
    }
    fn guardar(&self, presupuesto: Value) -> Result<Value, String> {
        comando(&self.data, "cupos_guardar", json!({"config":{"recordar":false,"diario":null,"escalera":{},"gasto":presupuesto}}))
    }
    fn llamar(&self, p: &str, invocar: impl FnOnce(&SolicitudAislada) -> Result<SalidaAislada, String>) -> Result<SalidaAislada, String> {
        let mut sol = construir_solicitud_rol(&self.cfg, p, RolAgente::Revision, "consulta --max-budget-usd 100").unwrap();
        ejecutar(Some(&self.data), &self.cfg, p, "supervisor", &mut sol, invocar)
    }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.raiz); } }
fn presupuesto(diario: u32, invocacion: u32) -> Value {
    json!({"diario_centavos":diario,"invocacion_centavos":invocacion,"estimacion_aceptada":true})
}
fn salida() -> Result<SalidaAislada, String> {
    Ok(SalidaAislada { exit_code:0, stdout:String::new(), stderr:String::new() })
}

#[test]
fn reserva_atomica_entre_invocaciones_y_saldo_final_sin_reembolso() {
    let e = Entorno::nuevo(); e.guardar(presupuesto(101, 50)).unwrap();
    let total = AtomicU32::new(0);
    std::thread::scope(|s| {
        let hilos: Vec<_> = (0..8).map(|_| s.spawn(|| {
            e.llamar("claude", |sol| {
                let pos = sol.args.iter().position(|a| a == "--max-budget-usd").unwrap();
                let centavos = match sol.args[pos + 1].as_str() { "0.50" => 50, "0.01" => 1, otro => panic!("Reserva inesperada: {otro}") };
                assert!(sol.args.iter().position(|a| a == "-p").unwrap() > pos);
                assert_eq!(sol.args.last().unwrap(), "consulta --max-budget-usd 100");
                total.fetch_add(centavos, Ordering::SeqCst);
                salida()
            })
        })).collect();
        assert_eq!(hilos.into_iter().map(|h| h.join().unwrap()).filter(Result::is_ok).count(), 3);
    });
    assert_eq!(total.load(Ordering::SeqCst), 101);
    let d = almacen::leer(&e.data).unwrap();
    assert_eq!(d.reservado_centavos, 101); assert_eq!(d.invocaciones, 3);
    assert!(e.llamar("claude", |_| panic!("No debe invocar tras agotar el presupuesto")).unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"));
    e.guardar(presupuesto(102, 50)).unwrap();
    assert!(e.llamar("claude", |_| Err("No arrancó".into())).is_err());
    assert_eq!(almacen::leer(&e.data).unwrap().reservado_centavos, 102);
}

#[test]
fn no_gasta_con_proveedor_incompatible_y_pausa_mision_completa() {
    let e = Entorno::nuevo(); e.guardar(presupuesto(100, 50)).unwrap();
    for p in ["codex", "antigravity"] {
        assert!(e.llamar(p, |_| panic!("Proveedor incompatible")).unwrap_err().contains("solo admite Claude"));
    }
    let _ambito = super::super::ambito(Some(&e.raiz));
    let mut m: crate::mission::ManifiestoMision = serde_json::from_value(json!({
        "schema":"orchestor.e2e-manifest/v1","project":{"id":"p","repo":e.raiz,"base_commit":"a".repeat(40),"test_command":"true"},
        "objective":"Resolver","supervisor":"claude","auditor":"claude",
        "assignments":[{"id":"a","agent":"codex","write_scope":["src/**"]}],"authorized_files":["src/**"]
    })).unwrap();
    assert!(comprobar_mision(&e.cfg, &m).unwrap_err().contains("codex"));
    m.assignments[0].agent = "claude".into();
    comprobar_mision(&e.cfg, &m).unwrap();
    assert_eq!(almacen::leer(&e.data).unwrap().invocaciones, 0);
}

#[test]
fn reinicio_y_cambio_de_reglas_no_devuelven_dinero_reservado() {
    let e = Entorno::nuevo(); e.guardar(presupuesto(100, 50)).unwrap();
    e.llamar("claude", |_| salida()).unwrap();
    e.guardar(Value::Null).unwrap();
    e.llamar("codex", |sol| { assert!(!sol.args.contains(&"--max-budget-usd".into())); salida() }).unwrap();
    e.guardar(presupuesto(50, 50)).unwrap();
    assert!(e.llamar("claude", |_| panic!("Reservas conservadas")).is_err());
    let hoy = super::super::lecciones::ahora() / 86400;
    almacen::cambiar(&e.data, |d| { d.dia = hoy + 1; Ok(()) }).unwrap();
    assert!(e.llamar("claude", |_| panic!("Reloj atrasado")).is_err());
    almacen::cambiar(&e.data, |d| { d.dia = hoy - 1; Ok(()) }).unwrap();
    e.llamar("claude", |_| salida()).unwrap();
    let d = almacen::leer(&e.data).unwrap();
    assert_eq!(d.reservado_centavos, 50); assert_eq!(d.invocaciones, 1);
}

#[test]
fn datos_anteriores_siguen_apagados_y_validacion_no_escribe_errores() {
    let e = Entorno::nuevo();
    for p in [presupuesto(0, 1), presupuesto(1, 0), presupuesto(1, 2), presupuesto(100_000_001, 1),
        json!({"diario_centavos":100,"invocacion_centavos":1,"estimacion_aceptada":false}),
        json!({"diario_centavos":1.5,"invocacion_centavos":1,"estimacion_aceptada":true})] {
        assert!(e.guardar(p).is_err());
    }
    assert!(!e.raiz.exists());
    let previo = br#"{"version":1,"config":{"recordar":false,"diario":null,"escalera":{}},"dia":0,"invocaciones":4,"cuentas":{}}"#;
    let estado: Estado = serde_json::from_slice(previo).unwrap();
    estado.validar().unwrap();
    assert_eq!(estado.reservado_centavos, 0); assert!(!estado.config.activa());
}

#[test]
fn reemplaza_opciones_sin_tocar_texto_y_no_duplica_al_reutilizar_solicitud() {
    let e = Entorno::nuevo();
    let mut sol = construir_solicitud_rol(&e.cfg, "claude", RolAgente::Revision, "--max-budget-usd 200").unwrap();
    sol.args.splice(0..0, ["--max-budget-usd=100".into(), "--max-budget-usd".into(), "300".into()]);
    gasto::aplicar(&mut sol, 1); gasto::aplicar(&mut sol, 25);
    assert_eq!(sol.args.iter().filter(|a| a.starts_with("--max-budget-usd")).count(), 2, "Una opción y el texto original");
    assert!(sol.args.windows(2).any(|a| a == ["--max-budget-usd", "0.25"]));
    assert_eq!(sol.args.last().unwrap(), "--max-budget-usd 200");
}

#[test]
fn proveedor_real_preserva_recibo_y_limite_monetario_no_escala_modelo() {
    use crate::{isolation::Aislamiento, mission_orchestration::ProveedorMision};
    use std::sync::{Arc, atomic::AtomicBool};
    struct Limite(AtomicU32);
    impl Aislamiento for Limite {
        fn nombre(&self) -> &'static str { "prueba-presupuesto" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            assert!(sol.args.windows(2).any(|a| a == ["--max-budget-usd", "0.50"]));
            assert!(sol.args.windows(2).any(|a| a == ["--model", "economico"]));
            Ok(SalidaAislada { exit_code:1, stdout:r#"{"type":"result","subtype":"error_max_budget_usd","is_error":true}"#.into(), stderr:String::new() })
        }
    }
    let e = Entorno::nuevo();
    comando(&e.data, "cupos_guardar", json!({"config":{"recordar":false,"diario":null,
        "escalera":{"claude":["economico","caro"]},"gasto":presupuesto(50,50)}})).unwrap();
    let _ambito = super::super::ambito(Some(&e.raiz));
    let aislamiento = Arc::new(Limite(AtomicU32::new(0)));
    let proveedor = crate::proveedor_real::ProveedorMisionReal::nuevo(e.cfg.clone(), aislamiento.clone(), vec![], false, Arc::new(AtomicBool::new(false)));
    assert!(proveedor.redactar("consulta").unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"));
    assert!(proveedor.redactar("consulta").unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"));
    assert_eq!(aislamiento.0.load(Ordering::SeqCst), 1);
    assert_eq!(proveedor.recibos().len(), 1);
    assert_eq!(proveedor.recibos()[0].exit_code, 1);
    let estado = comando(&e.data, "cupos_estado", Value::Null).unwrap();
    assert_eq!(estado["reservado_centavos"], 50);
    assert!(almacen::leer(&e.data).unwrap().cuentas.values().all(|c| c.pasos.is_empty()));
    assert!(!gasto::agotado(&SalidaAislada { exit_code:0, stdout:r#"{"type":"result","result":"error_max_budget_usd"}"#.into(), stderr:String::new() }));
}
