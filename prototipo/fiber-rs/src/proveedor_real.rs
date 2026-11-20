//! Implementación real de `ProveedorMision` sobre `ConfigAgentes` y `Aislamiento`.
//! Nunca devuelve `PASS` ni `VERIFIED` por defecto: cualquier error o salida inválida falla cerrado.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Deserialize;
use serde_json::Value;

use crate::agents::{
    construir_solicitud_agy, construir_solicitud_claude, construir_solicitud_codex, ConfigAgentes,
};
use crate::evidence::ReciboInvocacion;
use crate::isolation::{Aislamiento, ModoAislamiento, SolicitudAislada};
use crate::mission::{AsignacionMision, ManifiestoMision, VeredictoAuditoria};
use crate::mission_orchestration::{
    HallazgoAuditor, PlanSupervisor, ProveedorMision, RespuestaAuditor, ResultadoPruebasAisladas,
    SalidaImplementador,
};
use crate::runner::{claude_final_text, test_canary_expected};
use crate::safe_git::archivos_modificados;

#[derive(Debug, Deserialize)]
struct PlanSupervisorJson {
    #[serde(default)]
    instrucciones_por_agente: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct AuditorJson {
    verdict: String,
    #[serde(default)]
    findings: Vec<HallazgoAuditor>,
}

pub struct ProveedorMisionReal {
    config: ConfigAgentes,
    aislamiento: Arc<dyn Aislamiento>,
    comando_pruebas: Vec<String>,
    exigir_canario: bool,
    cancelado: Arc<AtomicBool>,
    recibos: Mutex<Vec<ReciboInvocacion>>,
}

impl ProveedorMisionReal {
    pub fn nuevo(
        config: ConfigAgentes,
        aislamiento: Arc<dyn Aislamiento>,
        comando_pruebas: Vec<String>,
        exigir_canario: bool,
        cancelado: Arc<AtomicBool>,
    ) -> Self {
        Self {
            config,
            aislamiento,
            comando_pruebas,
            exigir_canario,
            cancelado,
            recibos: Mutex::new(Vec::new()),
        }
    }

    pub fn recibos(&self) -> Vec<ReciboInvocacion> {
        self.recibos.lock().map(|g| g.clone()).unwrap_or_default()
    }

    fn verificar_no_cancelado(&self) -> Result<(), String> {
        if self.cancelado.load(Ordering::SeqCst) {
            return Err("RUN_CANCELLED: corrida cancelada por el operador".into());
        }
        Ok(())
    }

    fn registrar_recibo(&self, agent: &str, role: &str, programa: &str, exit_code: i32) {
        let exe = Path::new(programa)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| programa.to_string());
        if let Ok(mut g) = self.recibos.lock() {
            g.push(ReciboInvocacion {
                agent: agent.into(),
                role: role.into(),
                executable: exe,
                exit_code,
                termination: "CONFIRMED".into(),
            });
        }
    }
}

fn extraer_archivos_de_salida(stdout: &str) -> Option<Vec<String>> {
    for linea in stdout.lines().rev() {
        let trim = linea.trim();
        if trim.is_empty() {
            continue;
        }
        if let Ok(val) = serde_json::from_str::<Value>(trim) {
            if let Some(arr) = val.get("changed_files").and_then(Value::as_array) {
                let lista: Vec<String> = arr
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect();
                return Some(lista);
            }
        }
    }
    None
}

impl ProveedorMision for ProveedorMisionReal {
    fn supervisar(&self, manifiesto: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        self.verificar_no_cancelado()?;
        let prompt = format!(
            "Genera el plan JSON (instrucciones_por_agente) para el objetivo: {}",
            manifiesto.objective
        );
        let sol = construir_solicitud_claude(&self.config, &prompt);
        let salida = self.aislamiento.ejecutar(&sol)?;
        self.registrar_recibo("claude", "supervisor", &sol.programa, salida.exit_code);
        if salida.exit_code != 0 {
            return Err(format!("SUPERVISOR_EXIT_NONZERO: {}", salida.exit_code));
        }
        let texto = claude_final_text(&salida.stdout);
        let parsed: PlanSupervisorJson = serde_json::from_str(&texto)
            .map_err(|e| format!("SUPERVISOR_JSON_INVALID: {e}"))?;
        Ok(PlanSupervisor {
            instrucciones_por_agente: parsed.instrucciones_por_agente,
        })
    }

