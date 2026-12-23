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
use crate::registro_agentes::{self, AgenteCli};

pub(crate) const CLAUDE_OAUTH: &str = "CLAUDE_CODE_OAUTH_TOKEN";
pub mod agy;
#[cfg(unix)]
pub(crate) mod claude_oauth;
#[cfg(unix)]
pub use claude_oauth::guardar as guardar_token_claude;

/// Token propio de una cuenta de Claude, para entregarlo solo al proceso del CLI.
/// El CLI no lo busca en la carpeta de la cuenta: sin esta variable la da por cerrada.
pub fn entorno_token_claude(dir: &std::path::Path) -> Option<(&'static str, String)> {
    #[cfg(target_os = "macos")]
    return claude_oauth::leer(dir).map(|token| (CLAUDE_OAUTH, token));
    #[cfg(not(target_os = "macos"))]
    { let _ = dir; None }
}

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
        if let Some(data) = agy::directorio_datos(env) {
            let cuentas = crate::cuentas_agente::AlmacenCuentas::nuevo(std::path::Path::new(data), &home_dir);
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
        let agy_bin = agy::binario(env, &home_dir).unwrap_or_else(|| "agy (no encontrado)".into());
        let permitir_llavero_agy = agy::permiso_llavero(env, &agy_bin).activo;

        Ok(Self {
            claude_bin: bin("ORCHESTOR_CLAUDE_BIN", "claude"),
            codex_bin: bin("ORCHESTOR_CODEX_BIN", "codex"),
            agy_bin,
            home_dir,
            codex_home,
            claude_config_dir,
            agy_home,
            worktree,
            permitir_llavero_agy,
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
/// En macOS la sesión y su directorio se declaran explícitamente.
fn entorno_claude(cfg: &ConfigAgentes) -> Vec<(String, String)> {
    let mut env = vec![("HOME".to_string(), cfg.home_dir.to_string_lossy().to_string())];
    if cfg!(target_os = "macos") || cfg.claude_config_dir != cfg.home_dir.join(".claude") {
        env.push(("CLAUDE_CONFIG_DIR".to_string(), cfg.claude_config_dir.to_string_lossy().to_string()));
    }
    #[cfg(target_os = "macos")]
    if let Some(token) = (!crate::api_cli::usa_llave("claude")).then(|| claude_oauth::leer(&cfg.claude_config_dir)).flatten() {
        env.push((CLAUDE_OAUTH.into(), token));
    }
    env
}

pub(crate) const CLAUDE_TMPDIR: &str = "CLAUDE_CODE_TMPDIR";

pub fn construir_solicitud_claude(cfg: &ConfigAgentes, prompt: &str) -> Result<SolicitudAislada, String> {
    construir_solicitud_claude_con_cache(cfg, prompt, None)
}

fn construir_solicitud_claude_con_cache(cfg: &ConfigAgentes, prompt: &str, cache: Option<&str>) -> Result<SolicitudAislada, String> {
    let mut escritura_rw = match cache {
        Some(ruta) => cache_darwin_rw_en(ruta, "CLAUDE")?,
        None => cache_darwin_rw("CLAUDE")?,
    };
    escritura_rw.push(cfg.claude_config_dir.clone());
    let env = entorno_claude(cfg);
    #[cfg(target_os = "macos")]
    let env = {
        let tmp = directorio_usuario_darwin_rw()?;
        let mut env = env;
        env.push((CLAUDE_TMPDIR.into(), tmp.to_string_lossy().into_owned()));
        escritura_rw.push(tmp);
        env
    };
    Ok(SolicitudAislada {
        limpiar_descendientes: false,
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
        denegadas: vec![], permitir_llavero_agy: false,
        env,
        timeout_ms: None, silence_timeout_ms: None,
    })
}

/// Construye la solicitud aislada para Codex (AppContainer en Windows / sandbox nativo en macOS).
/// Incluye `HOME`, `CODEX_HOME` y permisos de escritura en `codex_home` y `codex_home/auth.json`
/// (necesario en Windows porque la DACL de `auth.json` no hereda).
/// En macOS el aislamiento Seatbelt del motor ya confina a Codex (lectura por lista positiva y escritura solo
/// en worktree y `CODEX_HOME`); un sandbox propio de Codex encima fallaría con `Operation not permitted`
/// (macOS no permite anidar sandboxes). En otros sistemas Codex mantiene el suyo.
pub(crate) fn sandbox_propio_codex() -> &'static str {
    if cfg!(target_os = "macos") { "danger-full-access" } else { "workspace-write" }
}

/// Tope de tokens que Codex entrega al modelo por cada salida de herramienta.
pub(crate) const LIMITE_TOKENS_SALIDA_CODEX: usize = 2000;

pub fn construir_solicitud_codex(cfg: &ConfigAgentes, prompt: &str) -> Result<SolicitudAislada, String> {
    let auth_json = cfg.codex_home.join("auth.json");
    let escritura_rw = vec![cfg.worktree.clone(), cfg.codex_home.clone(), auth_json];
    Ok(SolicitudAislada {
        limpiar_descendientes: false,
        programa: cfg.codex_bin.clone(),
        args: vec![
            "exec".into(),
            "--json".into(),
            "--ignore-user-config".into(),
            // Sin esto Codex ofrece las skills globales del equipo aunque el proyecto no las marque.
            "-c".into(),
            "skills.include_instructions=false".into(),
            "-c".into(),
            format!("tool_output_token_limit={LIMITE_TOKENS_SALIDA_CODEX}"),
            "--sandbox".into(),
            sandbox_propio_codex().into(),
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
            ("AI_AGENT".into(), "1".into()),
        ],
        timeout_ms: None, silence_timeout_ms: None,
    })
}

/// Construye la solicitud aislada para Antigravity (`agy`).
/// En Windows usa token restringido (`ModoAislamiento::TokenRestringidoAgy`) para conservar
/// acceso al Administrador de credenciales; en macOS usa `sandbox-exec` y el llavero sigue siendo opt-in.
pub fn construir_solicitud_agy(cfg: &ConfigAgentes, prompt: &str) -> Result<SolicitudAislada, String> {
    construir_solicitud_agy_con_cache(cfg, prompt, None)
}

/// Variables para que cargo funcione dentro de la caja: crates y toolchain del HOME real, sin leer
/// la configuración global de git (cargo la consulta al listar paquetes con build.rs y la caja la niega).
pub(crate) fn entorno_cargo_aislado(home_real: &std::path::Path) -> Vec<(String, String)> {
    vec![
        ("CARGO_HOME".into(), home_real.join(".cargo").to_string_lossy().into_owned()),
        ("RUSTUP_HOME".into(), home_real.join(".rustup").to_string_lossy().into_owned()),
        ("XDG_CONFIG_HOME".into(), std::env::temp_dir().join("quimera-git-vacio").to_string_lossy().into_owned()),
        ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
    ]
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
        // Sin esto el implementador no puede probar su trabajo y en modo sin ventana se rinde.
        "command(bun test)", "command(bun run build)",
        // Las fases de Rust se verifican con cargo; sin esto el implementador trabaja a ciegas.
        "command(cargo test)", "command(cargo check)", "command(cargo build)",
    ];
    let configuracion_permisos = serde_json::json!({"permissions": {"allow": AGY_COMANDOS_SEGUROS}});
    Ok(SolicitudAislada {
        limpiar_descendientes: false,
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
        lectura_rx: {
            let mut lectura = vec![cfg.worktree.clone(), cfg.agy_home.join(".gemini")];
            // Cargo y rustup viven en el HOME real aunque Antigravity use el HOME de su cuenta (solo lectura).
            lectura.extend([".cargo/bin", ".cargo/registry", ".cargo/git", ".rustup"].map(|p| cfg.home_dir.join(p)));
            lectura
        },
        escritura_rw,
        permitir_red: true,
        modo: ModoAislamiento::TokenRestringidoAgy,
        denegadas: vec![], permitir_llavero_agy: cfg.permitir_llavero_agy,
        env: {
            let mut env = vec![("HOME".into(), cfg.agy_home.to_string_lossy().to_string())];
            env.extend(entorno_cargo_aislado(&cfg.home_dir));
            env
        },
        timeout_ms: None, silence_timeout_ms: None,
    })
}

/// Tipo de rol: revisión (supervisor o auditor, solo lectura) o implementación (escribe su alcance).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RolAgente {
    Revision,
    Implementacion,
}

