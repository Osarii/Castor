//! Ejecutor de agentes reales (Claude Code, Codex, Antigravity) detrás del `trait Aislamiento`.
//! Las rutas de ejecutables se resuelven por configuración, nunca fijadas en código.
//! En pruebas se usan únicamente scripts falsos; nunca se invocan agentes reales.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use serde_json::json;

use crate::evidence::{EvidenciaCorrida, VivoCorrida};
use crate::isolation::{Aislamiento, ModoAislamiento, SolicitudAislada};
use crate::mission::{ConfigModelo, ManifiestoMision};
use crate::mission_orchestration::{ejecutar_mision_plantilla, ejecutar_mision_s0};
use crate::proveedor_real::ProveedorMisionReal;
use crate::runner::EjecutorMision;
use crate::isolation::aislamiento_nativo;
use crate::safe_git::head_sha;

#[derive(Debug, Clone)]
pub struct ConfigAgentes {
    pub claude_bin: String,
    pub codex_bin: String,
    pub agy_bin: String,
    pub home_dir: PathBuf,
    pub codex_home: PathBuf,
    pub claude_config_dir: PathBuf,
    pub agy_home: PathBuf,
    pub worktree: PathBuf,
    pub permitir_llavero_agy: bool,
    pub permitir_llavero_claude: bool,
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
        // Si la app no define la variable, se usa la carpeta de Codex por omisión.
        let mut codex_home = req("ORCHESTOR_MISSION_CODEX_HOME").map(PathBuf::from)
            .unwrap_or_else(|_| home_dir.join(".codex"));
        let mut claude_config_dir = home_dir.join(".claude");
        let mut agy_home = home_dir.clone();
        if let Some(data) = env.get("ORCHESTOR_DATA_DIR").or_else(|| env.get("CASTOR_DATA_DIR")) {
            let cuentas = crate::cuentas_codex::AlmacenCuentas::nuevo(std::path::Path::new(data), &home_dir);
            let id = match env.get("CASTOR_CUENTA_CODEX") {
                Some(id) => Some(id.clone()),
                None => cuentas.elegida()?,
            };
            if let Some(id) = id { codex_home = cuentas.ruta(&id)?; }
            for (proveedor, clave) in [
                (crate::cuentas_agente::Proveedor::Claude, "CASTOR_CUENTA_CLAUDE"),
                (crate::cuentas_agente::Proveedor::Agy, "CASTOR_CUENTA_AGY"),
            ] {
                let cuentas = crate::cuentas_agente::AlmacenCuentas::para(std::path::Path::new(data), &home_dir, proveedor);
                let id = match env.get(clave) { Some(id) => Some(id.clone()), None => cuentas.elegida()? };
                if let Some(id) = id {
                    let ruta = cuentas.ruta(&id)?;
                    if proveedor == crate::cuentas_agente::Proveedor::Agy { agy_home = ruta; }
                    else { claude_config_dir = ruta; }
                }
            }
        }
        // Si no hay variable, el ejecutable se busca donde suele instalarse (PATH, ~/.local/bin…).
        // Si no aparece, queda la ruta faltante y el preflight falla cerrado con AGENT_NOT_INSTALLED.
        let bin = |clave: &str, id: &str| -> String {
            req(clave).ok().or_else(|| {
                crate::objetivo_proveedores::resolver_binario(id, Some(env)).map(|p| p.to_string_lossy().into_owned())
            }).unwrap_or_else(|| format!("{id} (no encontrado)"))
        };
        let permitir_llavero_agy = env
            .get("ORCHESTOR_AGY_KEYCHAIN_CLI")
            .map(|v| v == "1")
            .unwrap_or(false);
        let permitir_llavero_claude = env.get("CASTOR_CLAUDE_KEYCHAIN").is_some_and(|v| v == "1");

        Ok(Self {
            claude_bin: bin("ORCHESTOR_CLAUDE_BIN", "claude"),
            codex_bin: bin("ORCHESTOR_CODEX_BIN", "codex"),
            agy_bin: bin("ORCHESTOR_AGY_BIN", "agy"),
            home_dir,
            codex_home,
            claude_config_dir,
            agy_home,
            worktree,
            permitir_llavero_agy,
            permitir_llavero_claude,
        })
    }
}

fn cache_darwin_rw(prefijo: &str) -> Result<Vec<PathBuf>, String> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").ok_or_else(|| format!("{prefijo}_CACHE_UNAVAILABLE: falta HOME"))?;
        let ruta = PathBuf::from(home).join("Library/Caches");
        let ruta = ruta.to_str().ok_or_else(|| format!("{prefijo}_CACHE_UNAVAILABLE: ruta de caché inválida"))?;
        cache_darwin_rw_en(ruta, prefijo)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = prefijo;
        Ok(vec![])
    }
}

fn cache_darwin_rw_en(ruta: &str, prefijo: &str) -> Result<Vec<PathBuf>, String> {
    Ok(vec![std::fs::canonicalize(ruta)
        .map_err(|e| format!("{prefijo}_CACHE_UNAVAILABLE: no se pudo resolver {ruta}: {e}"))?])
}

#[cfg(target_os = "macos")]
fn directorio_usuario_darwin_rw() -> Result<PathBuf, String> {
    let tmp = std::env::var_os("TMPDIR").ok_or("CLAUDE_TEMP_UNAVAILABLE: falta TMPDIR")?;
    let ruta = std::fs::canonicalize(tmp).map_err(|e| format!("CLAUDE_TEMP_UNAVAILABLE: no se pudo resolver TMPDIR: {e}"))?;
    let usuario = ruta.parent().ok_or("CLAUDE_TEMP_UNAVAILABLE: TMPDIR sin directorio padre")?;
    if !usuario.starts_with("/private/var/folders") {
        return Err("CLAUDE_TEMP_UNAVAILABLE: TMPDIR fuera de /private/var/folders".into());
    }
    Ok(usuario.to_path_buf())
}

