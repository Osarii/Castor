//! Capacidades efectivas por proveedor. No modifica las solicitudes heredadas.
use crate::agents::ConfigAgentes;
use crate::isolation::{ModoAislamiento, SolicitudAislada};
use crate::permisos::ModoPermisos;
use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicBool};
use crate::isolation::{Aislamiento, SalidaAislada, CanalSalida};

pub(crate) fn envolver(aislamiento: Arc<dyn Aislamiento>, cfg: ConfigAgentes, modo: Option<ModoPermisos>) -> Arc<dyn Aislamiento> {
    if matches!(modo, Some(ModoPermisos::Completo | ModoPermisos::Medio)) {
        Arc::new(Proteccion { aislamiento, cfg, modo })
    } else { aislamiento }
}

struct Proteccion { aislamiento: Arc<dyn Aislamiento>, cfg: ConfigAgentes, modo: Option<ModoPermisos> }
impl Proteccion {
    fn solicitud(&self, sol: &SolicitudAislada) -> Result<(SolicitudAislada, Option<Temporal>), String> {
        let mut sol = sol.clone();
        let agente = if sol.programa == self.cfg.codex_bin { "codex" }
            else if sol.programa == self.cfg.agy_bin { "agy" } else { "claude" };
        let rol = if sol.args.iter().any(|a| a == "acceptEdits") { "implementer" } else { "herramienta" };
        let temporal = preparar(&mut sol, &self.cfg, self.modo, agente, rol)?;
        Ok((sol, temporal))
    }
}
impl Aislamiento for Proteccion {
    fn nombre(&self) -> &'static str { self.aislamiento.nombre() }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let (sol, _temporal) = self.solicitud(sol)?;
        self.aislamiento.ejecutar(&sol)
    }
    fn ejecutar_cancelable(&self, sol: &SolicitudAislada, cancelado: &AtomicBool) -> Result<SalidaAislada, String> {
        let (sol, _temporal) = self.solicitud(sol)?;
        self.aislamiento.ejecutar_cancelable(&sol, cancelado)
    }
    fn ejecutar_cancelable_con_lineas(&self, sol: &SolicitudAislada, cancelado: &AtomicBool, callback: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
        let (sol, _temporal) = self.solicitud(sol)?;
        self.aislamiento.ejecutar_cancelable_con_lineas(&sol, cancelado, callback)
    }
}

pub(crate) struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

pub(crate) fn preparar(
    sol: &mut SolicitudAislada, cfg: &ConfigAgentes,
    modo: Option<ModoPermisos>, agente: &str, rol: &str,
) -> Result<Option<Temporal>, String> {
    if !matches!(modo, Some(ModoPermisos::Completo | ModoPermisos::Medio)) { return Ok(None); }
    sol.env.retain(|(k, _)| matches!(k.as_str(), "HOME" | "CODEX_HOME" | "CLAUDE_CONFIG_DIR" | "CARGO_TARGET_DIR" | "LANG" | "TMPDIR"));
    // Codex nativo y los proveedores sin bloqueo verificable conservan sus herramientas actuales.
    if !cfg!(target_os = "macos") || agente != "claude" { return Ok(None); }
    let tmp = std::env::temp_dir().join(format!("quimera-privado-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&tmp).map_err(|e| format!("No se pudo crear el temporal privado: {e}"))?;
    let temporal = Temporal(tmp.clone());
    let tmp = std::fs::canonicalize(tmp).map_err(|e| format!("Temporal privado inválido: {e}"))?;
    sol.modo = ModoAislamiento::ProyectoPrivado;
    sol.permitir_llavero_agy = false;
    let escribe_proyecto = sol.escritura_rw.contains(&sol.cwd);
    sol.escritura_rw = vec![cfg.claude_config_dir.clone(), tmp.clone()];
    if escribe_proyecto { sol.escritura_rw.insert(0, sol.cwd.clone()); }
    if rol == "implementer" || rol == "reparación" {
        if let Some(i) = sol.args.iter().position(|a| a == "--disallowedTools") {
            sol.args.drain(i..i + 2);
        }
        sol.args.retain(|a| a != "--restricted" && a != "--safe-mode");
        if let Some(i) = sol.args.iter().position(|a| a == "--permission-mode") {
            sol.args[i + 1] = "bypassPermissions".into();
        }
    }
    // Lista positiva: también elimina préstamos de secretos para el implementador.
    sol.env.retain(|(k, _)| k == "CARGO_TARGET_DIR" || k == "LANG");
    sol.env.extend([
        ("HOME".into(), cfg.home_dir.to_string_lossy().into_owned()),
        ("CLAUDE_CONFIG_DIR".into(), cfg.claude_config_dir.to_string_lossy().into_owned()),
        ("TMPDIR".into(), tmp.to_string_lossy().into_owned()),
        ("XDG_CACHE_HOME".into(), tmp.to_string_lossy().into_owned()),
        ("BUN_INSTALL_CACHE_DIR".into(), tmp.to_string_lossy().into_owned()),
        ("npm_config_cache".into(), tmp.join("npm").to_string_lossy().into_owned()),
        ("CARGO_HOME".into(), tmp.join("cargo").to_string_lossy().into_owned()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
        ("GIT_TERMINAL_PROMPT".into(), "0".into()),
        ("GIT_CONFIG_COUNT".into(), "1".into()),
        ("GIT_CONFIG_KEY_0".into(), "credential.helper".into()),
        ("GIT_CONFIG_VALUE_0".into(), String::new()),
    ]);
    Ok(Some(temporal))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn libertad_solo_con_bloqueo_y_temporal_se_limpia() {
        let base = std::env::temp_dir();
        let cfg = ConfigAgentes { claude_bin: "claude".into(), codex_bin: "codex".into(), agy_bin: "agy".into(), home_dir: base.clone(), codex_home: base.join("codex"), claude_config_dir: base.join("claude"), agy_home: base.join("agy"), worktree: base, permitir_llavero_agy: true, permitir_llavero_claude: true };
        let mut sol = crate::agents::construir_solicitud_codex(&cfg, "p").unwrap();
        let antes = format!("{sol:?}");
        assert!(preparar(&mut sol, &cfg, Some(ModoPermisos::Completo), "codex", "implementer").unwrap().is_none());
        assert_eq!(format!("{sol:?}"), antes);
        if !cfg!(target_os = "macos") { return; }
        sol.args = vec!["--permission-mode".into(), "acceptEdits".into(), "--disallowedTools".into(), "Bash".into(), "--restricted".into(), "--safe-mode".into()];
        sol.env.push(("GITHUB_TOKEN".into(), "no-heredar".into()));
        let temporal = preparar(&mut sol, &cfg, Some(ModoPermisos::Completo), "claude", "implementer").unwrap().unwrap();
        let ruta = temporal.0.clone();
        assert!(ruta.is_dir());
        assert!(sol.args.contains(&"bypassPermissions".into()));
        assert!(!sol.args.contains(&"Bash".into()));
        assert!(!sol.env.iter().any(|(k, _)| k == "GITHUB_TOKEN" || k == "CODEX_HOME"));
        assert!(!sol.permitir_llavero_agy);
        assert_eq!(sol.modo, ModoAislamiento::ProyectoPrivado);
        drop(temporal);
        assert!(!ruta.exists());
    }
}