fn construir_solicitud_gemini(cfg: &ConfigAgentes, prompt: &str, rol: RolAgente) -> Result<SolicitudAislada, String> {
    let programa = registro_agentes::binario(cfg, "gemini").ok_or("AGENT_NOT_INSTALLED: falta Gemini CLI")?;
    let escribe = rol == RolAgente::Implementacion;
    // Seatbelt es el único sandbox en macOS. Gemini usa un perfil efímero con una llave de Google.
    Ok(SolicitudAislada {
        limpiar_descendientes: false,
        programa: programa.to_string_lossy().into_owned(),
        args: vec!["--skip-trust".into(), "--approval-mode".into(), if escribe { "auto_edit" } else { "plan" }.into(),
            "--output-format".into(), "json".into(), "-p".into(), prompt.into()],
        cwd: cfg.worktree.clone(), lectura_rx: vec![cfg.worktree.clone()],
        escritura_rw: escribe.then(|| cfg.worktree.clone()).into_iter().collect(),
        denegadas: vec![cfg.worktree.join(".gemini")], permitir_red: true,
        modo: ModoAislamiento::ContenedorEstricto, permitir_llavero_agy: false,
        env: vec![("HOME".into(), cfg.home_dir.to_string_lossy().into_owned())],
        timeout_ms: None, silence_timeout_ms: None,
    })
}

