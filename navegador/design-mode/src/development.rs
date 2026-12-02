//! El inicio falla cerrado hasta disponer de aislamiento y aprobación del contenido.
use crate::source::project_root;
use std::{
    path::Path,
    process::{Child, Command},
};
pub struct DevServer {
    child: Child,
}
impl DevServer {
    pub fn start(root: &Path, log: &Path) -> Result<Self, String> {
        let _ = (project_root(root)?, log);
        // shortcut: falta un lanzador persistente con aislamiento y aprobación por hash; nunca ejecutar en el host.
        Err("El servidor de Diseño está bloqueado hasta integrar aislamiento de procesos y aprobación de package.json por hash. Inicia un servidor de confianza fuera de Quimera y abre su dirección local.".into())
    }
    pub fn running(&mut self) -> Result<bool, String> {
        Ok(self.child.try_wait().map_err(|e| e.to_string())?.is_none())
    }
    pub fn stop(&mut self) -> Result<(), String> {
        if !self.running()? {
            return Ok(());
        }
        #[cfg(unix)]
        {
            let _ = Command::new("kill")
                .args(["-TERM", "--", &format!("-{}", self.child.id())])
                .status();
        }
        #[cfg(windows)]
        {
            let _ = Command::new("taskkill")
                .args(["/PID", &self.child.id().to_string(), "/T", "/F"])
                .status();
        }
        let _ = self.child.kill();
        self.child.wait().map_err(|e| e.to_string())?;
        Ok(())
    }
}
impl Drop for DevServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rechaza_script_dev_sin_ejecutarlo_ni_crear_log() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(".git")).unwrap();
        std::fs::write(dir.path().join("package.json"), r#"{"scripts":{"dev":"touch ejecutado"}}"#).unwrap();
        let log = dir.path().join("server.log");
        let error = match DevServer::start(dir.path(), &log) {
            Ok(_) => panic!("No debe iniciar scripts sin aislamiento"),
            Err(error) => error,
        };
        assert!(error.contains("aislamiento"));
        assert!(!log.exists());
        assert!(!dir.path().join("ejecutado").exists());
    }
}
