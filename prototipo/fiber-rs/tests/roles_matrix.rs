//! Cualquier agente en cualquier rol: matriz con agentes falsos (sin cuota, sin red).
//! El aislamiento falso comprueba que cada agente se invoque en el modo de su rol
//! (solo lectura para supervisor y auditor, escritura para implementador) y responde
//! en el formato de salida propio de cada agente.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use fiber_rs::agents::{construir_solicitud_rol, verificar_agentes_instalados, ConfigAgentes, RolAgente};
use fiber_rs::isolation::{Aislamiento, SalidaAislada, SolicitudAislada};
use fiber_rs::mission::{
    validar_manifiesto, AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto,
};
use fiber_rs::mission_orchestration::ejecutar_mision_s0;
use fiber_rs::proveedor_real::ProveedorMisionReal;
use fiber_rs::safe_git::inicializar_repo_desechable;
use uuid::Uuid;

const AGENTES: [&str; 3] = ["claude", "codex", "antigravity"];

fn agente_de(programa: &str) -> &'static str {
    match programa {
        "fake-claude" => "claude",
        "fake-codex" => "codex",
        "fake-agy" => "antigravity",
        otro => panic!("programa inesperado: {otro}"),
    }
}

/// Envuelve el texto en el formato de salida de cada agente.
fn emitir(agente: &str, texto: &str) -> String {
    match agente {
        "claude" => serde_json::json!({ "result": texto }).to_string(),
        "codex" => serde_json::json!({ "type": "item.completed", "item": { "type": "agent_message", "text": texto } }).to_string(),
        _ => serde_json::json!({ "type": "result", "text": texto }).to_string(),
    }
}

fn modo_lectura(sol: &SolicitudAislada, cfg: &ConfigAgentes) -> bool {
    let a = &sol.args;
    let marca = match agente_de(&sol.programa) {
        "claude" => a.iter().any(|x| x == "plan") && !a.iter().any(|x| x == "acceptEdits"),
        // En macOS el motor confina a Codex con su propio Seatbelt (sin worktree escribible); no usa el sandbox de Codex.
        "codex" => a.iter().any(|x| x == "read-only") || (cfg!(target_os = "macos") && a.iter().any(|x| x == "danger-full-access")),
        _ => a.iter().any(|x| x == "plan") && !a.iter().any(|x| x == "accept-edits"),
    };
    marca && !sol.escritura_rw.contains(&cfg.worktree)
}

fn modo_escritura(sol: &SolicitudAislada, cfg: &ConfigAgentes) -> bool {
    let a = &sol.args;
    let marca = match agente_de(&sol.programa) {
        "claude" => a.iter().any(|x| x == "acceptEdits") && a.iter().any(|x| x == "Bash"),
        "codex" => a.iter().any(|x| x == "workspace-write") || (cfg!(target_os = "macos") && a.iter().any(|x| x == "danger-full-access")),
        _ => a.iter().any(|x| x == "accept-edits"),
    };
    marca && sol.escritura_rw.contains(&cfg.worktree)
}

struct Falso {
    cfg: ConfigAgentes,
    auditoria_invalida: bool,
    vistos: Mutex<Vec<(String, String)>>,
}

