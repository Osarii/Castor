use crate::{
    agents::ejecutor_desde_env, evidence::EvidenciaCorrida, mission::ManifiestoMision,
    runner::EjecutorMision,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{atomic::AtomicBool, Arc},
};

pub struct EjecutorReal {
    data: PathBuf,
}
impl EjecutorReal {
    pub fn nuevo(data: PathBuf) -> Self {
        Self { data }
    }
}
impl EjecutorMision for EjecutorReal {
    fn ejecutar(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        Err("El despacho MCP requiere manifiesto validado".into())
    }
    fn ejecutar_manifiesto_con_cuenta(
        &self,
        m: &ManifiestoMision,
        run: &str,
        c: &Arc<AtomicBool>,
        cuentas: [Option<&str>; 3],
        _: &Path,
    ) -> Result<EvidenciaCorrida, String> {
        let repo = super::repos::validar_despacho(&m.project.repo, &self.data, run)?;
        let mut manifiesto = m.clone();
        manifiesto.project.repo = repo.to_str().ok_or("Ruta de repositorio inválida")?.to_owned();
        let mut env: HashMap<String, String> = std::env::vars().collect();
        env.insert(
            "ORCHESTOR_DATA_DIR".into(),
            self.data.to_string_lossy().into_owned(),
        );
        permitir_llavero_guardado(&self.data, &mut env);
        for (clave, id) in [("CASTOR_CUENTA_CODEX", cuentas[0]), ("CASTOR_CUENTA_CLAUDE", cuentas[1]), ("CASTOR_CUENTA_AGY", cuentas[2])] { if let Some(id) = id { env.insert(clave.into(), id.into()); } }
        ejecutor_desde_env(manifiesto, &env)?.ejecutar(run, &m.project.id, &m.objective, c)
    }
}

/// Mismo ajuste «Permitir que Claude use el llavero» que guarda la app en su carpeta de datos.
/// Sin archivo (o si no dice `true`) el sandbox sigue bloqueando el llavero.
fn permitir_llavero_guardado(data: &Path, env: &mut HashMap<String, String>) {
    let activo = cfg!(target_os = "macos")
        && std::fs::read(data.join("permitir_llavero_claude.json")).ok()
            .and_then(|b| serde_json::from_slice::<bool>(&b).ok())
            .unwrap_or(false);
    if activo {
        env.insert("CASTOR_CLAUDE_KEYCHAIN".into(), "1".into());
    }
}

#[cfg(test)]
mod tests {
    use crate::mission::{
        AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto,
        MISSION_SCHEMA,
    };
    use std::{collections::HashMap, process::Command};

    #[test]
    fn el_ajuste_guardado_del_llavero_solo_se_aplica_si_esta_activo() {
        let data = std::env::temp_dir().join(format!("quimera-mcp-llavero-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&data).unwrap();
        let leer = || {
            let mut env = HashMap::new();
            super::permitir_llavero_guardado(&data, &mut env);
            env.contains_key("CASTOR_CLAUDE_KEYCHAIN")
        };
        assert!(!leer());
        std::fs::write(data.join("permitir_llavero_claude.json"), "false").unwrap();
        assert!(!leer());
        std::fs::write(data.join("permitir_llavero_claude.json"), "true").unwrap();
        assert_eq!(leer(), cfg!(target_os = "macos"));
        std::fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn preflight_real_falla_cerrado_si_repo_o_agente_no_estan_disponibles() {
        let repo = std::env::temp_dir().join(format!("quimera-mcp-real-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo).unwrap();
        assert!(Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("git")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.com",
                "commit",
                "--allow-empty",
                "-qm",
                "base"
            ])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success());
        let head = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&repo)
            .output()
            .unwrap();
        let base = String::from_utf8(head.stdout).unwrap().trim().to_owned();
        let manifiesto = ManifiestoMision { turno: Default::default(),
            schema: MISSION_SCHEMA.into(),
            name: None,
            project: ProyectoManifiesto {
                id: "p".into(),
                repo: repo.to_string_lossy().into_owned(),
                base_commit: base,
                test_command: Some("true".into()),
            },
            objective: "prueba MCP".into(),
            plantilla: None,
            datos_proyecto: None,
            assignments: vec![AsignacionMision {
                id: "a".into(),
                agent: "codex".into(),
                write_scope: vec!["src/a.rs".into()],
                config: None,
            }],
            authorized_files: vec!["src/a.rs".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 1,
                max_repairs: Some(0),
                timeout_per_invocation_ms: None,
            }),
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
        };
        let mut env = HashMap::new();
        env.insert("HOME".into(), repo.to_string_lossy().into_owned());
        env.insert("ORCHESTOR_CODEX_BIN".into(), "/missing/codex".into());
        env.insert("ORCHESTOR_CLAUDE_BIN".into(), "/missing/claude".into());
        env.insert("PATH".into(), "/missing".into());
        let error = match crate::agents::ejecutor_desde_env(manifiesto.clone(), &env) {
            Ok(_) => panic!("agente inexistente fue aceptado"),
            Err(e) => e,
        };
        assert!(error.contains("AGENT_NOT_INSTALLED"));
        let mut cambiado = manifiesto;
        cambiado.project.base_commit = "0000000000000000000000000000000000000000".into();
        let error = match crate::agents::ejecutor_desde_env(cambiado, &env) {
            Ok(_) => panic!("repo cambiado fue aceptado"),
            Err(e) => e,
        };
        assert!(error.contains("repositorio cambió"));
        let _ = std::fs::remove_dir_all(repo);
    }
}