pub fn aplicar_modelo(sol: &mut SolicitudAislada, agente: &str, cfg: &ConfigModelo) {
    let flags: Vec<String> = match agente {
        "gemini" | "deepseek" | "openrouter" => cfg.modelo.iter().flat_map(|m| ["--model".into(), m.clone()]).collect(),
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
    registro_agentes::agente(agente).ok_or_else(|| format!("AGENT_UNSUPPORTED: {agente}"))?
        .solicitud(cfg, rol, prompt, None)
}

pub(crate) fn construir_solicitud_rol_con_cache(
    cfg: &ConfigAgentes, agente: &str, rol: RolAgente, prompt: &str, cache: Option<&str>,
) -> Result<SolicitudAislada, String> {
    let mut sol = match agente {
        "claude" => construir_solicitud_claude_con_cache(cfg, prompt, cache)?,
        "codex" => construir_solicitud_codex(cfg, prompt)?,
        "antigravity" | "agy" => construir_solicitud_agy_con_cache(cfg, prompt, cache)?,
        agente if crate::revision_api::admite(agente) && rol == RolAgente::Revision => {
            crate::revision_api::solicitud(agente, &cfg.worktree, prompt)
        }
        "gemini" => construir_solicitud_gemini(cfg, prompt, rol)?,
        "personalizado" => crate::agente_personalizado::solicitud(&cfg.worktree, rol, prompt)? ,
        otro => {
            return Err(format!(
                "AGENT_UNSUPPORTED: el agente '{otro}' no está soportado; usa claude, codex o antigravity"
            ))
        }
    };
    if agente == "claude" {
        sol.args.insert(0, "--no-session-persistence".into());
    }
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
            let i = sol.args.iter().position(|a| a == sandbox_propio_codex()).ok_or("CODEX_ARGS_INVALID")?;
            // En macOS la revisión es de solo lectura porque el motor quita la escritura del worktree.
            if !cfg!(target_os = "macos") { sol.args[i] = "read-only".into(); }
            sol.escritura_rw.retain(|r| r != &cfg.worktree);
            sol.denegadas.extend(["sessions", "archived_sessions", "history.jsonl"].map(|p| cfg.codex_home.join(p)));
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
        if crate::revision_api::admite(agente) {
            if !crate::revision_api::disponible(agente) { return Err(format!("Activa la API key de {agente} en Ajustes.")); }
            continue;
        }
        let bin = registro_agentes::binario(cfg, agente)
            .ok_or_else(|| format!("AGENT_NOT_INSTALLED: {agente} no está instalado o habilitado"))?;
        if !bin.is_file() {
            let bin = bin.display();
            return Err(format!(
                "AGENT_NOT_INSTALLED: el agente '{agente}' no está instalado (no se encontró {bin}); instálalo o elige otro agente para ese rol"
            ));
        }
    }
    Ok(())
}

const MAX_VIVOS_EN_MEMORIA: usize = 32;

#[derive(Default)]
struct EstadoVivos {
    mapa: HashMap<String, VivoCorrida>,
    orden: std::collections::VecDeque<String>,
}

impl EstadoVivos {
    fn insertar(&mut self, run_id: String, vivo: VivoCorrida) {
        if self.mapa.insert(run_id.clone(), vivo).is_none() {
            self.orden.push_back(run_id);
        }
        while self.mapa.len() > MAX_VIVOS_EN_MEMORIA {
            let Some(viejo) = self.orden.pop_front() else { break };
            self.mapa.remove(&viejo);
        }
    }
}

