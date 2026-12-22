//! Inicia solo el comando de desarrollo del repositorio elegido, con puertos propios.
use crate::{process_group::ProcessGroup, source::project_root, static_server::dev_script};
use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use url::Url;

/// Carpetas donde puede vivir la página cuando la raíz no trae un comando.
const VISTAS: [&str; 4] = ["", "frontend", "web", "client"];

pub struct DevServer {
    child: ProcessGroup,
    log: PathBuf,
    port: u16,
}

struct Launch {
    cwd: PathBuf,
    program: String,
    args: Vec<String>,
}

fn launch(root: &Path) -> Result<Launch, String> {
    let bun = |cwd: PathBuf, args: &[&str]| Launch {
        cwd,
        program: "bun".into(),
        args: args.iter().map(|a| (*a).to_owned()).collect(),
    };
    // `quimera:dev` levanta la página y su servidor de datos; `dev` suele traer solo la página.
    let package = fs::read_to_string(root.join("package.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    if let Some(script) = package.as_ref().and_then(|p| p["scripts"]["quimera:dev"].as_str())
        && !script.trim().is_empty()
        && (!script.split_whitespace().any(|t| t.trim_start_matches("./") == "arranque.ts")
            || root.join("arranque.ts").is_file())
    {
        return Ok(bun(root.into(), &["--bun", "run", "quimera:dev"]));
    }
    if root.join("arranque.ts").is_file() {
        return Ok(bun(root.into(), &["--bun", "arranque.ts"]));
    }
    for folder in VISTAS {
        let cwd = root.join(folder);
        if !folder.is_empty()
            && !cwd.symlink_metadata().is_ok_and(|m| m.is_dir())
        {
            continue;
        }
        if let Some((program, script)) = dev_script(root, folder)? {
            return Ok(Launch { cwd, program, args: vec!["run".into(), script] });
        }
    }
    Err("Este proyecto todavía no tiene un comando para iniciar su página.".into())
}

/// El comando que usaría `start`, para saber si el proyecto tiene página propia.
pub fn command(root: &Path) -> Option<String> {
    launch(root).ok().map(|l| format!("{} {}", l.program, l.args.join(" ")))
}

/// Una app abierta desde el Finder recibe un PATH mínimo, sin Homebrew ni Bun.
fn search_path() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    #[cfg(unix)]
    {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        for relative in [".bun/bin", ".cargo/bin", ".local/bin"] {
            paths.extend(home.as_ref().map(|h| h.join(relative)));
        }
        paths.extend(
            [
                "/opt/homebrew/bin",
                "/opt/homebrew/opt/rustup/bin",
                "/usr/local/bin",
                "/opt/local/bin",
            ]
            .map(PathBuf::from),
        );
    }
    let mut unique = Vec::new();
    for path in paths {
        if path.is_absolute() && !unique.contains(&path) {
            unique.push(path);
        }
    }
    unique
}

fn find_program(name: &str, paths: &[PathBuf]) -> Result<PathBuf, String> {
    #[cfg(windows)]
    let names = [format!("{name}.exe"), format!("{name}.cmd")];
    #[cfg(not(windows))]
    let names = [name.to_owned()];
    paths
        .iter()
        .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
        .find(|p| p.is_file())
        .ok_or_else(|| format!("Falta {name} en esta computadora, y el proyecto lo usa para iniciar su página."))
}

/// Puertos libres distintos: se reservan juntos y se sueltan al final.
fn free_ports() -> Result<[u16; 5], String> {
    let mut held = Vec::new();
    for _ in 0..5 {
        held.push(TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?);
    }
    let mut ports = [0; 5];
    for (port, listener) in ports.iter_mut().zip(&held) {
        *port = listener.local_addr().map_err(|e| e.to_string())?.port();
    }
    Ok(ports)
}

impl DevServer {
    /// Vuelve pronto: compilar puede tardar minutos, así que la dirección se consulta con `url`.
    pub fn start(root: &Path, log: &Path) -> Result<Self, String> {
        let root = project_root(root)?;
        let launch = launch(&root)?;
        let paths = search_path();
        let program = find_program(&launch.program, &paths)?;
        let [port, api, third, fourth, fifth] = free_ports()?;
        let output = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(log)
            .map_err(|e| format!("No se pudo crear el registro del servidor: {e}"))?;
        let error_output = output
            .try_clone()
            .map_err(|e| format!("No se pudo preparar el registro: {e}"))?;
        let path: OsString = std::env::join_paths(
            std::iter::once(launch.cwd.join("node_modules/.bin")).chain(paths),
        )
        .map_err(|e| e.to_string())?;
        let mut command = Command::new(program);
        command
            .args(&launch.args)
            .current_dir(&launch.cwd)
            .env("PATH", path)
            .env("HOST", "127.0.0.1")
            .env("PORT", port.to_string())
            .env("QUIMERA_PORT_1", port.to_string())
            .env("QUIMERA_PORT_2", api.to_string())
            .env("QUIMERA_PORT_3", third.to_string())
            .env("QUIMERA_PORT_4", fourth.to_string())
            .env("QUIMERA_PORT_5", fifth.to_string())
            // Datos de prueba y ninguna ventana aparte: la página se ve dentro de Diseño.
            .env("QUIMERA_VERIFICACION", "1")
            .env("QUIMERA_SIN_TAURI", "1")
            .env("BROWSER", "none")
            .env("NO_COLOR", "1")
            .env_remove("FORCE_COLOR")
            .stdin(Stdio::null())
            .stdout(Stdio::from(output))
            .stderr(Stdio::from(error_output));
        let child = ProcessGroup::spawn(&mut command)
            .map_err(|e| format!("No se pudo iniciar la página del proyecto: {e}"))?;
        let mut server = Self { child, log: log.to_path_buf(), port };
        let deadline = Instant::now() + Duration::from_secs(4);
        while Instant::now() < deadline {
            if server.child.exited().map_err(|e| e.to_string())? {
                let detail = server.output();
                return Err(if detail.is_empty() {
                    "La página del proyecto se cerró apenas inició.".into()
                } else {
                    format!("La página del proyecto no pudo iniciar.\n{detail}")
                });
            }
            if server.url().is_some() {
                break;
            }
            thread::sleep(Duration::from_millis(150));
        }
        Ok(server)
    }

    /// Dirección que ya entrega una página: la asignada o, si el proyecto fija la suya, la del registro.
    pub fn url(&self) -> Option<String> {
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::limited(3))
            .timeout(Duration::from_millis(1500))
            .build()
            .ok()?;
        std::iter::once(format!("http://127.0.0.1:{}/", self.port))
            .chain(self.logged_urls())
            .find(|url| {
                client
                    .get(url)
                    .header("accept", "text/html")
                    .send()
                    .is_ok_and(|r| {
                        r.headers()
                            .get("content-type")
                            .and_then(|v| v.to_str().ok())
                            .is_some_and(|v| v.starts_with("text/html"))
                    })
            })
    }

    fn logged_urls(&self) -> Vec<String> {
        let log = fs::read_to_string(&self.log).unwrap_or_default();
        let mut urls = Vec::new();
        for token in log.split_whitespace() {
            let Some(start) = token.find("http://") else { continue };
            let candidate = token[start..]
                .split('\u{1b}')
                .next()
                .unwrap_or_default()
                .trim_end_matches(['.', ',', ';', ')', ']', '"', '\'']);
            let Ok(url) = Url::parse(candidate) else { continue };
            if matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]" | "::1"))
                && url.port().is_some()
                && !urls.contains(&url.to_string())
                && urls.len() < 4
            {
                urls.push(url.to_string());
            }
        }
        urls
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
        // El lanzador del proyecto cierra su propio servidor de datos al recibir el aviso.
        self.child.terminate(Duration::from_secs(3));
        self.child.close().map(|_| ()).map_err(|e| e.to_string())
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

    fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        for (path, text) in files {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        dir
    }
    fn args(files: &[(&str, &str)]) -> (String, Vec<String>, bool) {
        let dir = repo(files);
        let root = project_root(dir.path()).unwrap();
        let l = launch(&root).unwrap();
        (l.program, l.args, l.cwd == root)
    }

    #[test]
    fn prefiere_el_comando_que_levanta_todo_el_proyecto() {
        let scripts = r#"{"scripts":{"dev":"vite","quimera:dev":"bun --bun arranque.ts"}}"#;
        assert_eq!(
            args(&[("package.json", scripts), ("arranque.ts", ""), ("bun.lock", "")]),
            ("bun".into(), vec!["--bun".into(), "run".into(), "quimera:dev".into()], true)
        );
        // El script nombra un lanzador que todavía no existe: se usa la página sola.
        assert_eq!(
            args(&[("package.json", scripts), ("bun.lock", "")]).1,
            ["run", "dev"]
        );
        assert_eq!(args(&[("arranque.ts", "")]).1, ["--bun", "arranque.ts"]);
    }

    #[test]
    fn encuentra_la_pagina_en_una_subcarpeta() {
        let found = args(&[("frontend/package.json", r#"{"scripts":{"dev":"vite"}}"#), ("bun.lock", "")]);
        assert_eq!((found.0.as_str(), found.2), ("bun", false));
        assert!(launch(&project_root(repo(&[("README.md", "")]).path()).unwrap()).is_err());
    }

    #[test]
    fn busca_programas_fuera_del_path_minimo_del_finder() {
        #[cfg(unix)]
        assert!(search_path().contains(&PathBuf::from("/opt/homebrew/bin")));
        assert!(find_program("programa-que-no-existe", &search_path()).unwrap_err().contains("Falta"));
        let ports = free_ports().unwrap();
        assert_eq!(ports.iter().collect::<std::collections::HashSet<_>>().len(), 5);
    }
}
