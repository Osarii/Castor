//! Starts only the selected repository's conventional dev/start package script.
use crate::{process_group::ProcessGroup, source::project_root, static_server::dev_script};
use std::{
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use url::Url;

pub struct DevServer {
    child: ProcessGroup,
    log: PathBuf,
}

impl DevServer {
    pub fn start(root: &Path, log: &Path) -> Result<Self, String> {
        let root = project_root(root)?;
        let (manager, script) = dev_script(&root)?
            .ok_or("No encontré un script `dev` o `start` en package.json".to_string())?;
        let output = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(log)
            .map_err(|e| format!("No se pudo crear el registro del servidor: {e}"))?;
        let error_output = output
            .try_clone()
            .map_err(|e| format!("No se pudo preparar el registro: {e}"))?;
        let mut command = Command::new(manager.clone());
        command
            .args(["run", &script])
            .current_dir(&root)
            .stdin(Stdio::null())
            .stdout(Stdio::from(output))
            .stderr(Stdio::from(error_output));
        let child = ProcessGroup::spawn(&mut command)
            .map_err(|e| format!("No se pudo iniciar el servidor del proyecto: {e}"))?;
        let mut server = Self { child, log: log.to_path_buf() };

        let deadline = Instant::now() + Duration::from_secs(12);
        loop {
            if server.url().is_some() {
                break;
            }
            if server.child.exited().map_err(|e| e.to_string())? {
                let detail = server.output();
                return Err(if detail.is_empty() {
                    format!("El comando `{manager} run {script}` terminó sin iniciar el servidor.")
                } else {
                    format!("El comando `{manager} run {script}` falló:\n{detail}")
                });
            }
            if Instant::now() >= deadline { break; }
            thread::sleep(Duration::from_millis(150));
        }
        Ok(server)
    }

    pub fn url(&self) -> Option<String> {
        let log = fs::read_to_string(&self.log).ok()?;
        for token in log.split_whitespace() {
            let Some(start) = token.find("http://") else { continue; };
            let candidate = token[start..]
                .split('\u{1b}')
                .next()
                .unwrap_or_default()
                .trim_end_matches([',', ';', ')', ']']);
            let Ok(url) = Url::parse(candidate) else { continue; };
            if matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]" | "::1"))
                && url.port().is_some()
            {
                return Some(url.to_string());
            }
        }
        None
    }

    pub fn output(&self) -> String {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .lines()
            .rev()
            .take(12)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n")
            .chars()
            .take(1600)
            .collect()
    }

    pub fn running(&mut self) -> Result<bool, String> {
        self.child.exited().map(|exited| !exited).map_err(|e| e.to_string())
    }

    pub fn stop(&mut self) -> Result<(), String> {
        self.child.close().map(|_| ()).map_err(|e| e.to_string())
    }
}

impl Drop for DevServer {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