pub struct EjecutorAgentes {
    pub config: ConfigAgentes,
    pub manifiesto: ManifiestoMision,
    pub comando_pruebas: Vec<String>,
    resolver_pruebas: bool,
    pub exigir_canario: bool,
    pub aislamiento: Arc<dyn Aislamiento>,
    vivos: Arc<std::sync::Mutex<EstadoVivos>>,
    /// Carpeta de plantillas `.zip` (`ORCHESTOR_PLANTILLAS_DIR`) para misiones con `plantilla`.
    pub plantillas_dir: Option<PathBuf>,
    pub actividad_data_dir: Option<PathBuf>,
    preparador_dependencias: Option<crate::preparacion::PreparadorDependencias>,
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
            resolver_pruebas: false,
            exigir_canario,
            aislamiento,
            vivos: Default::default(),
            plantillas_dir: None,
            actividad_data_dir: None,
            preparador_dependencias: None,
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

    pub fn con_preparador_dependencias(mut self, preparador: crate::preparacion::PreparadorDependencias) -> Self {
        // Obsoleto: compatibilidad explícita con la instalación dentro de fases.
        if crate::dependencias_stack::instalacion_en_fase() { self.preparador_dependencias = Some(preparador); }
        self
    }
}

fn resolver_comando_pruebas_manifiesto(manifiesto: &ManifiestoMision) -> Result<Vec<String>, String> {
    let repo = std::path::Path::new(&manifiesto.project.repo);
    // Sin comando en el manifiesto se deduce del plan de fase o del repositorio; una web sin pruebas (o aún vacía) solo exige que exista una página.
    let pruebas = manifiesto.project.test_command.clone().filter(|c| !c.trim().is_empty())
        .or_else(|| crate::evidencia_fase::plan(manifiesto).and_then(|f| f.comando_pruebas).filter(|c| !c.trim().is_empty()))
        .or_else(|| crate::contexto_proyecto::comando_pruebas(repo))
        .or_else(|| crate::evidencia_fase::plan(manifiesto).is_some().then(String::new))
        .or_else(|| crate::objetivo_completar::comando_pagina_estatica(repo))
        .ok_or("No sé cómo probar este proyecto: indica un comando de pruebas en su contexto")?;
    // Solo la comprobación interna de HTML conserva su shell fijo; nunca texto del modelo.
    if pruebas.is_empty() {
        return Ok(vec![]);
    }
    match crate::trusted_runner::argv_pruebas(&pruebas) {
        Ok(argv) => {
            if matches!(argv.iter().map(String::as_str).collect::<Vec<_>>().as_slice(), ["npm", "test"] | ["npm", "run", "test"]) {
                if repo.join("package.json").is_file() {
                    crate::trusted_runner::resolver_npm_test(repo)
                } else {
                    Ok(argv)
                }
            } else if argv.first().map(String::as_str) == Some("node") {
                crate::trusted_runner::validar_comando_node_test(&pruebas)
            } else {
                Ok(argv)
            }
        }
        Err(error) => {
            let estatica = crate::objetivo_completar::comando_pagina_estatica(repo);
            if estatica.as_deref() != Some(pruebas.as_str()) { return Err(error); }
            if cfg!(windows) { Ok(vec!["cmd".into(), "/C".into(), pruebas]) }
            else { Ok(vec!["sh".into(), "-c".into(), pruebas]) }
        }
    }
}

/// Preflight y construcción compartidos por Tauri y el CLI.
pub fn ejecutor_desde_env(manifiesto: ManifiestoMision, env: &HashMap<String, String>) -> Result<Arc<dyn EjecutorMision>, String> {
    let repo = PathBuf::from(&manifiesto.project.repo);
    if head_sha(&repo)? != manifiesto.project.base_commit {
        return Err("El repositorio cambió desde el commit base del manifiesto".into());
    }
    construir_desde_env(manifiesto, env)
}

/// Comprueba una fase con trabajo guardado: correrá en una copia creada sobre su base, no sobre el HEAD.
pub fn prevalidar_fase_guardada(manifiesto: ManifiestoMision, env: &HashMap<String, String>) -> Result<(), String> {
    crate::fase_silencio::exigir_base_vigente(std::path::Path::new(&manifiesto.project.repo), &manifiesto.project.base_commit)?;
    construir_desde_env(manifiesto, env).map(|_| ())
}

