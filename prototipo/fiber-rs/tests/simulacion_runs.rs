//! Simulación del motor de misiones con agentes falsos y sin red ni cuota.
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use fiber_rs::agents::ConfigAgentes;
use fiber_rs::isolation::{Aislamiento, SalidaAislada, SolicitudAislada};
use fiber_rs::mission::{AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto};
use fiber_rs::mission_orchestration::ejecutar_mision_s0;
use fiber_rs::proveedor_real::ProveedorMisionReal;
use fiber_rs::safe_git::{archivos_modificados, git_seguro, inicializar_repo_desechable};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Escenario {
    PassInicial, RepairPass, RepairSiempre, AuditorBlock, AuditorVacio, JsonEnProsa,
    AuditorExit1, SupervisorExit1, SupervisorJsonInvalido, FueraDeAlcance, SinCambios,
    PruebasFallan, TimeoutImplementador, Cancelacion, ScopeDirectorioRepair,
    DiffEnormePass, DiffSinPresupuesto, LockfileEnorme, DsStore, AuditorImplementador,
}

const ESCENARIOS: [Escenario; 20] = [
    Escenario::PassInicial, Escenario::RepairPass, Escenario::RepairSiempre,
    Escenario::AuditorBlock, Escenario::AuditorVacio, Escenario::JsonEnProsa,
    Escenario::AuditorExit1, Escenario::SupervisorExit1, Escenario::SupervisorJsonInvalido,
    Escenario::FueraDeAlcance, Escenario::SinCambios, Escenario::PruebasFallan,
    Escenario::TimeoutImplementador, Escenario::Cancelacion, Escenario::ScopeDirectorioRepair,
    Escenario::DiffEnormePass, Escenario::DiffSinPresupuesto, Escenario::LockfileEnorme, Escenario::DsStore, Escenario::AuditorImplementador,
];

impl Escenario {
    fn nombre(self) -> &'static str {
        match self {
            Self::PassInicial => "pass_inicial", Self::RepairPass => "repair_y_pass",
            Self::RepairSiempre => "repair_siempre", Self::AuditorBlock => "auditor_block",
            Self::AuditorVacio => "auditor_vacio", Self::JsonEnProsa => "json_en_prosa_o_cercas",
            Self::AuditorExit1 => "auditor_exit_1", Self::SupervisorExit1 => "supervisor_exit_1_stdout",
            Self::SupervisorJsonInvalido => "supervisor_json_invalido", Self::FueraDeAlcance => "fuera_de_alcance",
            Self::SinCambios => "sin_diff", Self::PruebasFallan => "pruebas_fallan",
            Self::TimeoutImplementador => "timeout_implementador", Self::Cancelacion => "cancelacion",
            Self::ScopeDirectorioRepair => "repair_scope_directorio", Self::DiffEnormePass => "diff_enorme_pass",
            Self::DiffSinPresupuesto => "diff_sin_presupuesto", Self::LockfileEnorme => "lockfile_enorme",
            Self::DsStore => "ds_store", Self::AuditorImplementador => "auditor_implementador",
        }
    }
}

struct Falso {
    escenario: Escenario,
    cancelado: Arc<AtomicBool>,
    auditorias: Mutex<u32>,
    implementadores: Mutex<Vec<String>>,
    prompts_impl: Mutex<Vec<String>>,
}

fn agente(programa: &str) -> &'static str {
    match programa { "fake-claude" => "claude", "fake-codex" => "codex", "fake-agy" => "antigravity", _ => panic!("programa inesperado: {programa}") }
}

fn salida(agente: &str, texto: &str) -> String {
    match agente {
        "claude" => serde_json::json!({"result": texto}).to_string(),
        "codex" => serde_json::json!({"type":"item.completed","item":{"type":"agent_message","text":texto}}).to_string(),
        _ => serde_json::json!({"type":"result","text":texto}).to_string(),
    }
}

