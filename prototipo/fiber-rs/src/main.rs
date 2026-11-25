//! Binario local de Fiber en Rust (`fiber-rs`).
//! Escucha exclusivamente en loopback (`127.0.0.1`) y nunca imprime códigos ni claves.

use std::path::PathBuf;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread;

use fiber_rs::api::{atender_conexion, crear_estado_api, enlazar_loopback};
use fiber_rs::runner::EjecutorFailClosed;
use fiber_rs::runner::EjecutorMision;
use fiber_rs::agents::ejecutor_desde_env;
use fiber_rs::mission::{ManifiestoMision, cargar_y_validar_manifiesto};
use fiber_rs::evidence::{EvidenciaCorrida, guardar_evidencia};
use uuid::Uuid;
use fiber_rs::security::{
    evaluar_bypass_operador, generar_codigo_operador, validar_codigo_operador,
    LOCAL_OPERATOR_BYPASS_ENV,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        let resultado = ejecutar_cli(&args, &std::env::vars().collect(), ejecutor_desde_env);
        if let Err(error) = resultado.as_ref() { eprintln!("{error}"); }
        std::process::exit(if resultado == Ok(()) { 0 } else { 1 });
    }
    let puerto: u16 = std::env::var("ORCHESTOR_API_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4327);

    let data_dir = std::env::var("ORCHESTOR_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".data"));

    let bypass = match evaluar_bypass_operador(
        std::env::var(LOCAL_OPERATOR_BYPASS_ENV).ok().as_deref(),
        "127.0.0.1",
    ) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error de configuración: {e}");
            std::process::exit(1);
        }
    };

    let codigo = match std::env::var("ORCHESTOR_OPERATOR_CODE") {
        Ok(c) if !c.trim().is_empty() => match validar_codigo_operador(&c) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error de configuración: {e}");
                std::process::exit(1);
            }
        },
        _ => generar_codigo_operador(),
    };

    let (addr, listener) = match enlazar_loopback(puerto) {
        Ok(res) => res,
        Err(e) => {
            eprintln!("error al iniciar servidor: {e}");
            std::process::exit(1);
        }
    };

    let estado = match crear_estado_api(
        addr.port(),
        data_dir,
        codigo,
        bypass,
        Arc::new(EjecutorFailClosed),
    ) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error al inicializar estado: {e}");
            std::process::exit(1);
        }
    };

    println!(
        "[fiber-rs] Escuchando en http://{} (código operador: {})",
        addr,
        if bypass { "DESACTIVADO" } else { "ACTIVO" }
    );

    for stream in listener.incoming().flatten() {
        let st = estado.clone();
        thread::spawn(move || atender_conexion(stream, st));
    }
}

fn ejecutar_cli(
    args: &[String],
    env: &HashMap<String, String>,
    crear_ejecutor: impl FnOnce(ManifiestoMision, &HashMap<String, String>) -> Result<Arc<dyn EjecutorMision>, String>,
) -> Result<(), String> {
    let [comando, ruta] = args else { return Err("Uso: fiber-rs mision <ruta-manifiesto>".into()); };
    if comando != "mision" { return Err("Uso: fiber-rs mision <ruta-manifiesto>".into()); }
    let (manifiesto, _) = cargar_y_validar_manifiesto(PathBuf::from(ruta).as_path())?;
    let ejecutor = crear_ejecutor(manifiesto.clone(), env)?;
    let run_id = Uuid::new_v4().to_string();
    println!("{}", serde_json::json!({"type":"run_started","status":"RUNNING","run_id":run_id}));
    let evidencia = ejecutor.ejecutar(&run_id, &manifiesto.project.id, &manifiesto.objective, &Arc::new(AtomicBool::new(false))).unwrap_or_else(|error| EvidenciaCorrida {
        file_diffs: vec![],
        before_capture_id: None,
        after_capture_id: None,
        run_id: run_id.clone(), project_id: manifiesto.project.id.clone(), mode: "mission".into(),
        status: "FAILED".into(), objective: manifiesto.objective.clone(), changed_files: vec![],
        provider_invocations: 0, receipts: vec![], audit_verdict: Some("BLOCK".into()), reason: None,
        error: Some(error), extra: serde_json::json!({}),
    });
    let data_dir = env.get("ORCHESTOR_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".data"));
    let ruta = guardar_evidencia(&data_dir, &evidencia)?;
    let veredicto = evidencia.audit_verdict.as_deref().filter(|v| ["PASS", "REPAIR", "BLOCK"].contains(v)).unwrap_or("BLOCK");
    println!("{}", serde_json::json!({"type":"finished","status":evidencia.status,"verdict":veredicto,"error":evidencia.error}));
    println!("Veredicto: {veredicto}\nEvidencia: {}", ruta.display());
    if veredicto == "PASS" && evidencia.status == "VERIFIED" { Ok(()) } else { Err(format!("Misión finalizada con {veredicto}")) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn argumentos_y_preflight_fallan_cerrados_sin_invocar_ejecutor() {
        let falso = |_: ManifiestoMision, _: &HashMap<String, String>| -> Result<Arc<dyn EjecutorMision>, String> { panic!("no debe ejecutarse") };
        assert!(ejecutar_cli(&[], &HashMap::new(), falso).is_err());
        assert!(ejecutar_cli(&["mision".into(), "/ruta/inexistente".into()], &HashMap::new(), falso).is_err());
        assert!(fiber_rs::agents::ConfigAgentes::desde_env(&HashMap::new(), PathBuf::from("/tmp")).is_err());
        let ruta = std::env::temp_dir().join(format!("manifiesto-{}.json", Uuid::new_v4()));
        let manifiesto = serde_json::json!({
            "schema":"orchestor.mission/v1", "project":{"id":"p","repo":"/tmp","base_commit":"abc","test_command":"true"},
            "objective":"Prueba", "assignments":[{"id":"a","agent":"codex","write_scope":["src/a.rs"]}],
            "authorized_files":["src/a.rs"]
        });
        std::fs::write(&ruta, manifiesto.to_string()).unwrap();
        let sin_env = |m: ManifiestoMision, env: &HashMap<String, String>| -> Result<Arc<dyn EjecutorMision>, String> {
            fiber_rs::agents::ConfigAgentes::desde_env(env, PathBuf::from(m.project.repo))?;
            panic!("no debe ejecutarse")
        };
        assert!(ejecutar_cli(&["mision".into(), ruta.to_string_lossy().into()], &HashMap::new(), sin_env).is_err());
        std::fs::remove_file(ruta).unwrap();
    }
}