fn construir_desde_env(manifiesto: ManifiestoMision, env: &HashMap<String, String>) -> Result<Arc<dyn EjecutorMision>, String> {
    let repo = PathBuf::from(&manifiesto.project.repo);
    let data = env.get("ORCHESTOR_DATA_DIR").filter(|d| !d.is_empty()).map(std::path::Path::new);
    if !manifiesto.turno.preparacion_automatica
        || crate::preparacion::estado(&repo, &manifiesto.project.base_commit, data).is_ok_and(|e| e.presente && e.aprobado)
    {
        crate::preparacion::plan_aprobado(&repo, &manifiesto.project.base_commit, data)?;
    }
    crate::mission::validar_roles(&manifiesto)?;
    let config = ConfigAgentes::desde_env(env, repo)?;
    verificar_agentes_instalados(&config, &manifiesto.agentes_usados())?;
    let plantillas = env.get("ORCHESTOR_PLANTILLAS_DIR").filter(|d| !d.is_empty()).map(PathBuf::from);
    let actividad = env.get("ORCHESTOR_DATA_DIR").filter(|d| !d.is_empty()).map(PathBuf::from);
    let mut ejecutor = EjecutorAgentes::nuevo(config, manifiesto, vec![], true, Arc::from(aislamiento_nativo()))
        .con_plantillas(plantillas)
        .con_directorio_actividad(actividad);
    ejecutor.resolver_pruebas = true;
    Ok(Arc::new(ejecutor))
}

pub(crate) fn proveedor_de_reauditoria(
    m: &ManifiestoMision, env: &HashMap<String, String>, cancelado: Arc<AtomicBool>,
) -> Result<ProveedorMisionReal, String> {
    let config = ConfigAgentes::desde_env(env, PathBuf::from(&m.project.repo))?;
    let auditor = m.agente_auditor();
    verificar_agentes_instalados(&config, &[auditor.into()])?;
    Ok(ProveedorMisionReal::nuevo(config, Arc::from(aislamiento_nativo()), vec![], false, cancelado)
        .con_contexto_auditoria(m.project.base_commit.clone(), m.authorized_files.clone())
        .con_objetivo_auditoria(&m.objective)
        .con_contexto_modulos(m.project.id.clone(), env.get("ORCHESTOR_DATA_DIR").map(PathBuf::from))
        .con_auditor(auditor)
        .con_timeout(m.budget.as_ref().and_then(|b| b.timeout_per_invocation_ms))
        .con_silencio(m.budget.as_ref().and_then(|b| b.silence_timeout_ms))
        .con_config_auditor(m.modelo_auditoria())
        .con_plan_fase(m))
}

/// El agente trabaja en el repo del manifiesto (en una fase concurrente, su worktree propio),
/// no en el que tenía el ejecutor al crearse.
fn config_para_manifiesto(base: &ConfigAgentes, manifiesto: &ManifiestoMision) -> ConfigAgentes {
    let mut config = base.clone();
    config.worktree = PathBuf::from(&manifiesto.project.repo);
    config
}

impl EjecutorMision for EjecutorAgentes {
    fn destrabador_disponible(&self) -> bool {
        self.resolver_pruebas && self.actividad_data_dir.is_some()
    }

    fn diagnosticar_bloqueo(&self, m: &ManifiestoMision, config: &crate::destrabador::Configuracion,
        entrada: &serde_json::Value, run: &str, cuentas: &[Option<String>; 3]) -> Result<crate::destrabador::Propuesta, String> {
        let data = self.actividad_data_dir.as_deref().ok_or("Falta el directorio de actividad")?;
        let mut env = crate::despacho_real::entorno_base(data, true);
        crate::despacho_real::aplicar_cuentas(&mut env, cuentas.each_ref().map(|c| c.as_deref()));
        diagnosticar_bloqueo(m, config, entrada, &env, data, run)
    }

