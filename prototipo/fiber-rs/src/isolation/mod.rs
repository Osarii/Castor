//! Aislamiento de procesos de agentes detrás de un `trait` con implementaciones por sistema operativo.
//! - macOS: `sandbox-exec` (Seatbelt) y acceso al llavero configurable para Antigravity.
//! - Windows: AppContainer para Codex y Claude Code; token restringido para Antigravity (`agy`).

pub mod silencio;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(any(target_os = "windows", test))]
mod windows_command;
#[cfg(test)]
use windows_command::entorno_base_windows;

/// Marca en `SolicitudAislada::env` que pone la protección por nivel de permisos (Completo y Medio):
/// el proceso puede leer y ejecutar el navegador predeterminado del usuario.
pub const PERMITIR_NAVEGADOR: &str = "QUIMERA_PERMITIR_NAVEGADOR";

/// Navegador concedido a esta solicitud, si su nivel de permisos lo permite.
#[cfg(target_os = "macos")]
pub(crate) fn navegador_permitido(sol: &SolicitudAislada) -> Option<&'static navegador::NavegadorSistema> {
    sol.env.iter().any(|(k, v)| k == PERMITIR_NAVEGADOR && v == "1").then(navegador::predeterminado).flatten()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanalSalida { Stdout, Stderr }

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
mod privado;
#[cfg(target_os = "macos")]
mod descendientes;
#[cfg(target_os = "macos")]
pub(crate) mod git_worktree;
#[cfg(target_os = "macos")]
pub mod navegador;
#[cfg(target_os = "windows")]
pub mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoAislamiento {
    /// macOS: proyecto y sesión propia, con bloqueo preventivo de datos privados.
    ProyectoPrivado,
    /// El agente aplica su propio sandbox; macOS lo lanza sin Seatbelt externo.
    NativoDelAgente,
    /// Aislamiento estricto por carpeta (Codex, Claude Code, pruebas).
    ContenedorEstricto,
    /// Sandbox estricto de pruebas; la limpieza se indica en `SolicitudAislada::limpiar_descendientes`.
    Pruebas,
    /// Servidor de evidencia, con entrada solo por un puerto de loopback.
    VistaLocal(u16),
    /// Procesos de una copia desechable, con los puertos reservados para el recorrido.
    RecorridoLocal([u16; 4]),
    /// Modo específico para Antigravity (`agy`): conserva acceso a credenciales del usuario
    /// (llavero en macOS solo con opt-in; token restringido en Windows).
    TokenRestringidoAgy,
}

#[derive(Clone)]
pub struct SolicitudAislada {
    pub programa: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub lectura_rx: Vec<PathBuf>,
    pub escritura_rw: Vec<PathBuf>,
    /// Rutas privadas que tampoco pueden leerse, aunque estén dentro del proyecto.
    pub denegadas: Vec<PathBuf>,
    pub permitir_red: bool,
    pub modo: ModoAislamiento,
    /// Marca una corrida de pruebas: solo loopback y cierre de descendientes, con cualquier perfil de permisos.
    pub limpiar_descendientes: bool,
    pub permitir_llavero_agy: bool,
    pub env: Vec<(String, String)>,
    pub timeout_ms: Option<u64>,
    pub silence_timeout_ms: Option<u64>,
}

impl std::fmt::Debug for SolicitudAislada {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SolicitudAislada")
            .field("programa", &self.programa)
            .field("cwd", &self.cwd)
            .field("modo", &self.modo)
            .field("limpiar_descendientes", &self.limpiar_descendientes)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalidaAislada {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub const AVISO_PROCESOS_PRUEBAS: &str = "Las pruebas dejaron procesos abiertos; Quimera los cerró";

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
    /// Entrega eventos durante un chat cooperativo de Codex.
    #[cfg(windows)]
    fn ejecutar_chat_codex(
        &self, solicitud: &SolicitudAislada, cancelado: &AtomicBool,
        al_linea: &(dyn Fn(CanalSalida, &str) + Send + Sync),
    ) -> Result<SalidaAislada, String> {
        self.ejecutar_cancelable_con_lineas(solicitud, cancelado, al_linea)
    }
}

/// Indica si el aislamiento nativo está disponible en el sistema actual y, si no, el motivo.
pub fn aislamiento_disponible() -> (bool, Option<String>) {
    #[cfg(target_os = "macos")]
    {
        if std::path::Path::new("/usr/bin/sandbox-exec").is_file() {
            (true, None)
        } else {
            (false, Some("Falta el ejecutable sandbox-exec de macOS.".to_string()))
        }
    }
    #[cfg(target_os = "windows")]
    {
        (true, None)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        (
            false,
            Some("El aislamiento nativo requiere macOS sandbox-exec o Windows AppContainer.".to_string()),
        )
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
    fn entorno_windows_no_hereda_secretos() {
        let secreto = format!("FIBER_SECRET_TEST_{}", std::process::id());
        std::env::set_var(&secreto, "marcador");
        let entorno = entorno_base_windows(&[("HOME".into(), "C:\\agente".into())]);
        std::env::remove_var(&secreto);
        assert!(!entorno.iter().any(|(clave, _)| clave == &secreto));
        assert!(entorno.iter().any(|(clave, valor)| clave == "HOME" && valor == "C:\\agente"));
    }

    #[test]
    fn devuelve_aislamiento_nativo_del_sistema() {
        let a = aislamiento_nativo();
        let (disponible, motivo) = aislamiento_disponible();
        #[cfg(target_os = "macos")]
        {
            assert_eq!(a.nombre(), "macos-sandbox-exec");
            assert_eq!(disponible, std::path::Path::new("/usr/bin/sandbox-exec").is_file());
            assert_eq!(motivo.is_none(), disponible);
        }
        #[cfg(target_os = "windows")]
        {
            assert_eq!(a.nombre(), "windows-appcontainer-token");
            assert!(disponible);
            assert!(motivo.is_none());
        }
    }
}