    fn implementar(
        &self,
        asignacion: &AsignacionMision,
        instrucciones: &str,
        _ciclo: u32,
    ) -> Result<SalidaImplementador, String> {
        self.verificar_no_cancelado()?;
        let prompt = format!(
            "Alcance autorizado: {}. Instrucciones: {}",
            asignacion.write_scope.join(", "),
            instrucciones
        );
        let sol = match asignacion.agent.as_str() {
            "codex" => construir_solicitud_codex(&self.config, &prompt),
            "antigravity" => construir_solicitud_agy(&self.config, &prompt),
            otro => return Err(format!("AGENT_UNSUPPORTED: {otro}")),
        };
        let salida = self.aislamiento.ejecutar(&sol)?;
        self.registrar_recibo(&asignacion.agent, "implementer", &sol.programa, salida.exit_code);

        let archivos = if let Some(lista) = extraer_archivos_de_salida(&salida.stdout) {
            lista
        } else if self.config.worktree.join(".git").exists() {
            archivos_modificados(&self.config.worktree).unwrap_or_default()
        } else {
            vec![]
        };

        Ok(SalidaImplementador {
            archivos_modificados: archivos,
            exit_code: salida.exit_code,
        })
    }

    fn correr_pruebas(&self, _archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        self.verificar_no_cancelado()?;
        let (programa, args) = self
            .comando_pruebas
            .split_first()
            .ok_or_else(|| "TESTS_COMMAND_EMPTY".to_string())?;
        let sol = SolicitudAislada {
            programa: programa.clone(),
            args: args.to_vec(),
            cwd: self.config.worktree.clone(),
            lectura_rx: vec![self.config.worktree.clone()],
            escritura_rw: vec![],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            permitir_llavero_agy: false,
            env: vec![("LANG".into(), "C".into())],
        };
        let salida = self.aislamiento.ejecutar(&sol)?;
        let canario_ok = !self.exigir_canario || test_canary_expected(&salida.stdout);
        let ok = salida.exit_code == 0 && canario_ok;
        Ok(ResultadoPruebasAisladas {
            ok,
            passed: if ok { 1 } else { 0 },
            failed: if ok { 0 } else { 1 },
            output: if salida.stdout.is_empty() {
                salida.stderr
            } else {
                salida.stdout
            },
        })
    }

    fn auditar(
        &self,
        archivos: &[String],
        pruebas: &ResultadoPruebasAisladas,
        ciclo: u32,
    ) -> Result<RespuestaAuditor, String> {
        self.verificar_no_cancelado()?;
        let prompt = format!(
            "Audita ciclo {ciclo}. Archivos: {}. Pruebas ok={}. Responde JSON con verdict (PASS|REPAIR|BLOCK) y findings.",
            archivos.join(", "),
            pruebas.ok
        );
        let sol = construir_solicitud_claude(&self.config, &prompt);
        let salida = self.aislamiento.ejecutar(&sol)?;
        self.registrar_recibo("claude", "auditor", &sol.programa, salida.exit_code);
        if salida.exit_code != 0 {
            return Err(format!("AUDITOR_EXIT_NONZERO: {}", salida.exit_code));
        }
        let texto = claude_final_text(&salida.stdout);
        let parsed: AuditorJson = serde_json::from_str(&texto)
            .map_err(|e| format!("AUDITOR_JSON_INVALID: {e}"))?;
        let verdict = match parsed.verdict.trim().to_ascii_uppercase().as_str() {
            "PASS" => VeredictoAuditoria::Pass,
            "REPAIR" => VeredictoAuditoria::Repair,
            "BLOCK" => VeredictoAuditoria::Block,
            otro => return Err(format!("AUDITOR_VERDICT_INVALID: {otro}")),
        };
        Ok(RespuestaAuditor {
            verdict,
            findings: parsed.findings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::SalidaAislada;
    use crate::mission::{PresupuestoManifiesto, ProyectoManifiesto};
    use crate::mission_orchestration::ejecutar_mision_s0;
    use std::path::PathBuf;

    fn cfg_falsa() -> ConfigAgentes {
        ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: PathBuf::from("/tmp"),
            codex_home: PathBuf::from("/tmp/codex-home"),
            worktree: PathBuf::from("/tmp"),
            permitir_llavero_agy: false,
        }
    }

    fn manifiesto_prueba() -> ManifiestoMision {
        ManifiestoMision {
            schema: "orchestor.e2e-manifest/v1".into(),
            name: Some("Prueba real".into()),
            project: ProyectoManifiesto {
                id: "p1".into(),
                repo: "/tmp/repo".into(),
                base_commit: "a".repeat(40),
                test_command: Some("fake-test".into()),
            },
            objective: "Construir módulo con verificación real.".into(),
            assignments: vec![
                AsignacionMision {
                    id: "codex-1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/a.js".into()],
                },
                AsignacionMision {
                    id: "agy-1".into(),
                    agent: "antigravity".into(),
                    write_scope: vec!["src/b.js".into()],
                },
            ],
            authorized_files: vec!["src/a.js".into(), "src/b.js".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 10,
                max_repairs: Some(2),
                timeout_per_invocation_ms: Some(60_000),
            }),
        }
    }

