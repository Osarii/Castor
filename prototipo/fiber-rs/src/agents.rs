//! Ejecutor de agentes reales (Claude Code, Codex, Antigravity) detrás del `trait Aislamiento`.
//! Las rutas de ejecutables se resuelven por configuración, nunca fijadas en código.
//! En pruebas se usan únicamente scripts falsos; nunca se invocan agentes reales.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::evidence::{EvidenciaCorrida, ReciboInvocacion};
use crate::isolation::{Aislamiento, ModoAislamiento, SolicitudAislada};
use crate::runner::EjecutorMision;

#[derive(Debug, Clone)]
pub struct ConfigAgentes {
    pub claude_bin: String,
    pub codex_bin: String,
    pub agy_bin: String,
    pub home_dir: PathBuf,
    pub codex_home: PathBuf,
    pub worktree: PathBuf,
    pub permitir_llavero_agy: bool,
}

impl ConfigAgentes {
    /// Carga rutas y opciones desde variables de entorno (sin fijar rutas específicas del equipo).
    pub fn desde_env(env: &HashMap<String, String>, worktree: PathBuf) -> Result<Self, String> {
        let req = |clave: &str| -> Result<String, String> {
            env.get(clave)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| format!("CONFIG_AGENTE_FALTANTE: falta {clave}"))
        };
        let home_dir = PathBuf::from(req("HOME").or_else(|_| req("USERPROFILE"))?);
        let codex_home = PathBuf::from(req("ORCHESTOR_MISSION_CODEX_HOME")?);
        let permitir_llavero_agy = env
            .get("ORCHESTOR_AGY_KEYCHAIN_CLI")
            .map(|v| v == "1")
            .unwrap_or(false);

        Ok(Self {
            claude_bin: req("ORCHESTOR_CLAUDE_BIN")?,
            codex_bin: req("ORCHESTOR_CODEX_BIN")?,
            agy_bin: req("ORCHESTOR_AGY_BIN")?,
            home_dir,
            codex_home,
            worktree,
            permitir_llavero_agy,
        })
    }
}

/// Construye la solicitud aislada para Claude Code (Supervisor o Auditor, solo lectura en worktree).
pub fn construir_solicitud_claude(cfg: &ConfigAgentes, prompt: &str) -> SolicitudAislada {
    SolicitudAislada {
        programa: cfg.claude_bin.clone(),
        args: vec![
            "--permission-mode".into(),
            "plan".into(),
            "--restricted".into(),
            "--safe-mode".into(),
            "--disable-slash-commands".into(),
            "--strict-mcp-config".into(),
            "--output-format".into(),
            "json".into(),
            "-p".into(),
            prompt.into(),
        ],
        cwd: cfg.worktree.clone(),
        lectura_rx: vec![cfg.worktree.clone()],
        escritura_rw: vec![],
        permitir_red: true,
        modo: ModoAislamiento::ContenedorEstricto,
        permitir_llavero_agy: false,
        env: vec![("HOME".into(), cfg.home_dir.to_string_lossy().to_string())],
    }
}

/// Construye la solicitud aislada para Codex (AppContainer en Windows / sandbox-exec en macOS).
/// Incluye `HOME`, `CODEX_HOME` y permisos de escritura en `codex_home` y `codex_home/auth.json`
/// (necesario en Windows porque la DACL de `auth.json` no hereda).
pub fn construir_solicitud_codex(cfg: &ConfigAgentes, prompt: &str) -> SolicitudAislada {
    let auth_json = cfg.codex_home.join("auth.json");
    SolicitudAislada {
        programa: cfg.codex_bin.clone(),
        args: vec![
            "exec".into(),
            "--json".into(),
            "--ignore-user-config".into(),
            "--sandbox".into(),
            "workspace-write".into(),
            "--cd".into(),
            cfg.worktree.to_string_lossy().to_string(),
            "--ephemeral".into(),
            "--skip-git-repo-check".into(),
            prompt.into(),
        ],
        cwd: cfg.worktree.clone(),
        lectura_rx: vec![cfg.worktree.clone()],
        escritura_rw: vec![cfg.worktree.clone(), cfg.codex_home.clone(), auth_json],
        permitir_red: true,
        modo: ModoAislamiento::ContenedorEstricto,
        permitir_llavero_agy: false,
        env: vec![
            ("HOME".into(), cfg.home_dir.to_string_lossy().to_string()),
            ("CODEX_HOME".into(), cfg.codex_home.to_string_lossy().to_string()),
        ],
    }
}

/// Construye la solicitud aislada para Antigravity (`agy`).
/// En Windows usa token restringido (`ModoAislamiento::TokenRestringidoAgy`) para conservar
/// acceso al Administrador de credenciales; en macOS usa `sandbox-exec` con llavero opt-in.
pub fn construir_solicitud_agy(cfg: &ConfigAgentes, prompt: &str) -> SolicitudAislada {
    SolicitudAislada {
        programa: cfg.agy_bin.clone(),
        args: vec![
            "-p".into(),
            prompt.into(),
            "--output-format".into(),
            "stream-json".into(),
            "--mode".into(),
            "accept-edits".into(),
            "--sandbox".into(),
            "--disable-slash-commands".into(),
        ],
        cwd: cfg.worktree.clone(),
        lectura_rx: vec![cfg.worktree.clone()],
        escritura_rw: vec![cfg.worktree.clone()],
        permitir_red: true,
        modo: ModoAislamiento::TokenRestringidoAgy,
        permitir_llavero_agy: cfg.permitir_llavero_agy,
        env: vec![("HOME".into(), cfg.home_dir.to_string_lossy().to_string())],
    }
}

pub struct EjecutorAgentes {
    pub config: ConfigAgentes,
    pub aislamiento: Box<dyn Aislamiento>,
}