/// Construye la solicitud aislada para Claude Code (Supervisor o Auditor, solo lectura en worktree).
/// Entorno de Claude Code. `CLAUDE_CONFIG_DIR` solo se fija para cuentas con carpeta propia: aunque apunte
/// a `~/.claude`, el CLI buscaría otra entrada del llavero y perdería la sesión de la cuenta predeterminada.
fn entorno_claude(cfg: &ConfigAgentes) -> Vec<(String, String)> {
    let mut env = vec![("HOME".to_string(), cfg.home_dir.to_string_lossy().to_string())];
    if cfg.claude_config_dir != cfg.home_dir.join(".claude") {
        env.push(("CLAUDE_CONFIG_DIR".to_string(), cfg.claude_config_dir.to_string_lossy().to_string()));
    }
    env
}

pub fn construir_solicitud_claude(cfg: &ConfigAgentes, prompt: &str) -> Result<SolicitudAislada, String> {
    construir_solicitud_claude_con_cache(cfg, prompt, None)
}

fn construir_solicitud_claude_con_cache(cfg: &ConfigAgentes, prompt: &str, cache: Option<&str>) -> Result<SolicitudAislada, String> {
    let mut escritura_rw = match cache {
        Some(ruta) => cache_darwin_rw_en(ruta, "CLAUDE")?,
        None => cache_darwin_rw("CLAUDE")?,
    };
    escritura_rw.push(cfg.claude_config_dir.clone());
    #[cfg(target_os = "macos")]
    escritura_rw.push(directorio_usuario_darwin_rw()?);
    Ok(SolicitudAislada {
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
        escritura_rw,
        permitir_red: true,
        modo: ModoAislamiento::ContenedorEstricto,
        denegadas: vec![], permitir_llavero_agy: cfg.permitir_llavero_claude,
        env: entorno_claude(cfg),
        timeout_ms: None,
    })
}

/// Construye la solicitud aislada para Codex (AppContainer en Windows / sandbox nativo en macOS).
/// Incluye `HOME`, `CODEX_HOME` y permisos de escritura en `codex_home` y `codex_home/auth.json`
/// (necesario en Windows porque la DACL de `auth.json` no hereda).
pub fn construir_solicitud_codex(cfg: &ConfigAgentes, prompt: &str) -> Result<SolicitudAislada, String> {
    let auth_json = cfg.codex_home.join("auth.json");
    let escritura_rw = vec![cfg.worktree.clone(), cfg.codex_home.clone(), auth_json];
    Ok(SolicitudAislada {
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
        escritura_rw,
        permitir_red: true,
        modo: if cfg!(target_os = "macos") { ModoAislamiento::NativoDelAgente } else { ModoAislamiento::ContenedorEstricto },
        denegadas: vec![], permitir_llavero_agy: false,
        env: vec![
            ("HOME".into(), cfg.home_dir.to_string_lossy().to_string()),
            ("CODEX_HOME".into(), cfg.codex_home.to_string_lossy().to_string()),
        ],
        timeout_ms: None,
    })
}

/// Construye la solicitud aislada para Antigravity (`agy`).
/// En Windows usa token restringido (`ModoAislamiento::TokenRestringidoAgy`) para conservar
/// acceso al Administrador de credenciales; en macOS usa `sandbox-exec` y el llavero sigue siendo opt-in.
pub fn construir_solicitud_agy(cfg: &ConfigAgentes, prompt: &str) -> Result<SolicitudAislada, String> {
    construir_solicitud_agy_con_cache(cfg, prompt, None)
}

fn construir_solicitud_agy_con_cache(cfg: &ConfigAgentes, prompt: &str, cache: Option<&str>) -> Result<SolicitudAislada, String> {
    let mut escritura_rw = vec![cfg.worktree.clone()];
    #[cfg(target_os = "macos")]
    {
        escritura_rw.push(cfg.agy_home.join(".gemini"));
        escritura_rw.extend(match cache {
            Some(ruta) => cache_darwin_rw_en(ruta, "AGY")?,
            None => cache_darwin_rw("AGY")?,
        });
        escritura_rw.push(directorio_usuario_darwin_rw()?);
        escritura_rw.push(std::env::temp_dir());
    }
    // Sintaxis `command(<prefijo>)` documentada en ~/.gemini/antigravity-cli/builtin/skills/automation/SKILL.md.
    const AGY_COMANDOS_SEGUROS: &[&str] = &[
        "command(ls)", "command(pwd)", "command(cat)", "command(head)", "command(tail)",
        "command(grep)", "command(git status)", "command(git diff)",
        "command(git log)", "command(sleep)",
    ];
    let configuracion_permisos = serde_json::json!({"permissions": {"allow": AGY_COMANDOS_SEGUROS}});
    Ok(SolicitudAislada {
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
            "--settings".into(),
            serde_json::to_string(&configuracion_permisos).expect("la configuración de permisos es JSON válido"),
        ],
        cwd: cfg.worktree.clone(),
        lectura_rx: vec![cfg.worktree.clone(), cfg.agy_home.join(".gemini")],
        escritura_rw,
        permitir_red: true,
        modo: ModoAislamiento::TokenRestringidoAgy,
        denegadas: vec![], permitir_llavero_agy: cfg.permitir_llavero_agy,
        env: vec![
            ("HOME".into(), cfg.agy_home.to_string_lossy().to_string()),
        ],
        timeout_ms: None,
    })
}