    struct AislamientoGuion {
        auditor_stdout: String,
        codex_archivos: Vec<String>,
    }

    impl Aislamiento for AislamientoGuion {
        fn nombre(&self) -> &'static str {
            "guion-prueba"
        }

        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            let prompt = sol.args.last().cloned().unwrap_or_default();
            if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"instrucciones_por_agente\":{\"codex\":\"haz a\",\"antigravity\":\"haz b\"}}"}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-codex" {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: serde_json::json!({ "changed_files": self.codex_archivos }).to_string(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-agy" {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"changed_files":["src/b.js"]}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-test" {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: "ORCHESTOR_CANARY_V1 ok".into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-claude" && prompt.starts_with("Audita") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: self.auditor_stdout.clone(),
                    stderr: String::new(),
                });
            }
            Err(format!("programa inesperado: {}", sol.programa))
        }
    }

    #[test]
    fn veredicto_se_deriva_de_la_salida_real_del_auditor_y_falla_cerrado_si_es_invalida() {
        // Caso 1: Auditor devuelve PASS real
        let prov_ok = ProveedorMisionReal::nuevo(
            cfg_falsa(),
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/a.js".into()],
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        );
        let res_ok = ejecutar_mision_s0(&manifiesto_prueba(), &prov_ok);
        assert_eq!(res_ok.status, "VERIFIED");
        assert_eq!(res_ok.audit_verdict, Some(VeredictoAuditoria::Pass));
        assert_eq!(prov_ok.recibos().len(), 4);

        // Caso 2: Auditor devuelve salida inválida -> fallo cerrado (BLOCKED, nunca VERIFIED/PASS)
        let prov_mal = ProveedorMisionReal::nuevo(
            cfg_falsa(),
            Arc::new(AislamientoGuion {
                auditor_stdout: "texto libre sin json".into(),
                codex_archivos: vec!["src/a.js".into()],
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        );
        let res_mal = ejecutar_mision_s0(&manifiesto_prueba(), &prov_mal);
        assert_ne!(res_mal.status, "VERIFIED");
        assert_eq!(res_mal.status, "BLOCKED");
        assert_eq!(res_mal.reason, "AUDIT_UNPARSEABLE");

        // Caso 3: Codex toca archivo fuera de su write_scope -> BLOCKED (SCOPE_VIOLATION)
        let prov_scope = ProveedorMisionReal::nuevo(
            cfg_falsa(),
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/b.js".into()],
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        );
        let res_scope = ejecutar_mision_s0(&manifiesto_prueba(), &prov_scope);
        assert_eq!(res_scope.status, "BLOCKED");
        assert_eq!(res_scope.reason, "SCOPE_VIOLATION");
    }
}
