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
        let agente = if sol.programa == self.cfg.claude_bin { "claude" }
            else if sol.programa == self.cfg.codex_bin { "codex" }
            else if sol.programa == self.cfg.agy_bin { "agy" } else { "herramienta" };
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
    // Codex nativo y los proveedores sin bloqueo verificable conservan sus herramientas actuales.
    if !cfg!(target_os = "macos") || !matches!(agente, "claude" | "herramienta") { return Ok(None); }
    let es_claude = sol.programa == cfg.claude_bin;
    // Solo se comprueba la existencia; nunca se lee la sesión.
    if es_claude && !cfg.claude_config_dir.join(".credentials.json").exists() { return Ok(None); }
    let tmp = std::env::temp_dir().join(format!("quimera-privado-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&tmp).map_err(|e| format!("No se pudo crear el temporal privado: {e}"))?;
    let temporal = Temporal(tmp.clone());
    let tmp = std::fs::canonicalize(tmp).map_err(|e| format!("Temporal privado inválido: {e}"))?;
    sol.modo = ModoAislamiento::ProyectoPrivado;
    sol.permitir_llavero_agy = false;
    let escribe_proyecto = sol.escritura_rw.contains(&sol.cwd);
    sol.escritura_rw = vec![tmp.clone()];
    sol.denegadas.push(cfg.codex_home.clone());
    if cfg.agy_home != cfg.home_dir { sol.denegadas.push(cfg.agy_home.clone()); }
    if es_claude { sol.escritura_rw.push(cfg.claude_config_dir.clone()); }
    else { sol.denegadas.push(cfg.claude_config_dir.clone()); }
    if escribe_proyecto { sol.escritura_rw.insert(0, sol.cwd.clone()); }
    if es_claude && (rol == "implementer" || rol == "reparación") {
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
        ("TMPDIR".into(), tmp.to_string_lossy().into_owned()),
        ("XDG_CACHE_HOME".into(), tmp.to_string_lossy().into_owned()),
        ("BUN_INSTALL_CACHE_DIR".into(), tmp.to_string_lossy().into_owned()),
        ("npm_config_cache".into(), tmp.join("npm").to_string_lossy().into_owned()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
        ("GIT_TERMINAL_PROMPT".into(), "0".into()),
        ("GIT_CONFIG_COUNT".into(), "1".into()),
        ("GIT_CONFIG_KEY_0".into(), "credential.helper".into()),
        ("GIT_CONFIG_VALUE_0".into(), String::new()),
    ]);
    if es_claude {
        sol.env.push(("CLAUDE_CONFIG_DIR".into(), cfg.claude_config_dir.to_string_lossy().into_owned()));
    }
    Ok(Some(temporal))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> (ConfigAgentes, Temporal) {
        let base = std::env::temp_dir().join(format!("quimera-permisos-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(base.join(".claude")).unwrap();
        let base = base.canonicalize().unwrap();
        let cfg = ConfigAgentes { claude_bin: "claude".into(), codex_bin: "codex".into(), agy_bin: "agy".into(), home_dir: base.clone(), codex_home: base.join("codex"), claude_config_dir: base.join(".claude"), agy_home: base.join("agy"), worktree: base.join("proyecto"), permitir_llavero_agy: true, permitir_llavero_claude: true };
        (cfg, Temporal(base))
    }

    fn proteccion(cfg: ConfigAgentes, modo: ModoPermisos) -> Proteccion {
        Proteccion { aislamiento: Arc::from(crate::isolation::aislamiento_nativo()), cfg, modo: Some(modo) }
    }

    #[test]
    fn sin_sesion_por_archivo_no_modifica_ninguna_opcion_del_cli() {
        let (mut cfg, _base) = config();
        for propia in [false, true] {
            if propia { cfg.claude_config_dir = cfg.home_dir.join("cuenta-propia"); }
            let mut sol = crate::agents::construir_solicitud_claude(&cfg, "p").unwrap();
            sol.env.push(("TOKEN_PRESTADO".into(), "sin-cambio".into()));
            let antes = format!("{sol:?}");
            for modo in [ModoPermisos::Completo, ModoPermisos::Medio] {
                let (despues, temporal) = proteccion(cfg.clone(), modo).solicitud(&sol).unwrap();
                assert!(temporal.is_none());
                assert_eq!(format!("{despues:?}"), antes);
                assert_eq!(despues.env.iter().any(|(k, _)| k == "CLAUDE_CONFIG_DIR"), propia);
            }
        }
    }

    #[test]
    fn herramientas_no_reciben_sesion_ni_cargo_home_temporal() {
        if !cfg!(target_os = "macos") { return; }
        let (cfg, _base) = config();
        let mut sol = crate::agents::construir_solicitud_claude(&cfg, "p").unwrap();
        sol.programa = "/bin/sh".into();
        sol.escritura_rw.push(sol.cwd.clone());
        sol.env.extend([("CLAUDE_CONFIG_DIR".into(), cfg.claude_config_dir.display().to_string()),
            ("CARGO_TARGET_DIR".into(), "destino-existente".into())]);
        let (sol, temporal) = proteccion(cfg.clone(), ModoPermisos::Completo).solicitud(&sol).unwrap();
        assert!(temporal.is_some());
        assert!(sol.escritura_rw.contains(&sol.cwd));
        assert!(!sol.escritura_rw.contains(&cfg.claude_config_dir));
        for ruta in [&cfg.claude_config_dir, &cfg.codex_home, &cfg.agy_home] { assert!(sol.denegadas.contains(ruta)); }
        #[cfg(target_os = "macos")]
        {
            let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            for ruta in [&cfg.claude_config_dir, &cfg.codex_home, &cfg.agy_home] {
                assert!(perfil.contains(&format!("(deny file-read* file-write* (subpath \"{}\"))", ruta.display())));
            }
            assert!(perfil.contains(&format!("(deny file-read* file-write* (subpath \"{}\"))", cfg.home_dir.join(".claude.json").display())));
        }
        assert!(!sol.env.iter().any(|(k, _)| matches!(k.as_str(), "CLAUDE_CONFIG_DIR" | "CODEX_HOME" | "CARGO_HOME")));
        assert!(sol.env.contains(&("CARGO_TARGET_DIR".into(), "destino-existente".into())));
        assert!(!sol.args.contains(&"bypassPermissions".into()));
    }

    #[test]
    fn libertad_solo_con_bloqueo_y_temporal_se_limpia() {
        let (cfg, _base) = config();
        let mut sol = crate::agents::construir_solicitud_codex(&cfg, "p").unwrap();
        let antes = format!("{sol:?}");
        assert!(preparar(&mut sol, &cfg, Some(ModoPermisos::Completo), "codex", "implementer").unwrap().is_none());
        assert_eq!(format!("{sol:?}"), antes);
        if !cfg!(target_os = "macos") { return; }
        // El contenido no es una credencial válida: la decisión depende solo de que exista.
        std::fs::write(cfg.claude_config_dir.join(".credentials.json"), "sin-credenciales").unwrap();
        sol.programa = cfg.claude_bin.clone();
        sol.args = vec!["--permission-mode".into(), "acceptEdits".into(), "--disallowedTools".into(), "Bash".into(), "--restricted".into(), "--safe-mode".into()];
        sol.env.push(("GITHUB_TOKEN".into(), "no-heredar".into()));
        let temporal = preparar(&mut sol, &cfg, Some(ModoPermisos::Completo), "claude", "implementer").unwrap().unwrap();
        let ruta = temporal.0.clone();
        assert!(ruta.is_dir());
        assert!(sol.args.contains(&"bypassPermissions".into()));
        assert!(!sol.args.contains(&"Bash".into()));
        assert!(!sol.env.iter().any(|(k, _)| k == "GITHUB_TOKEN" || k == "CODEX_HOME"));
        assert!(!sol.env.iter().any(|(k, _)| k == "CARGO_HOME"));
        assert!(!sol.permitir_llavero_agy);
        assert_eq!(sol.modo, ModoAislamiento::ProyectoPrivado);
        drop(temporal);
        assert!(!ruta.exists());
    }
}