/// Tipo de rol: revisión (supervisor o auditor, solo lectura) o implementación (escribe su alcance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RolAgente {
    Revision,
    Implementacion,
}

pub fn aplicar_modelo(sol: &mut SolicitudAislada, agente: &str, cfg: &ConfigModelo) {
    let flags: Vec<String> = match agente {
        "claude" => cfg.modelo.iter().flat_map(|m| ["--model".into(), m.clone()]).chain(cfg.esfuerzo.iter().flat_map(|e| ["--effort".into(), e.clone()])).collect(),
        "codex" => cfg.modelo.iter().flat_map(|m| ["-m".into(), m.clone()]).chain(cfg.esfuerzo.iter().flat_map(|e| ["-c".into(), format!("model_reasoning_effort={e}")])).collect(),
        "antigravity" | "agy" => cfg.modelo.iter().flat_map(|m| ["--model".into(), m.clone()]).chain(cfg.esfuerzo.iter().flat_map(|e| ["--effort".into(), e.clone()])).collect(),
        _ => return,
    };
    if flags.is_empty() { return; }
    if agente == "codex" {
        let i = sol.args.iter().position(|a| a == "exec").map(|i| i + 1).unwrap_or(0);
        sol.args.splice(i..i, flags);
    } else {
        let i = sol.args.iter().position(|a| a == "-p").unwrap_or(sol.args.len());
        sol.args.splice(i..i, flags);
    }
}

/// Construye la solicitud de cualquier agente soportado para cualquier rol.
/// Un agente desconocido falla cerrado con `AGENT_UNSUPPORTED`.
pub fn construir_solicitud_rol(
    cfg: &ConfigAgentes,
    agente: &str,
    rol: RolAgente,
    prompt: &str,
) -> Result<SolicitudAislada, String> {
    construir_solicitud_rol_con_cache(cfg, agente, rol, prompt, None)
}

fn construir_solicitud_rol_con_cache(
    cfg: &ConfigAgentes, agente: &str, rol: RolAgente, prompt: &str, cache: Option<&str>,
) -> Result<SolicitudAislada, String> {
    let mut sol = match agente {
        "claude" => construir_solicitud_claude_con_cache(cfg, prompt, cache)?,
        "codex" => construir_solicitud_codex(cfg, prompt)?,
        "antigravity" | "agy" => construir_solicitud_agy_con_cache(cfg, prompt, cache)?,
        otro => {
            return Err(format!(
                "AGENT_UNSUPPORTED: el agente '{otro}' no está soportado; usa claude, codex o antigravity"
            ))
        }
    };
    match (agente, rol) {
        // Claude base ya es solo lectura (`plan`); como implementador acepta ediciones
        // solo dentro del worktree, sin Bash, bajo el contenedor estricto.
        ("claude", RolAgente::Implementacion) => {
            let i = sol.args.iter().position(|a| a == "plan").ok_or("CLAUDE_ARGS_INVALID")?;
            sol.args[i] = "acceptEdits".into();
            sol.args.splice(0..0, ["--disallowedTools".to_string(), "Bash".to_string()]);
            sol.escritura_rw.insert(0, cfg.worktree.clone());
        }
        ("codex", RolAgente::Revision) => {
            let i = sol.args.iter().position(|a| a == "workspace-write").ok_or("CODEX_ARGS_INVALID")?;
            sol.args[i] = "read-only".into();
            sol.escritura_rw.retain(|r| r != &cfg.worktree);
        }
        ("antigravity" | "agy", RolAgente::Revision) => {
            let i = sol.args.iter().position(|a| a == "accept-edits").ok_or("AGY_ARGS_INVALID")?;
            sol.args[i] = "plan".into();
            sol.escritura_rw.retain(|r| r != &cfg.worktree);
        }
        _ => {}
    }
    Ok(sol)
}

/// Comprueba que el ejecutable de cada agente usado exista; si falta, falla cerrado.
pub fn verificar_agentes_instalados(cfg: &ConfigAgentes, agentes: &[String]) -> Result<(), String> {
    for agente in agentes {
        let bin = match agente.as_str() {
            "claude" => &cfg.claude_bin,
            "codex" => &cfg.codex_bin,
            "antigravity" | "agy" => &cfg.agy_bin,
            otro => return Err(format!("AGENT_UNSUPPORTED: el agente '{otro}' no está soportado; usa claude, codex o antigravity")),
        };
        if !std::path::Path::new(bin).is_file() {
            return Err(format!(
                "AGENT_NOT_INSTALLED: el agente '{agente}' no está instalado (no se encontró {bin}); instálalo o elige otro agente para ese rol"
            ));
        }
    }
    Ok(())
}

pub struct EjecutorAgentes {
    pub config: ConfigAgentes,
    pub manifiesto: ManifiestoMision,
    pub comando_pruebas: Vec<String>,
    pub exigir_canario: bool,
    pub aislamiento: Arc<dyn Aislamiento>,
    vivos: Arc<std::sync::Mutex<HashMap<String, VivoCorrida>>>,
    /// Carpeta de plantillas `.zip` (`ORCHESTOR_PLANTILLAS_DIR`) para misiones con `plantilla`.
    pub plantillas_dir: Option<PathBuf>,
    pub actividad_data_dir: Option<PathBuf>,
}