impl Aislamiento for Falso {
    fn nombre(&self) -> &'static str { "simulacion-falsa" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let ok = |stdout| Ok(SalidaAislada { exit_code: 0, stdout, stderr: String::new() });
        if sol.programa == "getconf" || sol.args.first().is_some_and(|a| a == "DARWIN_USER_CACHE_DIR") { return ok("/tmp/\n".into()); }
        if sol.programa == "fake-test" {
            let falla = self.escenario == Escenario::PruebasFallan;
            return Ok(SalidaAislada { exit_code: i32::from(falla), stdout: if falla { "test result: FAILED. 0 passed; 1 failed;" } else { "test result: ok. 1 passed; 0 failed;" }.into(), stderr: String::new() });
        }
        let who = agente(&sol.programa);
        let prompt = sol.args.iter().find(|a| a.starts_with("Genera el plan") || a.contains("Audita ciclo") || a.starts_with("Objetivo:")).cloned().unwrap_or_default();
        if prompt.starts_with("Genera el plan") {
            if self.escenario == Escenario::SupervisorExit1 { return Ok(SalidaAislada { exit_code: 1, stdout: "SUPERVISOR_STDOUT_ERROR".into(), stderr: String::new() }); }
            if self.escenario == Escenario::SupervisorJsonInvalido { return ok(salida(who, "sin json valido")); }
            return ok(salida(who, r#"{"instrucciones_por_agente":{"codex":"plan-para-codex"}}"#));
        }
        if prompt.contains("Audita ciclo") {
            if self.escenario == Escenario::AuditorExit1 { return Ok(SalidaAislada { exit_code: 1, stdout: "".into(), stderr: "AUDITOR_STDERR_ERROR".into() }); }
            if self.escenario == Escenario::AuditorVacio { return ok(String::new()); }
            let mut n = self.auditorias.lock().unwrap(); *n += 1;
            let body = match self.escenario {
                Escenario::RepairPass | Escenario::ScopeDirectorioRepair if *n == 1 => serde_json::json!({"verdict":"REPAIR","findings":[{"file":"src/a.js","message":"falta corregir"}]}).to_string(),
                Escenario::RepairSiempre => serde_json::json!({"verdict":"REPAIR","findings":[{"file":"src/a.js","message":"sigue mal"}]}).to_string(),
                Escenario::AuditorBlock => serde_json::json!({"verdict":"BLOCK","findings":[{"file":"src/a.js","message":"bloqueado"}]}).to_string(),
                _ => r#"{"verdict":"PASS","findings":[],"reviewed_files":["src/a.js"]}"#.into(),
            };
            let body = if self.escenario == Escenario::JsonEnProsa { format!("Conclusión: {body}") } else { body };
            let body = if self.escenario == Escenario::JsonEnProsa && *n == 1 { format!("```json\n{body}\n```") } else { body };
            return ok(salida(who, &body));
        }
        self.prompts_impl.lock().unwrap().push(prompt);
        self.implementadores.lock().unwrap().push(who.into());
        if self.escenario == Escenario::TimeoutImplementador { return Err("TIMEOUT: simulado".into()); }
        if self.escenario == Escenario::Cancelacion { self.cancelado.store(true, Ordering::SeqCst); return Err("CANCELLED".into()); }
        if self.escenario == Escenario::SinCambios { return ok(salida(who, "sin cambios")); }
        if self.escenario == Escenario::DsStore {
            fs::write(sol.cwd.join(".DS_Store"), "ruido").unwrap();
            fs::write(sol.cwd.join("src/a.js"), "export const a = 1;\n").unwrap();
            return ok(salida(who, "listo"));
        }
        let (ruta, contenido) = match self.escenario {
            Escenario::DiffEnormePass | Escenario::DiffSinPresupuesto => ("src/a.js", "// contenido\n".repeat(25_000)),
            Escenario::LockfileEnorme => ("package-lock.json", "contenido excluido\n".repeat(20_000)),
            _ => ("src/a.js", format!("export const a = '{}';\n", self.implementadores.lock().unwrap().len())),
        };
        fs::write(sol.cwd.join(ruta), contenido).unwrap();
        if self.escenario == Escenario::LockfileEnorme && !fiber_rs::dependencias_stack::instalacion_en_fase() {
            fs::write(sol.cwd.join("src/a.js"), "export const a = 1;\n").unwrap();
        }
        if self.escenario == Escenario::FueraDeAlcance { fs::write(sol.cwd.join("docs/afuera.txt"), "fuera").unwrap(); }
        if self.escenario == Escenario::RepairPass || self.escenario == Escenario::RepairSiempre || self.escenario == Escenario::ScopeDirectorioRepair {
            // Diferencia el contenido en cada reparación para que git registre el segundo ciclo.
        }
        ok(salida(who, "listo"))
    }
}

struct Corrida { resultado: fiber_rs::mission_orchestration::ResultadoMisionS0, fuera: Vec<String>, prompts_impl: Vec<String>, auditorias: u32, resumen_lockfile: bool }

fn correr(e: Escenario) -> Corrida {
    let dir = std::env::temp_dir().join(format!("fiber-simulacion-{}", Uuid::new_v4()));
    fs::create_dir_all(dir.join("src")).unwrap(); fs::create_dir_all(dir.join("docs")).unwrap();
    let bin = dir.with_extension("bin"); fs::create_dir_all(&bin).unwrap();
    let getconf = bin.join("getconf"); fs::write(&getconf, "#!/bin/sh\nprintf '/tmp/\\n'\n").unwrap();
    #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&getconf, fs::Permissions::from_mode(0o755)).unwrap(); }
    let path_original = std::env::var_os("PATH");
    let path_simulacion = format!("{}:{}", bin.display(), path_original.as_deref().unwrap_or_default().to_string_lossy());
    std::env::set_var("PATH", path_simulacion);
    fs::write(dir.join("src/a.js"), "export const a = 0;\n").unwrap();
    let _ = inicializar_repo_desechable(&dir).unwrap();
    git_seguro(&dir, &["add", "src/a.js"]).unwrap(); git_seguro(&dir, &["commit", "-m", "Base del escenario"]).unwrap();
    let sha = git_seguro(&dir, &["rev-parse", "HEAD"]).unwrap();
    let cfg = ConfigAgentes { claude_bin:"fake-claude".into(), codex_bin:"fake-codex".into(), agy_bin:"fake-agy".into(), home_dir:PathBuf::from("/tmp"), codex_home:PathBuf::from("/tmp/codex-home"), claude_config_dir:PathBuf::from("/tmp/claude-config"), agy_home:PathBuf::from("/tmp/agy-home"), worktree:dir.clone(), permitir_llavero_agy:false};
    let (scope, imp, aud, repairs) = match e {
        Escenario::LockfileEnorme => (vec![if fiber_rs::dependencias_stack::instalacion_en_fase() { "package-lock.json" } else { "src/a.js" }.into()], "codex", "antigravity", 0),
        Escenario::ScopeDirectorioRepair => (vec!["src/**".into()], "codex", "claude", 1),
        Escenario::AuditorImplementador => (vec!["src/a.js".into()], "claude", "claude", 1),
        _ => (vec!["src/a.js".into()], "codex", "antigravity", if e == Escenario::RepairSiempre { 2 } else if e == Escenario::RepairPass { 1 } else { 0 }),
    };
    let supervisor="claude";
    let auditor=aud;
    let m = ManifiestoMision { turno: Default::default(), schema:"orchestor.mission/v1".into(), name:None, project:ProyectoManifiesto{id:"p".into(),repo:dir.to_string_lossy().into_owned(),base_commit:sha.clone(),test_command:None}, objective:"Cambiar a".into(), plantilla:None, datos_proyecto:None, assignments:vec![AsignacionMision{id:"uno".into(),agent:imp.into(),write_scope:scope.clone(),config:None}], authorized_files:scope, budget:Some(PresupuestoManifiesto{max_provider_invocations:if matches!(e, Escenario::DiffSinPresupuesto | Escenario::LockfileEnorme) { 3 } else { 20 },max_repairs:Some(repairs),timeout_per_invocation_ms:None,silence_timeout_ms:None}), supervisor:Some(supervisor.into()), auditor:Some(auditor.into()), supervisor_config:None,auditor_config:None };
    let cancelado=Arc::new(AtomicBool::new(false));
    let falso=Arc::new(Falso{escenario:e,cancelado:cancelado.clone(),auditorias:Mutex::new(0),implementadores:Mutex::new(vec![]),prompts_impl:Mutex::new(vec![])});
    let proveedor=ProveedorMisionReal::nuevo(cfg,falso.clone(),vec!["fake-test".into()],false,cancelado).con_contexto_auditoria(sha.clone(),m.authorized_files.clone()).con_auditor(m.agente_auditor());
    let resultado=ejecutar_mision_s0(&m,&proveedor);
    let fuera=archivos_modificados(&dir).unwrap_or_default().into_iter().filter(|p| p!="src/a.js" && !(e == Escenario::LockfileEnorme && p == "package-lock.json") && !fiber_rs::evidence::es_basura_del_sistema(p)).collect();
    let prompts_impl=falso.prompts_impl.lock().unwrap().clone();
    let auditorias = *falso.auditorias.lock().unwrap();
    let resumen_lockfile = e == Escenario::LockfileEnorme && fiber_rs::evidence::diff_fase(&dir, &sha).unwrap().iter().any(|diff| {
        diff.path == "package-lock.json" && diff.patch.contains("no revisado línea por línea") && !diff.truncated
    });
    let _=fs::remove_dir_all(&dir); let _=fs::remove_dir_all(&bin);
    if let Some(path) = path_original { std::env::set_var("PATH", path); } else { std::env::remove_var("PATH"); }
    Corrida{resultado,fuera,prompts_impl,auditorias,resumen_lockfile}
}

fn comprobar(e: Escenario, c: &Corrida) -> Result<(), String> {
    let r=&c.resultado;
    let esperado: (&str,&str)=match e {
        Escenario::PassInicial|Escenario::RepairPass|Escenario::JsonEnProsa|Escenario::DsStore => ("VERIFIED","AUDITOR_PASS"),
        Escenario::RepairSiempre => ("BLOCKED","REPAIR_REPEATED_CAUSE"), Escenario::AuditorBlock => ("BLOCKED","AUDITOR_BLOCK"),
        Escenario::AuditorVacio|Escenario::AuditorExit1 => ("AUDIT_INCOMPLETE","AUDIT_INCOMPLETE"),
        Escenario::SupervisorExit1|Escenario::SupervisorJsonInvalido|Escenario::TimeoutImplementador => ("FAILED",if e==Escenario::TimeoutImplementador {"IMPLEMENTER_FAILED"} else {"SUPERVISOR_PLAN_FAILED"}),
        Escenario::FueraDeAlcance => ("BLOCKED","SCOPE_VIOLATION"), Escenario::SinCambios => ("BLOCKED","IMPLEMENTER_NO_CHANGES"),
        Escenario::PruebasFallan => ("FAILED","TESTS_REQUIRED_FOR_PASS"), Escenario::Cancelacion => ("FAILED","IMPLEMENTER_FAILED"),
        Escenario::ScopeDirectorioRepair => ("VERIFIED","AUDITOR_PASS"), Escenario::DiffEnormePass | Escenario::LockfileEnorme => ("VERIFIED","AUDITOR_PASS"),
        Escenario::DiffSinPresupuesto => ("AUDIT_INCOMPLETE","AUDIT_INCOMPLETE"),
        Escenario::AuditorImplementador => ("VERIFIED","AUDITOR_PASS"),
    };
    if (r.status.as_str(),r.reason.as_str()) != esperado { return Err(format!("esperado {:?}, observado {}:{} ({:?})",esperado,r.status,r.reason,r.error)); }
    if e == Escenario::SinCambios && (r.audit_verdict.is_some() || !r.error.as_deref().unwrap_or_default().contains("terminó sin modificar archivos")) {
        return Err(format!("resultado inesperado para misión sin cambios: {:?}", r));
    }
    if e != Escenario::FueraDeAlcance && !c.fuera.is_empty() { return Err(format!("archivos no esperados en repo: {:?}",c.fuera)); }
    if e == Escenario::FueraDeAlcance && !c.fuera.iter().any(|p| p == "docs/afuera.txt") { return Err("no se detectó el archivo fuera de alcance".into()); }
    match e {
        Escenario::DiffEnormePass if c.auditorias != 4 || r.provider_invocations != 6 => return Err("no se registraron las cuatro auditorías".into()),
        Escenario::DiffSinPresupuesto if c.auditorias != 1 || r.provider_invocations != 3
            || !r.error.as_deref().unwrap_or_default().contains("max_provider_invocations") => return Err("el auditor no respetó el presupuesto".into()),
        Escenario::LockfileEnorme if c.auditorias != 1 || r.provider_invocations != 3 || c.resumen_lockfile != fiber_rs::dependencias_stack::instalacion_en_fase() => return Err("el lockfile no respetó la política de dependencias de Quimera".into()),
        Escenario::RepairPass if c.prompts_impl.len()!=2 || !c.prompts_impl[1].contains("falta corregir") => return Err("la reparación no recibió el hallazgo".into()),
        Escenario::SupervisorExit1 if !r.error.as_deref().unwrap_or("").contains("SUPERVISOR_STDOUT_ERROR") => return Err("error no incluye stdout del supervisor".into()),
        Escenario::AuditorVacio if !r.error.as_deref().unwrap_or("").contains("AUDITOR_JSON_INVALID") => return Err("falta diagnóstico JSON inválido".into()),
        Escenario::AuditorExit1 if !r.error.as_deref().unwrap_or("").contains("AUDITOR_STDERR_ERROR") => return Err("falta stderr del auditor".into()),
        Escenario::Cancelacion if !r.error.as_deref().unwrap_or("").contains("CANCELLED") => return Err("falta causa de cancelación".into()),
        _ => {}
    }
    Ok(())
}

#[test]
fn tabla_de_simulacion_de_runs() {
    let mut filas=Vec::new(); let mut errores=Vec::new();
    for e in ESCENARIOS {
        let c=correr(e); let estado=format!("{}:{}",c.resultado.status,c.resultado.reason);
        if let Err(err)=comprobar(e,&c) { errores.push(format!("{}: {err}",e.nombre())); }
        filas.push((e.nombre(),estado));
    }
    println!("escenario | resultado observado");
    for (e,r) in filas { println!("{e} | {r}"); }
    assert!(errores.is_empty(),"escenarios con discrepancias:\n{}",errores.join("\n"));
}
