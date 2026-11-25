//! Aislamiento de procesos de agentes detrás de un `trait` con implementaciones por sistema operativo.
//! - macOS: `sandbox-exec` (Seatbelt) y llavero opt-in (`ORCHESTOR_AGY_KEYCHAIN_CLI=1`).
//! - Windows: AppContainer para Codex y Claude Code; token restringido para Antigravity (`agy`),
//!   reutilizando el código probado en `prototipo/puente-windows`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanalSalida { Stdout, Stderr }

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoAislamiento {
    /// El agente aplica su propio sandbox; macOS lo lanza sin Seatbelt externo.
    NativoDelAgente,
    /// Aislamiento estricto por carpeta (Codex, Claude Code, pruebas).
    ContenedorEstricto,
    /// Modo específico para Antigravity (`agy`): conserva acceso a credenciales del usuario
    /// (llavero en macOS solo con opt-in; token restringido en Windows).
    TokenRestringidoAgy,
}

#[derive(Debug, Clone)]
pub struct SolicitudAislada {
    pub programa: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub lectura_rx: Vec<PathBuf>,
    pub escritura_rw: Vec<PathBuf>,
    pub permitir_red: bool,
    pub modo: ModoAislamiento,
    pub permitir_llavero_agy: bool,
    pub env: Vec<(String, String)>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalidaAislada {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Contrato de aislamiento por sistema operativo.
pub trait Aislamiento: Send + Sync {
    fn nombre(&self) -> &'static str;
    fn ejecutar(&self, solicitud: &SolicitudAislada) -> Result<SalidaAislada, String>;

    /// Ejecuta una solicitud vigilando `cancelado`; al activarse termina el proceso hijo
    /// y devuelve `Err("CANCELLED")`.
    fn ejecutar_cancelable(
        &self,
        solicitud: &SolicitudAislada,
        cancelado: &AtomicBool,
    ) -> Result<SalidaAislada, String> {
        if cancelado.load(Ordering::SeqCst) {
            return Err("CANCELLED".into());
        }
        self.ejecutar(solicitud)
    }

    fn ejecutar_cancelable_con_lineas(
        &self,
        solicitud: &SolicitudAislada,
        cancelado: &AtomicBool,
        _al_linea: &(dyn Fn(CanalSalida, &str) + Send + Sync),
    ) -> Result<SalidaAislada, String> {
        self.ejecutar_cancelable(solicitud, cancelado)
    }
}

/// Devuelve la implementación nativa de aislamiento del sistema operativo actual.
pub fn aislamiento_nativo() -> Box<dyn Aislamiento> {
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::AislamientoMacOs)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::AislamientoWindows)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Box::new(AislamientoNoSoportado)
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
struct AislamientoNoSoportado;

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
impl Aislamiento for AislamientoNoSoportado {
    fn nombre(&self) -> &'static str {
        "no-soportado"
    }

    fn ejecutar(&self, _solicitud: &SolicitudAislada) -> Result<SalidaAislada, String> {
        Err("ISOLATION_UNSUPPORTED: sistema operativo sin aislamiento implementado".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devuelve_aislamiento_nativo_del_sistema() {
        let a = aislamiento_nativo();
        #[cfg(target_os = "macos")]
        assert_eq!(a.nombre(), "macos-sandbox-exec");
        #[cfg(target_os = "windows")]
        assert_eq!(a.nombre(), "windows-appcontainer-token");
    }
}