impl EjecutorAgentes {
    pub fn nuevo(
        config: ConfigAgentes,
        manifiesto: ManifiestoMision,
        comando_pruebas: Vec<String>,
        exigir_canario: bool,
        aislamiento: Arc<dyn Aislamiento>,
    ) -> Self {
        Self {
            config,
            manifiesto,
            comando_pruebas,
            exigir_canario,
            aislamiento,
            vivos: Default::default(),
            plantillas_dir: None,
            actividad_data_dir: None,
        }
    }

    pub fn con_plantillas(mut self, dir: Option<PathBuf>) -> Self {
        self.plantillas_dir = dir;
        self
    }

    pub fn con_directorio_actividad(mut self, dir: Option<PathBuf>) -> Self {
        self.actividad_data_dir = dir;
        self
    }
}

/// Preflight y construcción compartidos por Tauri y el CLI.
pub fn ejecutor_desde_env(manifiesto: ManifiestoMision, env: &HashMap<String, String>) -> Result<Arc<dyn EjecutorMision>, String> {
    let repo = PathBuf::from(&manifiesto.project.repo);
    if head_sha(&repo)? != manifiesto.project.base_commit {
        return Err("El repositorio cambió desde el commit base del manifiesto".into());
    }
    crate::preparacion::plan_aprobado(&repo, &manifiesto.project.base_commit,
        env.get("ORCHESTOR_DATA_DIR").filter(|d| !d.is_empty()).map(std::path::Path::new))?;
    crate::mission::validar_roles(&manifiesto)?;
    let config = ConfigAgentes::desde_env(env, repo)?;
    verificar_agentes_instalados(&config, &manifiesto.agentes_usados())?;
    // Sin comando en el manifiesto se deduce del repositorio; una web sin pruebas (o aún vacía) solo exige que exista una página.
    let pruebas = manifiesto.project.test_command.clone().filter(|c| !c.trim().is_empty())
        .or_else(|| crate::objetivo_completar::detectar_comando_pruebas(std::path::Path::new(&manifiesto.project.repo)))
        .or_else(|| crate::objetivo_completar::comando_pagina_estatica(std::path::Path::new(&manifiesto.project.repo)))
        .ok_or("No sé cómo probar este proyecto: indica un comando de pruebas en su contexto")?;
    let pruebas = pruebas.as_str();
    #[cfg(windows)]
    let comando = vec!["cmd".into(), "/C".into(), pruebas.into()];
    #[cfg(not(windows))]
    let comando = vec!["sh".into(), "-c".into(), pruebas.into()];
    let plantillas = env.get("ORCHESTOR_PLANTILLAS_DIR").filter(|d| !d.is_empty()).map(PathBuf::from);
    let actividad = env.get("ORCHESTOR_DATA_DIR").filter(|d| !d.is_empty()).map(PathBuf::from);
    Ok(Arc::new(
        EjecutorAgentes::nuevo(config, manifiesto, comando, true, Arc::from(aislamiento_nativo()))
            .con_plantillas(plantillas)
            .con_directorio_actividad(actividad),
    ))
}

/// El agente trabaja en el repo del manifiesto (en una fase concurrente, su worktree propio),
/// no en el que tenía el ejecutor al crearse.
fn config_para_manifiesto(base: &ConfigAgentes, manifiesto: &ManifiestoMision) -> ConfigAgentes {
    let mut config = base.clone();
    config.worktree = PathBuf::from(&manifiesto.project.repo);
    config
}

impl EjecutorMision for EjecutorAgentes {
    fn ejecutar_manifiesto_con_cuenta(&self, manifiesto: &ManifiestoMision, run_id: &str, cancelado: &Arc<AtomicBool>, cuentas: [Option<&str>; 3], data: &std::path::Path) -> Result<EvidenciaCorrida, String> {
        let mut config = config_para_manifiesto(&self.config, manifiesto);
        if let Some(id) = cuentas[0] {
            config.codex_home = crate::cuentas_codex::AlmacenCuentas::nuevo(data, &config.home_dir).ruta(id)?;
        }
        if let Some(id) = cuentas[1] { config.claude_config_dir = crate::cuentas_agente::AlmacenCuentas::para(data, &config.home_dir, crate::cuentas_agente::Proveedor::Claude).ruta(id)?; }
        if let Some(id) = cuentas[2] { config.agy_home = crate::cuentas_agente::AlmacenCuentas::para(data, &config.home_dir, crate::cuentas_agente::Proveedor::Agy).ruta(id)?; }
        let mut ejecutor = Self::nuevo(config, manifiesto.clone(), self.comando_pruebas.clone(), self.exigir_canario, self.aislamiento.clone())
            .con_plantillas(self.plantillas_dir.clone())
            .con_directorio_actividad(self.actividad_data_dir.clone());
        ejecutor.vivos = self.vivos.clone();
        ejecutor.ejecutar(run_id, &manifiesto.project.id, &manifiesto.objective, cancelado)
    }