    fn ejecutar_manifiesto_con_cuenta(&self, manifiesto: &ManifiestoMision, run_id: &str, cancelado: &Arc<AtomicBool>, cuentas: [Option<&str>; 3], data: &std::path::Path) -> Result<EvidenciaCorrida, String> {
        let mut config = config_para_manifiesto(&self.config, manifiesto);
        if let Some(id) = cuentas[0] {
            config.codex_home = crate::cuentas_agente::AlmacenCuentas::nuevo(data, &config.home_dir).ruta(id)?;
        }
        if let Some(id) = cuentas[1] { config.claude_config_dir = crate::cuentas_agente::AlmacenCuentas::para(data, &config.home_dir, crate::cuentas_agente::Proveedor::Claude).ruta(id)?; }
        if let Some(id) = cuentas[2] { config.agy_home = crate::cuentas_agente::AlmacenCuentas::para(data, &config.home_dir, crate::cuentas_agente::Proveedor::Agy).ruta(id)?; }
        let mut ejecutor = Self::nuevo(config, manifiesto.clone(), self.comando_pruebas.clone(), self.exigir_canario, self.aislamiento.clone())
            .con_plantillas(self.plantillas_dir.clone())
            .con_directorio_actividad(self.actividad_data_dir.clone());
        ejecutor.resolver_pruebas = self.resolver_pruebas
            || manifiesto.project.test_command.as_deref().is_some_and(|c| !c.trim().is_empty())
            || crate::evidencia_fase::plan(manifiesto).and_then(|f| f.comando_pruebas).is_some_and(|c| !c.trim().is_empty());
        ejecutor.vivos = self.vivos.clone();
        ejecutor.preparador_dependencias = self.preparador_dependencias.clone();
        ejecutor.ejecutar(run_id, &manifiesto.project.id, &manifiesto.objective, cancelado)
    }