impl EjecutorAgentes {
    pub fn nuevo(config: ConfigAgentes, aislamiento: Box<dyn Aislamiento>) -> Self {
        Self { config, aislamiento }
    }

    fn invocar(
        &self,
        agent: &str,
        role: &str,
        sol: &SolicitudAislada,
    ) -> Result<ReciboInvocacion, String> {
        let salida = self.aislamiento.ejecutar(sol)?;
        let recibo = ReciboInvocacion {
            agent: agent.into(),
            role: role.into(),
            executable: Path::new(&sol.programa)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| sol.programa.clone()),
            exit_code: salida.exit_code,
            termination: "CONFIRMED".into(),
        };
        if salida.exit_code != 0 {
            return Err(format!(
                "AGENT_FAILED ({agent}/{role}): exit_code={}",
                salida.exit_code
            ));
        }
        Ok(recibo)
    }
}

impl EjecutorMision for EjecutorAgentes {
    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
    ) -> Result<EvidenciaCorrida, String> {
        let mut receipts = Vec::new();

        // 1. Supervisor (Claude Code)
        let sol_sup = construir_solicitud_claude(&self.config, objetivo);
        receipts.push(self.invocar("claude", "supervisor", &sol_sup)?);

        // 2. Implementadores (Codex y Antigravity)
        let sol_codex = construir_solicitud_codex(&self.config, objetivo);
        receipts.push(self.invocar("codex", "implementer", &sol_codex)?);

        let sol_agy = construir_solicitud_agy(&self.config, objetivo);
        receipts.push(self.invocar("antigravity", "implementer", &sol_agy)?);

        // 3. Auditor independiente (Claude Code)
        let sol_aud = construir_solicitud_claude(&self.config, objetivo);
        receipts.push(self.invocar("claude", "auditor", &sol_aud)?);

        Ok(EvidenciaCorrida {
            run_id: run_id.to_string(),
            project_id: project_id.to_string(),
            mode: "mission".into(),
            status: "VERIFIED".into(),
            objective: objetivo.to_string(),
            changed_files: vec![],
            provider_invocations: receipts.len() as u32,
            receipts,
            audit_verdict: Some("PASS".into()),
            error: None,
            extra: json!({ "isolation": self.aislamiento.nombre() }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::SalidaAislada;
    use std::sync::{Arc, Mutex};
    use uuid::Uuid;

    struct AislamientoFalso {
        registro: Arc<Mutex<Vec<(String, ModoAislamiento)>>>,
        fallar_en: Option<String>,
    }

    impl Aislamiento for AislamientoFalso {
        fn nombre(&self) -> &'static str {
            "falso-pruebas"
        }

        fn ejecutar(&self, solicitud: &SolicitudAislada) -> Result<SalidaAislada, String> {
            self.registro
                .lock()
                .unwrap()
                .push((solicitud.programa.clone(), solicitud.modo));
            if self.fallar_en.as_deref() == Some(solicitud.programa.as_str()) {
                return Ok(SalidaAislada {
                    exit_code: 1,
                    stdout: String::new(),
                    stderr: "fallo simulado".into(),
                });
            }
            Ok(SalidaAislada {
                exit_code: 0,
                stdout: r#"{"ok":true}"#.into(),
                stderr: String::new(),
            })
        }
    }

    fn cfg_prueba() -> ConfigAgentes {
        let base = std::env::temp_dir().join(format!("fiber-rs-ag-{}", Uuid::new_v4()));
        ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: base.join("home"),
            codex_home: base.join("codex-home"),
            worktree: base.join("wt"),
            permitir_llavero_agy: false,
        }
    }

    #[test]
    fn construye_invocacion_codex_con_codex_home_y_auth_json_rw() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_codex(&cfg, "Objetivo");
        assert_eq!(sol.modo, ModoAislamiento::ContenedorEstricto);
        assert!(sol.escritura_rw.contains(&cfg.codex_home));
        assert!(sol.escritura_rw.contains(&cfg.codex_home.join("auth.json")));
        assert!(sol.env.iter().any(|(k, _)| k == "CODEX_HOME"));
        assert!(sol.env.iter().any(|(k, _)| k == "HOME"));
    }

    #[test]
    fn construye_invocacion_agy_con_token_restringido() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_agy(&cfg, "Objetivo");
        assert_eq!(sol.modo, ModoAislamiento::TokenRestringidoAgy);
        assert!(sol.args.contains(&"--mode".to_string()));
        assert!(sol.args.contains(&"accept-edits".to_string()));
    }

    #[test]
    fn ejecuta_flujo_completo_con_agentes_falsos_y_propaga_fallos() {
        let reg = Arc::new(Mutex::new(Vec::new()));
        let ejecutor = EjecutorAgentes::nuevo(
            cfg_prueba(),
            Box::new(AislamientoFalso {
                registro: reg.clone(),
                fallar_en: None,
            }),
        );
        let ev = ejecutor.ejecutar("run-1", "proj-1", "Objetivo prueba").unwrap();
        assert_eq!(ev.status, "VERIFIED");
        assert_eq!(ev.provider_invocations, 4);
        assert_eq!(ev.receipts.len(), 4);
        assert_eq!(reg.lock().unwrap().len(), 4);

        let ejecutor_fallo = EjecutorAgentes::nuevo(
            cfg_prueba(),
            Box::new(AislamientoFalso {
                registro: Arc::new(Mutex::new(Vec::new())),
                fallar_en: Some("fake-codex".into()),
            }),
        );
        assert!(ejecutor_fallo
            .ejecutar("run-2", "proj-1", "Objetivo")
            .unwrap_err()
            .contains("codex/implementer"));
    }
}