    fn progreso(&self, run_id: &str) -> Option<serde_json::Value> {
        self.vivos.lock().ok()?.get(run_id).map(VivoCorrida::instantanea)
    }

    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
        cancelado: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        let mut manifiesto = self.manifiesto.clone();
        if !objetivo.trim().is_empty() {
            manifiesto.objective = objetivo.to_string();
        }
        // Se verifica una sola vez, antes de cualquier agente; después el plan no se vuelve a leer.
        let plan = crate::preparacion::plan_aprobado(&self.config.worktree, &manifiesto.project.base_commit, self.actividad_data_dir.as_deref())?;
        // Solo se prepara un worktree creado por Quimera para la fase, nunca el repo del usuario.
        let es_fase = plan.is_some()
            && crate::safe_git::git_seguro(&self.config.worktree, &["branch", "--show-current"])?
                == crate::fases_git::nombre_rama(run_id);
        let vivo = VivoCorrida::nuevo();
        if let Ok(mut m) = self.vivos.lock() {
            m.insert(run_id.to_string(), vivo.clone());
        }
        let proveedor = ProveedorMisionReal::nuevo(
            self.config.clone(),
            self.aislamiento.clone(),
            self.comando_pruebas.clone(),
            self.exigir_canario,
            cancelado.clone(),
        )
        .con_timeout(manifiesto.budget.as_ref().and_then(|b| b.timeout_per_invocation_ms))
        .con_vivo(vivo)
        .con_contexto_auditoria(
            manifiesto.project.base_commit.clone(),
            manifiesto.authorized_files.clone(),
        )
        .con_objetivo_auditoria(&manifiesto.objective)
        .con_auditor(manifiesto.agente_auditor())
        .con_turno(manifiesto.turno.clone())
        .con_config_auditor(manifiesto.auditor_config.clone());
        let proveedor = proveedor.con_preparacion(plan);
        let proveedor = match &self.actividad_data_dir {
            Some(data) => proveedor.con_registro_actividad(data.clone(), run_id.to_string()),
            None => proveedor,
        };
        let mision = || match (&manifiesto.plantilla, &self.plantillas_dir) {
            (Some(_), Some(dir)) => Ok(ejecutar_mision_plantilla(&manifiesto, &proveedor, dir)),
            (Some(_), None) => Err("Falta ORCHESTOR_PLANTILLAS_DIR para una misión con plantilla".to_string()),
            (None, _) => Ok(ejecutar_mision_s0(&manifiesto, &proveedor)),
        };
        let (mut res, cierre) = if es_fase {
            proveedor.envolver_preparacion(&self.config.worktree, true, mision)?
        } else {
            (mision()?, Default::default())
        };
        if let Some(motivo) = cierre.arbol_alterado {
            res.status = "FAILED".into();
            res.reason = "LIMPIEZA_INTEGRIDAD".into();
            res.error = Some(motivo);
        }
        let audit_verdict = res.audit_verdict.map(|v| format!("{v:?}").to_ascii_uppercase());
        let dictamen = proveedor.ultimo_dictamen().unwrap_or_else(|| json!({
            "audit_findings": [], "audit_raw_verdict": null, "audit_response_excerpt": "",
        }));
        let file_diffs = crate::evidence::diff_fase(&self.config.worktree, &manifiesto.project.base_commit)?;