    fn progreso(&self, run_id: &str) -> Option<serde_json::Value> {
        self.vivos.lock().ok()?.mapa.get(run_id).map(VivoCorrida::instantanea)
    }

    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
        cancelado: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        let _memoria = crate::cerebro::ambito(self.actividad_data_dir.as_deref());
        let mut manifiesto = self.manifiesto.clone();
        if !crate::dependencias_stack::instalacion_en_fase() {
            manifiesto.authorized_files.retain(|p| !crate::dependencias_stack::es_dependencia(p));
            for a in &mut manifiesto.assignments { a.write_scope.retain(|p| !crate::dependencias_stack::es_dependencia(p)); }
        }
        if !objetivo.trim().is_empty() {
            manifiesto.objective = objetivo.to_string();
        }
        crate::cerebro::cupos::comprobar_mision(&self.config, &manifiesto)?;
        // Los planes del commit se verifican una vez; el catálogo autorizado se resuelve tras implementar.
        let plan = if !crate::dependencias_stack::instalacion_en_fase() || self.preparador_dependencias.is_some() {
            None
        } else if manifiesto.turno.preparacion_automatica
            && !crate::preparacion::estado(&self.config.worktree, &manifiesto.project.base_commit, self.actividad_data_dir.as_deref())
                .is_ok_and(|e| e.presente && e.aprobado)
        {
            crate::preparacion::plan_automatico(&self.config.worktree, &manifiesto.project.base_commit)?
        } else {
            crate::preparacion::plan_aprobado(&self.config.worktree, &manifiesto.project.base_commit, self.actividad_data_dir.as_deref())?
        };
        // Solo se prepara un worktree creado por Quimera para la fase, nunca el repo del usuario.
        let es_fase = (plan.is_some() || self.preparador_dependencias.is_some())
            && crate::safe_git::git_seguro(&self.config.worktree, &["branch", "--show-current"])?
                == crate::fases_git::nombre_rama(run_id);
        if ((manifiesto.turno.preparacion_automatica && plan.is_some()) || self.preparador_dependencias.is_some()) && !es_fase {
            return Err("PREPARACION_AUTOMATICA: la instalación requiere un worktree de fase".into());
        }
        let vivo = VivoCorrida::nuevo();
        if let Ok(mut m) = self.vivos.lock() {
            m.insertar(run_id.to_string(), vivo.clone());
        }
        let proyecto_modulos = if project_id.trim().is_empty() {
            manifiesto.project.id.clone()
        } else {
            project_id.to_string()
        };
        let contexto_modulos = crate::contratos::motor::ContextoModulo {
            proyecto_id: (!proyecto_modulos.trim().is_empty()).then_some(proyecto_modulos.clone()),
            datos_dir: self.actividad_data_dir.clone(),
        };
        let comando_pruebas = if self.resolver_pruebas {
            resolver_comando_pruebas_manifiesto(&manifiesto)
        } else {
            Ok(self.comando_pruebas.clone())
        };
        let proveedor = ProveedorMisionReal::nuevo(
            self.config.clone(),
            self.aislamiento.clone(),
            vec![],
            self.exigir_canario,
            cancelado.clone(),
        )
        .con_comando_pruebas(comando_pruebas)
        .con_timeout(manifiesto.budget.as_ref().and_then(|b| b.timeout_per_invocation_ms))
        .con_silencio(manifiesto.budget.as_ref().and_then(|b| b.silence_timeout_ms))
        .con_vivo(vivo)
        .con_contexto_auditoria(
            manifiesto.project.base_commit.clone(),
            manifiesto.authorized_files.clone(),
        )
        .con_objetivo_auditoria(&manifiesto.objective)
        .con_tarea_modulos(crate::contratos::motor::tarea(&manifiesto, &self.config.worktree, run_id, vec![]))
        .con_contexto_modulos(proyecto_modulos, self.actividad_data_dir.clone())
        .con_auditor(manifiesto.agente_auditor())
        .con_turno(manifiesto.turno.clone())
        .con_config_auditor(manifiesto.modelo_auditoria())
        .con_plan_fase(&manifiesto);
        let mut proveedor = proveedor.con_preparacion(plan);
        proveedor.preparador_dependencias = self.preparador_dependencias.clone();
        let proveedor = match &self.actividad_data_dir {
            Some(data) => proveedor.con_registro_actividad(data.clone(), run_id.to_string()),
            None => proveedor,
        };
        let mision = || {
            proveedor.recoger_fase(&self.config.worktree, "antes")?;
            match (&manifiesto.plantilla, &self.plantillas_dir) {
            (Some(_), Some(dir)) => Ok(ejecutar_mision_plantilla(&manifiesto, &proveedor, dir)),
            (Some(_), None) => Err("Falta ORCHESTOR_PLANTILLAS_DIR para una misión con plantilla".to_string()),
            (None, _) => Ok(ejecutar_mision_s0(&manifiesto, &proveedor)),
            }
        };
        let huella = crate::huella_sistema::Sesion::iniciar();
        let resultado_mision = if es_fase {
            proveedor.envolver_preparacion(&self.config.worktree, true, mision)
        } else {
            mision().map(|r| (r, Default::default()))
        };
        let huella_sistema = huella.finalizar(self.actividad_data_dir.as_deref(), run_id);
        let (mut res, cierre) = match resultado_mision {
            Ok(r) => r,
            Err(e) => {
                let t = crate::contratos::motor::tarea(&manifiesto, &self.config.worktree, run_id, vec![]);
                let r = crate::contratos::ResultadoTarea { tarea_id: run_id.into(), paso: false,
                    resumen: e.clone(), hallazgos: vec![] };
                let h = crate::contratos::motor::con_contexto(Some(contexto_modulos), || {
                    crate::contratos::modulos().al_terminar(&t, &r)
                });
                return Err(match crate::contratos::exigir_bien(&h) { Ok(()) => e, Err(h) => format!("{e}; {h}") });
            }
        };
        if let Some(motivo) = cierre.arbol_alterado {
            res.status = "FAILED".into();
            res.reason = "LIMPIEZA_INTEGRIDAD".into();
            res.error = Some(motivo);
        }
        let tarea_modulos = crate::contratos::motor::tarea(&manifiesto, &self.config.worktree, run_id,
            crate::generados::modificados(&self.config.worktree, &manifiesto.authorized_files)?);
        crate::contratos::motor::con_contexto(Some(contexto_modulos), || {
            crate::contratos::motor::terminar(&tarea_modulos, &mut res);
        });
        let audit_verdict = res.audit_verdict.map(|v| format!("{v:?}").to_ascii_uppercase());
        let dictamen = proveedor.ultimo_dictamen().unwrap_or_else(|| json!({
            "audit_findings": [], "audit_raw_verdict": null, "audit_response_excerpt": "",
        }));
        let (mut file_diffs, diff_error) = match crate::evidence::diff_fase(&self.config.worktree, &manifiesto.project.base_commit) {
            Ok(diffs) => (diffs, None),
            Err(error) => {
                let aviso = crate::secretos::redactar(&error);
                eprintln!("No se pudo adjuntar el diff de la misión: {aviso}");
                (Vec::new(), Some(aviso))
            }
        };

