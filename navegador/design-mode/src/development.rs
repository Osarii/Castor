//! Only the project's explicit `dev` script is launched, after the operator requests it.
use crate::source::project_root;
use std::{
    path::Path,
    process::{Child, Command, Stdio},
};
pub struct DevServer {
    child: Child,
}
impl DevServer {
    pub fn start(root: &Path, log: &Path) -> Result<Self, String> {
        let root = project_root(root)?;
        let package: serde_json::Value = serde_json::from_slice(
            &std::fs::read(root.join("package.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        if package["scripts"]["dev"].as_str().is_none() {
            return Err("El proyecto no tiene script dev en package.json".into());
        }
        let output = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .map_err(|e| e.to_string())?;
        let mut cmd = Command::new("bun");
        cmd.args(["run", "dev"])
            .current_dir(root)
            .stdin(Stdio::null())
            .stdout(output.try_clone().map_err(|e| e.to_string())?)
            .stderr(output);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let child = cmd
            .spawn()
            .map_err(|e| format!("No se pudo iniciar bun run dev: {e}"))?;
        Ok(Self { child })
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