        Ok(EvidenciaCorrida {
            file_diffs,
            before_capture_id: None,
            after_capture_id: None,
            run_id: run_id.to_string(),
            project_id: project_id.to_string(),
            mode: "mission".into(),
            status: res.status,
            objective: manifiesto.objective,
            changed_files: res.changed_files,
            provider_invocations: res.provider_invocations,
            receipts: proveedor.recibos(),
            audit_verdict,
            reason: Some(res.reason),
            error: res.error,
            extra: json!({
                "isolation": self.aislamiento.nombre(),
                "cycles": res.cycles,
                "test_output": res.test_output,
                "limpieza_error": cierre.error_limpieza,
                "audit_findings": dictamen["audit_findings"],
                "audit_raw_verdict": dictamen["audit_raw_verdict"],
                "audit_response_excerpt": dictamen["audit_response_excerpt"],
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aplicar_config_modelo_respeta_argumentos_de_cada_agente() {
        let cfg = ConfigModelo { modelo: Some("model-x".into()), esfuerzo: Some("high".into()) };
        for (agente, mut args, expected) in [
            ("claude", vec!["-p".into(), "prompt".into()], vec!["--model", "model-x", "--effort", "high", "-p", "prompt"]),
            ("antigravity", vec!["-p".into(), "prompt".into()], vec!["--model", "model-x", "--effort", "high", "-p", "prompt"]),
            ("codex", vec!["exec".into(), "prompt".into()], vec!["exec", "-m", "model-x", "-c", "model_reasoning_effort=high", "prompt"]),
        ] {
            let mut sol = SolicitudAislada { programa: agente.into(), args: std::mem::take(&mut args), cwd: PathBuf::new(), lectura_rx: vec![], escritura_rw: vec![], permitir_red: false, modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false, env: vec![], timeout_ms: None };
            aplicar_modelo(&mut sol, agente, &cfg);
            assert_eq!(sol.args, expected.iter().map(|s| s.to_string()).collect::<Vec<_>>());
            assert_eq!(sol.args.last().map(String::as_str), Some("prompt"));
        }
    }

    #[test]
    fn config_vacia_no_cambia_args() {
        let mut sol = SolicitudAislada { programa: "claude".into(), args: vec!["-p".into(), "prompt".into()], cwd: PathBuf::new(), lectura_rx: vec![], escritura_rw: vec![], permitir_red: false, modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false, env: vec![], timeout_ms: None };
        let args = sol.args.clone();
        aplicar_modelo(&mut sol, "claude", &ConfigModelo::default());
        assert_eq!(sol.args, args);
    }

    #[test]
    fn proveedor_usa_directorio_de_cuenta_en_entorno_y_permisos() {
        let mut cfg = cfg_prueba();
        cfg.claude_config_dir = PathBuf::from("/tmp/cuenta-claude");
        cfg.agy_home = PathBuf::from("/tmp/cuenta-agy");
        let claude = construir_solicitud_rol(&cfg, "claude", RolAgente::Revision, "p").unwrap();
        assert!(claude.env.contains(&("CLAUDE_CONFIG_DIR".into(), "/tmp/cuenta-claude".into())));
        assert!(claude.escritura_rw.contains(&cfg.claude_config_dir));
        let cache = std::env::temp_dir();
        let agy = construir_solicitud_rol_con_cache(&cfg, "agy", RolAgente::Revision, "p", Some(cache.to_str().unwrap())).unwrap();
        assert!(agy.env.contains(&("HOME".into(), "/tmp/cuenta-agy".into())));
        assert!(agy.env.iter().any(|(key, value)| key == "HOME" && value == "/tmp/cuenta-agy"));
        assert!(!agy.env.iter().any(|(key, _)| key == "GEMINI_CLI_HOME" || key.starts_with("ANTIGRAVITY_")));
    }

    #[test]
    fn claude_predeterminado_no_fija_config_dir_y_cuenta_propia_si() {
        let mut cfg = cfg_prueba();
        cfg.claude_config_dir = cfg.home_dir.join(".claude");
        let env = entorno_claude(&cfg);
        assert!(!env.iter().any(|(k, _)| k == "CLAUDE_CONFIG_DIR"), "la cuenta predeterminada pierde su sesión del llavero si se fija");
        cfg.claude_config_dir = PathBuf::from("/tmp/cuenta-claude");
        assert!(entorno_claude(&cfg).contains(&("CLAUDE_CONFIG_DIR".to_string(), "/tmp/cuenta-claude".to_string())));
    }

    #[test]
    fn el_ejecutor_reutilizado_trabaja_en_el_repo_de_cada_manifiesto() {
        let cfg = cfg_prueba();
        let manifiesto: ManifiestoMision = serde_json::from_value(serde_json::json!({
            "schema":"orchestor.mission/v1",
            "project":{"id":"p","repo":"fase-propia","base_commit":"a".repeat(40),"test_command":"true"},
            "objective":"o", "supervisor":"codex", "auditor":"claude",
            "assignments":[{"id":"a","agent":"codex","write_scope":["src/a.rs"]}],
            "authorized_files":["src/a.rs"],
            "budget":{"max_provider_invocations":3,"max_repairs":0,"timeout_per_invocation_ms":1000}
        })).unwrap();
        assert_eq!(config_para_manifiesto(&cfg, &manifiesto).worktree, PathBuf::from("fase-propia"));
    }

    #[test]
    fn claude_respeta_ajuste_y_variable_del_llavero() {
        let mut cfg = cfg_prueba();
        assert!(!construir_solicitud_claude_con_cache(&cfg, "p", Some(std::env::temp_dir().to_str().unwrap())).unwrap().permitir_llavero_agy);
        cfg.permitir_llavero_claude = true;
        assert!(construir_solicitud_claude_con_cache(&cfg, "p", Some(std::env::temp_dir().to_str().unwrap())).unwrap().permitir_llavero_agy);
        let mut env = HashMap::from([("HOME".into(), "/tmp".into()), ("ORCHESTOR_AGY_KEYCHAIN_CLI".into(), "1".into())]);
        assert!(ConfigAgentes::desde_env(&env, PathBuf::from("/tmp")).unwrap().permitir_llavero_agy);
        env.insert("CASTOR_CLAUDE_KEYCHAIN".into(), "1".into());
        assert!(ConfigAgentes::desde_env(&env, PathBuf::from("/tmp")).unwrap().permitir_llavero_claude);
    }
    use crate::isolation::{CanalSalida, SalidaAislada};
    use uuid::Uuid;

    fn cfg_prueba() -> ConfigAgentes {
        let base = std::env::temp_dir().join(format!("fiber-rs-ag-{}", Uuid::new_v4()));
        ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: base.join("home"),
            codex_home: base.join("codex-home"),
            claude_config_dir: base.join("claude-config"),
            agy_home: base.join("agy-home"),
            worktree: base.join("wt"),
            permitir_llavero_agy: false,
            permitir_llavero_claude: false,
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn claude_solo_puede_escribir_en_cache_darwin() {
        let cfg = cfg_prueba();
        let sol = match construir_solicitud_claude(&cfg, "Objetivo") {
            Ok(sol) => sol,
            Err(error) => {
                assert!(error.starts_with("CLAUDE_CACHE_UNAVAILABLE:"));
                return;
            }
        };
        assert_eq!(sol.escritura_rw[0], std::fs::canonicalize(std::env::var_os("HOME").unwrap()).unwrap().join("Library/Caches"));
        assert!(sol.escritura_rw.contains(&cfg.claude_config_dir));
        assert!(!sol.escritura_rw.contains(&cfg.home_dir));
        assert!(!sol.escritura_rw.contains(&cfg.home_dir.join(".claude")));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn claude_y_agy_solicitan_directorio_usuario_darwin_pero_codex_no() {
        let cfg = cfg_prueba();
        let ruta = directorio_usuario_darwin_rw().unwrap();
        assert!(construir_solicitud_claude(&cfg, "Objetivo").unwrap().escritura_rw.contains(&ruta));
        assert!(construir_solicitud_agy(&cfg, "Objetivo").unwrap().escritura_rw.contains(&ruta));
        assert!(!construir_solicitud_codex(&cfg, "Objetivo").unwrap().escritura_rw.contains(&ruta));
    }

    #[test]
    fn construye_invocacion_codex_con_codex_home_y_auth_json_rw() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_codex(&cfg, "Objetivo").unwrap();
        assert_eq!(sol.modo, if cfg!(target_os = "macos") { ModoAislamiento::NativoDelAgente } else { ModoAislamiento::ContenedorEstricto });
        assert_eq!(sol.args[4], "workspace-write");
        assert!(sol.escritura_rw.contains(&cfg.codex_home));
        assert!(sol.escritura_rw.contains(&cfg.codex_home.join("auth.json")));
        assert!(sol.escritura_rw.contains(&cfg.worktree));
        assert!(sol.env.iter().any(|(k, _)| k == "CODEX_HOME"));
        assert!(sol.env.iter().any(|(k, _)| k == "HOME"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn codex_solicita_rutas_autorizadas_sin_cache_darwin() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_codex(&cfg, "Objetivo").unwrap();
        assert_eq!(sol.escritura_rw, vec![cfg.worktree, cfg.codex_home.clone(), cfg.codex_home.join("auth.json")]);
        assert!(!sol.escritura_rw.contains(&cfg.home_dir));
    }

    #[test]
    fn construye_invocacion_agy_con_token_restringido() {
        let cfg = cfg_prueba();
        let sol = match construir_solicitud_agy(&cfg, "Objetivo") {
            Ok(sol) => sol,
            Err(error) => {
                assert!(error.starts_with("AGY_CACHE_UNAVAILABLE:"));
                return;
            }
        };
        assert_eq!(sol.modo, ModoAislamiento::TokenRestringidoAgy);
        assert!(sol.args.contains(&"--mode".to_string()));
        assert!(sol.args.contains(&"accept-edits".to_string()));
    }

    #[test]
    fn agy_incluye_permisos_seguros_en_settings_json() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_agy_con_cache(&cfg, "Objetivo", None).unwrap();
        let indice = sol.args.iter().position(|arg| arg == "--settings").unwrap();
        let settings: serde_json::Value = serde_json::from_str(&sol.args[indice + 1]).unwrap();
        let permitidos = settings["permissions"]["allow"].as_array().unwrap();
        for comando in ["ls", "pwd", "cat", "head", "tail", "grep", "git status", "git diff", "git log", "sleep"] {
            assert!(permitidos.contains(&serde_json::Value::String(format!("command({comando})"))));
        }
        assert!(!permitidos.contains(&serde_json::Value::String("command(find)".to_string())));
        assert!(!sol.args.iter().any(|arg| arg == "--dangerously-skip-permissions"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn agy_escribe_solo_en_worktree_gemini_cache_y_directorio_usuario_darwin() {
        let cfg = cfg_prueba();
        let cache = match cache_darwin_rw("AGY") {
            Ok(cache) => cache,
            Err(error) => {
                assert!(construir_solicitud_agy(&cfg, "Objetivo").unwrap_err().starts_with("AGY_CACHE_UNAVAILABLE:"));
                assert!(error.starts_with("AGY_CACHE_UNAVAILABLE:"));
                return;
            }
        };
        let sol = construir_solicitud_agy(&cfg, "Objetivo").unwrap();
        assert_eq!(sol.escritura_rw, vec![cfg.worktree, cfg.agy_home.join(".gemini"), cache[0].clone(), directorio_usuario_darwin_rw().unwrap(), std::env::temp_dir()]);
        assert!(!sol.escritura_rw.contains(&cfg.home_dir));
        assert!(!sol.escritura_rw.contains(&cfg.home_dir.join(".ssh")));
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "ejecuta agy real con el sandbox Seatbelt de la solicitud de producción"]
    fn diagnostico_agy_real_en_sandbox() {
        let mut cfg = ConfigAgentes::desde_env(&std::env::vars().collect(), std::env::current_dir().unwrap()).unwrap();
        cfg.permitir_llavero_agy = std::env::var("ORCHESTOR_AGY_KEYCHAIN_CLI").as_deref() == Ok("1");
        let mut sol = construir_solicitud_agy(&cfg, "Responde únicamente: sandbox-ok").unwrap();
        sol.timeout_ms = Some(120_000);
        let salida = crate::isolation::macos::AislamientoMacOs.ejecutar(&sol).unwrap_or_else(|e| panic!("falló aislamiento agy: {e}"));
        eprintln!("exit_code={}\nstderr={}\nstdout={}", salida.exit_code, salida.stderr, salida.stdout);
        assert_eq!(salida.exit_code, 0);
        assert!(!salida.stdout.trim().is_empty());
    }

    #[test]
    fn ejecuta_flujo_completo_con_agentes_falsos_y_propaga_fallos() {
        use crate::mission::{AsignacionMision, PresupuestoManifiesto, ProyectoManifiesto};

        struct AislamientoOrquestado {
            veredicto: String,
        }
        impl Aislamiento for AislamientoOrquestado {
            fn nombre(&self) -> &'static str {
                "falso-orquestado"
            }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if sol.programa == "/bin/sh" {
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(),
                        stderr: String::new(),
                    });
                }
                let prompt = sol.args.last().cloned().unwrap_or_default();
                let respuesta_auditor = if self.veredicto.starts_with('{') {
                    self.veredicto.clone()
                } else {
                    format!(r#"{{"verdict":"{}","findings":[]}}"#, self.veredicto)
                };
                if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: r#"{"result":"{\"instrucciones_por_agente\":{}}"}"#.into(),
                        stderr: String::new(),
                    });
                }
                if sol.programa == "fake-claude" {
                    if prompt.contains("Responde SOLO JSON") {
                        return Ok(SalidaAislada {
                            exit_code: 0,
                            stdout: json!({"result": respuesta_auditor}).to_string(),
                            stderr: String::new(),
                        });
                    }
                    std::fs::create_dir_all(sol.cwd.join("src")).unwrap();
                    std::fs::write(sol.cwd.join("src/a.js"), "cambio claude").unwrap();
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: r#"{"changed_files":["src/a.js"]}"#.into(),
                        stderr: String::new(),
                    });
                }
                if sol.programa == "fake-codex" {
                    std::fs::create_dir_all(sol.cwd.join("src")).unwrap();
                    std::fs::write(sol.cwd.join("src/b.js"), "cambio codex").unwrap();
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: r#"{"changed_files":["src/b.js"]}"#.into(),
                        stderr: String::new(),
                    });
                }
                if sol.programa == "fake-agy" {
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: json!({"result": respuesta_auditor}).to_string(),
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
                Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: json!({"result": respuesta_auditor}).to_string(),
                    stderr: String::new(),
                })
            }