impl Aislamiento for Falso {
    fn nombre(&self) -> &'static str { "roles-falso" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let ok = |stdout: String| Ok(SalidaAislada { exit_code: 0, stdout, stderr: String::new() });
        if sol.programa == "fake-test" {
            return ok("test result: ok. 1 passed; 0 failed;".into());
        }
        let agente = agente_de(&sol.programa);
        let prompt = sol.args.iter().find(|a| a.starts_with("Genera el plan") || a.contains("Audita ciclo") || a.starts_with("Objetivo:"))
            .cloned().unwrap_or_default();
        let rol = if prompt.starts_with("Genera el plan") { "supervisor" } else if prompt.contains("Audita ciclo") { "auditor" } else { "implementer" };
        self.vistos.lock().unwrap().push((rol.into(), agente.into()));
        match rol {
            "supervisor" => {
                if !modo_lectura(sol, &self.cfg) { return Err(format!("{agente} supervisa sin solo lectura")); }
                ok(emitir(agente, r#"{"instrucciones_por_agente":{"claude":"x","codex":"x","antigravity":"x"}}"#))
            }
            "auditor" => {
                if !modo_lectura(sol, &self.cfg) { return Err(format!("{agente} audita sin solo lectura")); }
                let texto = if self.auditoria_invalida { "Todo bien, aprobado." } else { r#"{"verdict":"PASS","findings":[],"reviewed_files":["src/a.js"]}"# };
                ok(emitir(agente, texto))
            }
            _ => {
                if !modo_escritura(sol, &self.cfg) { return Err(format!("{agente} implementa sin modo escritura")); }
                fs::write(sol.cwd.join("src/a.js"), format!("export const a = '{agente}';\n")).unwrap();
                ok(emitir(agente, "listo"))
            }
        }
    }
}

fn preparar() -> (ConfigAgentes, String, PathBuf) {
    let dir = std::env::temp_dir().join(format!("fiber-roles-{}", Uuid::new_v4()));
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("src/a.js"), "export const a = 1;\n").unwrap();
    let sha = inicializar_repo_desechable(&dir).unwrap();
    let cfg = ConfigAgentes {
        claude_bin: "fake-claude".into(),
        codex_bin: "fake-codex".into(),
        agy_bin: "fake-agy".into(),
        home_dir: PathBuf::from("/tmp"),
        codex_home: PathBuf::from("/tmp/codex-home"),
        claude_config_dir: PathBuf::from("/tmp/claude-config"),
        agy_home: PathBuf::from("/tmp/agy-home"),
        worktree: dir.clone(),
        permitir_llavero_agy: false,
    };
    (cfg, sha, dir)
}

fn manifiesto(base: &str, sup: &str, imp: &str, aud: &str) -> ManifiestoMision {
    ManifiestoMision { turno: Default::default(),
        schema: "orchestor.mission/v1".into(),
        name: None,
        project: ProyectoManifiesto { id: "p".into(), repo: "/tmp/x".into(), base_commit: base.into(), test_command: None },
        objective: "Cambiar a".into(),
        plantilla: None,
        datos_proyecto: None,
        assignments: vec![AsignacionMision { id: "uno".into(), agent: imp.into(), write_scope: vec!["src/a.js".into()], config: None }],
        authorized_files: vec!["src/a.js".into()],
        budget: Some(PresupuestoManifiesto { max_provider_invocations: 10, max_repairs: Some(0), timeout_per_invocation_ms: None, silence_timeout_ms: None }),
        supervisor: Some(sup.into()),
        auditor: Some(aud.into()),
        supervisor_config: None,
        auditor_config: None,
    }
}

fn correr(sup: &str, imp: &str, aud: &str, auditoria_invalida: bool) -> (String, Vec<(String, String)>) {
    let (cfg, sha, dir) = preparar();
    let m = manifiesto(&sha, sup, imp, aud);
    let falso = Arc::new(Falso { cfg: cfg.clone(), auditoria_invalida, vistos: Mutex::new(vec![]) });
    let proveedor = ProveedorMisionReal::nuevo(cfg, falso.clone(), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
        .con_contexto_auditoria(sha, m.authorized_files.clone())
        .con_auditor(m.agente_auditor());
    let r = ejecutar_mision_s0(&m, &proveedor);
    let _ = fs::remove_dir_all(dir);
    let vistos = falso.vistos.lock().unwrap().clone();
    (format!("{}:{}:{:?}", r.status, r.reason, r.error), vistos)
}

#[test]
fn cualquier_agente_en_cualquier_rol_con_auditor_independiente() {
    let mut combinaciones = 0;
    for sup in AGENTES {
        for imp in AGENTES {
            for aud in AGENTES.into_iter().filter(|a| *a != imp) {
                let (estado, vistos) = correr(sup, imp, aud, false);
                assert!(estado.starts_with("VERIFIED"), "{sup}/{imp}/{aud}: {estado}");
                let esperado: Vec<(String, String)> = [("supervisor", sup), ("implementer", imp), ("auditor", aud)]
                    .iter().map(|(r, a)| (r.to_string(), a.to_string())).collect();
                assert_eq!(vistos, esperado, "{sup}/{imp}/{aud}");
                combinaciones += 1;
            }
        }
    }
    assert_eq!(combinaciones, 18);
}

#[test]
fn el_auditor_no_puede_ser_el_implementador() {
    for agente in AGENTES {
        let (cfg, sha, dir) = preparar();
        let m = manifiesto(&sha, "claude", agente, agente);
        let e = validar_manifiesto(&m).unwrap_err();
        assert!(e.starts_with("AUDITOR_NOT_INDEPENDENT"), "{e}");
        let _ = (cfg, fs::remove_dir_all(dir));
        let (estado, vistos) = correr("claude", agente, agente, false);
        assert!(estado.starts_with("FAILED"), "{estado}");
        assert!(vistos.is_empty(), "no debe invocar a nadie: {vistos:?}");
    }
}

#[test]
fn auditoria_con_formato_invalido_nunca_aprueba() {
    for aud in ["claude", "codex", "antigravity"] {
        let imp = if aud == "codex" { "claude" } else { "codex" };
        let (estado, _) = correr("claude", imp, aud, true);
        assert!(!estado.starts_with("VERIFIED"), "{aud}: {estado}");
    }
}

#[test]
fn agente_no_soportado_o_no_instalado_falla_cerrado() {
    let (cfg, sha, dir) = preparar();
    for rol in ["supervisor", "auditor"] {
        let mut m = manifiesto(&sha, "claude", "codex", "claude");
        if rol == "supervisor" { m.supervisor = Some("opencode".into()) } else { m.auditor = Some("opencode".into()) }
        let e = validar_manifiesto(&m).unwrap_err();
        assert!(e.starts_with("MANIFEST_ROLE_AGENT_INVALID") && e.contains(rol), "{e}");
    }
    let m = manifiesto(&sha, "claude", "opencode", "claude");
    assert!(validar_manifiesto(&m).unwrap_err().starts_with("MANIFEST_AGENT_INVALID"));
    assert!(construir_solicitud_rol(&cfg, "opencode", RolAgente::Revision, "x").unwrap_err().starts_with("AGENT_UNSUPPORTED"));
    let e = verificar_agentes_instalados(&cfg, &["codex".into()]).unwrap_err();
    assert!(e.starts_with("AGENT_NOT_INSTALLED") && e.contains("codex"), "{e}");
    let mut instalado = cfg.clone();
    instalado.codex_bin = dir.join("src/a.js").to_string_lossy().into_owned();
    verificar_agentes_instalados(&instalado, &["codex".into()]).unwrap();
    let _ = fs::remove_dir_all(dir);
}
