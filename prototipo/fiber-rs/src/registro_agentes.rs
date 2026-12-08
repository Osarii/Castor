//! Inventario común de CLI. Los adaptadores pendientes solo comprueban su instalación.
use crate::{agents::{ConfigAgentes, RolAgente}, isolation::SolicitudAislada, objetivo_proveedores as proveedores};
use serde::Serialize;
use std::{collections::HashMap, path::PathBuf};

#[derive(Clone, Copy)]
pub struct Agente {
    pub id: &'static str,
    pub nombre: &'static str,
    pub binario: &'static str,
    pub env_binario: &'static str,
    pub integrado: bool,
}

pub trait AgenteCli {
    fn detectar(&self, env: Option<&HashMap<String, String>>) -> EstadoAgente;
    fn solicitud(&self, cfg: &ConfigAgentes, rol: RolAgente, prompt: &str, cache: Option<&str>)
        -> Result<SolicitudAislada, String>;
    fn resultado(&self, stdout: &str) -> String;
    fn uso(&self, stdout: &str) -> Option<crate::provider_usage::UsoProveedor>;
}

pub const REGISTRO: &[Agente] = &[
    Agente { id: "codex", nombre: "Codex", binario: "codex", env_binario: proveedores::ENV_CODEX_BIN, integrado: true },
    Agente { id: "claude", nombre: "Claude Code", binario: "claude", env_binario: proveedores::ENV_CLAUDE_BIN, integrado: true },
    Agente { id: "antigravity", nombre: "Antigravity", binario: "agy", env_binario: proveedores::ENV_AGY_BIN, integrado: true },
    Agente { id: "gemini", nombre: "Gemini CLI", binario: "gemini", env_binario: "ORCHESTOR_GEMINI_BIN", integrado: true },
    Agente { id: "opencode", nombre: "OpenCode", binario: "opencode", env_binario: "ORCHESTOR_OPENCODE_BIN", integrado: false },
    Agente { id: "cursor", nombre: "Cursor Agent", binario: "cursor-agent", env_binario: "ORCHESTOR_CURSOR_BIN", integrado: false },
    Agente { id: "grok", nombre: "Grok", binario: "grok", env_binario: "ORCHESTOR_GROK_BIN", integrado: false },
    Agente { id: "copilot", nombre: "GitHub Copilot CLI", binario: "copilot", env_binario: "ORCHESTOR_COPILOT_BIN", integrado: false },
    Agente { id: "personalizado", nombre: "Agente personalizado", binario: "", env_binario: "", integrado: true },
    Agente { id: "deepseek", nombre: "DeepSeek API", binario: "", env_binario: "", integrado: true },
    Agente { id: "openrouter", nombre: "OpenRouter API", binario: "", env_binario: "", integrado: true },
    Agente { id: "ollama", nombre: "Ollama", binario: "ollama", env_binario: "ORCHESTOR_OLLAMA_BIN", integrado: false },
];

pub fn agente(id: &str) -> Option<&'static Agente> {
    let id = if id == "agy" { "antigravity" } else { id };
    REGISTRO.iter().find(|a| a.id == id)
}

#[derive(Serialize)]
pub struct EstadoAgente {
    pub id: &'static str,
    pub nombre: &'static str,
    pub instalado: bool,
    pub estado_sesion: &'static str,
    pub lee: bool,
    pub escribe: bool,
    pub sandbox: bool,
    pub recibos: bool,
    pub planifica: bool,
    pub api: bool,
}

impl AgenteCli for Agente {
    fn detectar(&self, env: Option<&HashMap<String, String>>) -> EstadoAgente {
        let personalizado = (self.id == "personalizado").then(|| crate::agente_personalizado::leer().ok().flatten()).flatten();
        let automatico = personalizado.as_ref().is_some_and(|p| p.salida.is_some());
        let integrado = if self.id == "personalizado" { automatico } else { self.integrado };
        let ruta = personalizado.map(|p| p.ejecutable).filter(|p| proveedores::es_archivo_ejecutable(p))
            .or_else(|| proveedores::resolver_binario(self.id, env));
        let api = crate::revision_api::admite(self.id);
        let instalado = ruta.is_some();
        let estado_sesion = proveedores::sesion(self.id, ruta.as_deref());
        EstadoAgente { id: self.id, nombre: self.nombre, instalado, estado_sesion,
            lee: integrado, escribe: integrado && !api, sandbox: integrado && !api, recibos: integrado || self.id == "ollama",
            planifica: integrado || self.id == "ollama", api }
    }

    fn solicitud(&self, cfg: &ConfigAgentes, rol: RolAgente, prompt: &str, cache: Option<&str>)
        -> Result<SolicitudAislada, String> {
        if !self.integrado { return Err(format!("AGENT_UNSUPPORTED: {}", self.nombre)); }
        crate::agents::construir_solicitud_rol_con_cache(cfg, self.id, rol, prompt, cache)
    }

    fn resultado(&self, stdout: &str) -> String { crate::proveedor_real::texto_final(self.id, stdout) }

    fn uso(&self, stdout: &str) -> Option<crate::provider_usage::UsoProveedor> {
        crate::provider_usage::parsear_uso_proveedor(self.id, stdout)
    }
}

pub fn detectar() -> Vec<EstadoAgente> {
    std::thread::scope(|scope| {
        let consultas: Vec<_> = REGISTRO.iter().map(|a| scope.spawn(|| a.detectar(None))).collect();
        consultas.into_iter().map(|consulta| consulta.join().expect("la detección no debe abortar")).collect()
    })
}

pub(crate) fn binario(cfg: &ConfigAgentes, id: &str) -> Option<PathBuf> {
    let agente = agente(id)?;
    match agente.id {
        "claude" => Some((&cfg.claude_bin).into()),
        "codex" => Some((&cfg.codex_bin).into()),
        "antigravity" => Some((&cfg.agy_bin).into()),
        "gemini" => proveedores::resolver_binario(id, None),
        "personalizado" => crate::agente_personalizado::leer().ok().flatten().filter(|p| p.salida.is_some()).map(|p| p.ejecutable),
        _ => None,
    }
}

#[cfg(unix)]
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn detecta_presencia_y_ausencia_en_un_path_aislado() {
        let dir = std::env::temp_dir().join(format!("registro-cli-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let env = HashMap::from([("PATH".into(), dir.to_string_lossy().into_owned())]);
        let adaptador = agente("opencode").unwrap();
        assert!(!adaptador.detectar(Some(&env)).instalado);
        let bin = dir.join("opencode");
        std::fs::write(&bin, "#!/bin/sh\nprintf 'OpenCode v1.2.3\\n'\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
        let estado = adaptador.detectar(Some(&env));
        assert!(estado.instalado);
        assert_eq!(proveedores::version_cli(&bin).as_deref(), Some("1.2.3"));
        assert_eq!(estado.estado_sesion, proveedores::NO_COMPROBABLE);
        assert!(!estado.escribe);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