            fn ejecutar_cancelable(&self, sol: &SolicitudAislada, _cancelado: &AtomicBool) -> Result<SalidaAislada, String> {
                self.ejecutar(sol)
            }

            fn ejecutar_cancelable_con_lineas(&self, sol: &SolicitudAislada, _cancelado: &AtomicBool, al_linea: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
                let salida = self.ejecutar(sol)?;
                for linea in salida.stdout.lines() { al_linea(CanalSalida::Stdout, linea); }
                Ok(salida)
            }
        }

        let cfg_real = cfg_prueba();
        let sha_repo = crate::safe_git::inicializar_repo_desechable(&cfg_real.worktree).unwrap();
        let manifiesto = ManifiestoMision { turno: Default::default(),
            schema: "orchestor.e2e-manifest/v1".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: Some("claude".into()),
            auditor: Some("antigravity".into()),
            supervisor_config: None,
            auditor_config: None,
            name: Some("Test".into()),
            project: ProyectoManifiesto {
                id: "proj-1".into(),
                repo: cfg_real.worktree.to_string_lossy().to_string(),
                base_commit: sha_repo,
                test_command: Some("fake-test".into()),
            },
            objective: "Objetivo prueba".into(),
            assignments: vec![
                AsignacionMision {
                    id: "c1".into(),
                    agent: "claude".into(),
                    write_scope: vec!["src/a.js".into()],
                    config: None,
                },
                AsignacionMision {
                    id: "a1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/b.js".into()],
                    config: None,
                },
            ],
            authorized_files: vec!["src/a.js".into(), "src/b.js".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 10,
                max_repairs: Some(2),
                timeout_per_invocation_ms: Some(60_000),
            }),
        };

        let ejecutor_pass = EjecutorAgentes::nuevo(
            cfg_real.clone(),
            manifiesto.clone(),
            vec!["fake-test".into()],
            false,
            Arc::new(AislamientoOrquestado { veredicto: "PASS".into() }),
        );
        let ev = ejecutor_pass
            .ejecutar("run-1", "proj-1", "Objetivo prueba", &Arc::new(AtomicBool::new(false)))
            .unwrap();
        assert_eq!(ev.status, "VERIFIED");
        assert_eq!(ev.audit_verdict.as_deref(), Some("PASS"));
        assert_eq!(ev.changed_files, vec!["src/a.js", "src/b.js"]);
        assert_eq!(ev.receipts.len(), 4);

        let ejecutor_block = EjecutorAgentes::nuevo(
            cfg_real.clone(),
            manifiesto.clone(),
            vec!["fake-test".into()],
            false,
            Arc::new(AislamientoOrquestado { veredicto: "BLOCK".into() }),
        );
        let ev_b = ejecutor_block
            .ejecutar("run-2", "proj-1", "Objetivo prueba", &Arc::new(AtomicBool::new(false)))
            .unwrap();
        assert_eq!(ev_b.status, "BLOCKED");
        assert_ne!(ev_b.status, "VERIFIED");
        let cfg_hallazgos = cfg_prueba();
        let sha_hallazgos = crate::safe_git::inicializar_repo_desechable(&cfg_hallazgos.worktree).unwrap();
        let mut manifiesto_hallazgos = manifiesto.clone();
        manifiesto_hallazgos.project.repo = cfg_hallazgos.worktree.to_string_lossy().into();
        manifiesto_hallazgos.project.base_commit = sha_hallazgos;
        manifiesto_hallazgos.budget.as_mut().unwrap().max_repairs = Some(0);
        let secreto = "sk-secreto-prueba-123";
        let respuesta = json!({"verdict":"REPAIR","findings":[{
            "severity":"HIGH", "file":format!("src/a.js/{secreto}"),
            "message":format!("Falta validar; Bearer abc.def.ghi; api_key=oculto; {secreto}")
        }]}).to_string();
        let ejecutor_hallazgos = EjecutorAgentes::nuevo(
            cfg_hallazgos.clone(), manifiesto_hallazgos, vec!["fake-test".into()], false,
            Arc::new(AislamientoOrquestado { veredicto: respuesta }),
        );
        let ev_h = ejecutor_hallazgos.ejecutar("run-3", "proj-1", "Objetivo prueba", &Arc::new(AtomicBool::new(false))).unwrap();
        assert_eq!(ev_h.reason.as_deref(), Some("MAX_REPAIRS_EXCEEDED"));
        assert_eq!(ev_h.extra["audit_raw_verdict"], "REPAIR");
        assert_eq!(ev_h.extra["audit_findings"][0]["severity"], "high");
        assert!(ev_h.error.as_deref().unwrap().contains("Falta validar"));
        assert!(ev_h.error.as_deref().unwrap().contains("[high] src/a.js"));
        let serializado = serde_json::to_string(&ev_h).unwrap();
        assert!(!serializado.contains(secreto));
        assert!(!serializado.contains("abc.def.ghi"));
        assert!(!serializado.contains("oculto"));
        let _ = std::fs::remove_dir_all(&cfg_hallazgos.worktree);
        let _ = std::fs::remove_dir_all(&cfg_real.worktree);
    }
}