        let mut evidencia_fase = proveedor.evidencia_fase.lock().map_err(|e| e.to_string())?;
        if proveedor.plan_fase.as_ref().is_some_and(|f| f.ruta_captura.is_some() || !f.endpoints.is_empty())
            && evidencia_fase["despues"].is_null() {
            evidencia_fase["despues"] = json!({"aviso":"La fase terminó sin un candidato para la verificación. Revisa el diagnóstico y vuelve a ejecutar la fase."});
        }
        let arranque_fase = proveedor.arranque_fase.lock().map_err(|e| e.to_string())?;
        let comparacion_fase = proveedor.comparacion_fase.lock().map_err(|e| e.to_string())?;
        let auditor_mismo_proveedor = manifiesto.auditor_mismo_proveedor();
        let mut alcance_efectivo = manifiesto.authorized_files.clone();
        alcance_efectivo.extend(proveedor.archivos_instalados());
        for ruta in &res.pruebas_autorizadas {
            if !alcance_efectivo.contains(ruta) {
                alcance_efectivo.push(ruta.clone());
            }
        }
        file_diffs.retain(|d| !crate::generados::omitible(&self.config.worktree, &d.path, &alcance_efectivo));
        let avisos_alcance: Vec<String> = res
            .pruebas_autorizadas
            .iter()
            .map(|r| crate::alcance_pruebas::mensaje_autorizacion(r))
            .collect();
        Ok(EvidenciaCorrida {
            file_diffs,
            before_capture_id: evidencia_fase["antes"]["captura"].as_str().map(str::to_owned),
            after_capture_id: evidencia_fase["despues"]["captura"].as_str().map(str::to_owned),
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
                "plan_fase": proveedor.plan_fase,
                "evidencia_fase": *evidencia_fase,
                "arranque_fase": *arranque_fase,
                "comparacion_fase": *comparacion_fase,
                "isolation": self.aislamiento.nombre(),
                "huella_sistema": huella_sistema,
                "cycles": res.cycles,
                "audit_scope": manifiesto.plantilla.is_none().then_some(&alcance_efectivo),
                "archivos_instalacion": proveedor.archivos_instalados(),
                "alcance_pruebas_ampliado": res.pruebas_autorizadas,
                "avisos_alcance": avisos_alcance,
                "audit_session_isolated": auditor_mismo_proveedor,
                "audit_snapshot": proveedor.snapshot.lock().map_err(|e| e.to_string())?.clone(),
                "audit_completed_lots": proveedor.lotes_verificados.load(std::sync::atomic::Ordering::Relaxed),
                "audit_read_attempted": proveedor.lectura_intentada.load(std::sync::atomic::Ordering::Relaxed),
                "audit_reviewed_files": proveedor.archivos_revisados.lock().map_err(|e| e.to_string())?.clone(),
                "test_output": res.test_output,
                "failed_test_output": res.failed_test_output,
                "limpieza_error": cierre.error_limpieza,
                "diff_error": diff_error,
                "audit_findings": dictamen["audit_findings"],
                "audit_raw_verdict": dictamen["audit_raw_verdict"],
                "audit_response_excerpt": dictamen["audit_response_excerpt"],
            }),
        })
    }
}

#[cfg(test)]
mod tests;


/// Rol de diagnóstico invocado exclusivamente por el despacho de objetivos.
pub fn diagnosticar_bloqueo(m: &ManifiestoMision, opciones: &crate::destrabador::Configuracion,
    entrada: &serde_json::Value, env: &HashMap<String, String>, data: &std::path::Path, run: &str) -> Result<crate::destrabador::Propuesta, String> {
    let agente = opciones.agente.as_deref().unwrap_or_else(|| m.agente_supervisor());
    let cfg = ConfigAgentes::desde_env(env, PathBuf::from(&m.project.repo))?;
    verificar_agentes_instalados(&cfg, &[agente.into()])?;
    let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::from(aislamiento_nativo()), vec![], false, Arc::new(AtomicBool::new(false)))
        .con_registro_actividad(data.to_owned(), run.into())
        .con_contexto_modulos(m.project.id.clone(), Some(data.to_owned()))
        .con_timeout(m.budget.as_ref().and_then(|b| b.timeout_per_invocation_ms))
        .con_silencio(m.budget.as_ref().and_then(|b| b.silence_timeout_ms));
    proveedor.diagnosticar_bloqueo(agente, opciones.modelo.as_ref().or_else(|| if opciones.agente.is_none() { m.supervisor_config.as_ref() } else { None }), entrada)
}
