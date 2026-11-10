use serde::Serialize;
use std::{
    fs::{self, File},
    net::{TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct ManagedProcesses {
    children: Vec<Child>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Health {
    pub api: bool,
    pub castor: bool,
    pub ollama: bool,
    pub reranker: bool,
}

fn request_http(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let slash = rest.find('/').unwrap_or(rest.len());
    let (authority, path) = (
        &rest[..slash],
        if slash == rest.len() {
            "/"
        } else {
            &rest[slash..]
        },
    );
    let Ok(mut stream) = connect(authority) else {
        return false;
    };
    use std::io::{BufRead, BufReader, Write};
    if write!(
        stream,
        "GET {path} HTTP/1.0\r\nHost: {authority}\r\nConnection: close\r\n\r\n"
    )
    .is_err()
    {
        return false;
    }
    let mut response = String::new();
    if BufReader::new(stream).read_line(&mut response).is_err() {
        return false;
    }
    let code = response
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok());
    response.starts_with("HTTP/1.")
        && code.is_some_and(|status| {
            (200..300).contains(&status)
                || (url.ends_with("/v1/rerank") && (400..500).contains(&status))
        })
}

fn connect(authority: &str) -> std::io::Result<TcpStream> {
    let mut addrs = authority.to_socket_addrs()?;
    let addr = addrs
        .next()
        .ok_or_else(|| std::io::Error::other("host sin dirección"))?;
    TcpStream::connect_timeout(&addr, Duration::from_millis(700))
}

pub fn read_health(api: &str, castor: &str, ollama: &str, reranker: &str) -> Health {
    Health {
        api: request_http(&format!("{api}/api/health")),
        castor: request_http(&format!("{castor}/health")),
        ollama: request_http(ollama),
        reranker: request_http(reranker),
    }
}

fn node_command(home: &Path) -> std::ffi::OsString {
    if let Some(path) = std::env::var_os("WEIR_NODE") { return path; }
    [
        PathBuf::from("/opt/local/bin/node"),
        home.join(".nvm/current/bin/node"),
        home.join(".volta/bin/node"),
    ].into_iter().find(|path| path.is_file()).map_or_else(|| "node".into(), |path| path.into_os_string())
}

fn spawn(command: &mut Command, logs: &Path) -> std::io::Result<Child> {
    fs::create_dir_all(logs)?;
    let log = File::options()
        .create(true)
        .append(true)
        .open(logs.join("weir-processes.log"))?;
    let stderr = log.try_clone()?;
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(stderr))
        .spawn()
}

fn launch_if_unhealthy(
    url: &str,
    command: &mut Command,
    logs: &Path,
) -> std::io::Result<Option<Child>> {
    if request_http(url) {
        Ok(None)
    } else {
        spawn(command, logs).map(Some)
    }
}

impl ManagedProcesses {
    pub fn start(root: &Path) -> Result<Self, String> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or("No se encontró HOME")?;
        let logs = home.join("Library/Application Support/Weir/logs");
        let mut this = Self::default();
        let mut api_command;
        {
            api_command = Command::new(node_command(&home));
            api_command
                .arg(root.join("bin/orchestor-api.mjs"))
                .current_dir(root)
                .env("ORCHESTOR_API_PORT", "4327")
                .env("ORCHESTOR_DEV_PORT", "4328");
        }
        if let Some(child) =
            launch_if_unhealthy("http://127.0.0.1:4327/api/health", &mut api_command, &logs)
                .map_err(|e| format!("No se pudo iniciar Fiber: {e}"))?
        {
            this.children.push(child);
            if !wait_http("http://127.0.0.1:4327/api/health", Duration::from_secs(20)) {
                this.shutdown();
                return Err("Fiber no respondió en 4327; revisa logs/weir-processes.log".into());
            }
        }
        if !request_http("http://127.0.0.1:8080/health") {
            let binary = home.join("castor-buscador/bin/servidor");
            if binary.is_file() {
                let mut command = Command::new(binary);
                command
                    .current_dir(home.join("castor-buscador"))
                    .env(
                        "CASTOR_DB",
                        home.join("castor-buscador/datos/castor-busqueda.db"),
                    )
                    .env("CASTOR_OLLAMA", "http://192.168.1.145:11434")
                    .env("CASTOR_RERANKER", "http://192.168.1.145:11435/v1/rerank");
                match spawn(&mut command, &logs) {
                    Ok(child) => {
                        let index = this.children.len();
                        this.children.push(child);
                        if !wait_http("http://127.0.0.1:8080/health", Duration::from_secs(15)) {
                            stop_child(&mut this.children[index]);
                            this.children.remove(index);
                        }
                    }
                    Err(error) => {
                        eprintln!("Castor no pudo arrancar; Fiber seguirá disponible: {error}")
                    }
                }
            }
        }
        Ok(this)
    }

    pub fn shutdown(&mut self) {
        for child in &mut self.children {
            stop_child(child);
        }
        self.children.clear();
    }
}

impl Drop for ManagedProcesses {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn stop_child(child: &mut Child) {
    #[cfg(unix)]
    unsafe {
        libc::killpg(child.id() as i32, libc::SIGTERM);
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let _ = child.try_wait();
        #[cfg(unix)]
        let alive = unsafe { libc::killpg(child.id() as i32, 0) == 0 };
        #[cfg(not(unix))]
        let alive = child.try_wait().ok().flatten().is_none();
        if !alive || Instant::now() >= deadline {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    #[cfg(unix)]
    unsafe {
        libc::killpg(child.id() as i32, libc::SIGKILL);
    }
    let _ = child.wait();
}

fn wait_http(url: &str, timeout: Duration) -> bool {
    let end = Instant::now() + timeout;
    while Instant::now() < end {
        if request_http(url) {
            return true;
        }
        thread::sleep(Duration::from_millis(100));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        process::Command,
    };

    #[test]
    fn health_reader_uses_fake_local_servers() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            for _ in 0..4 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = String::new();
                let _ = BufReader::new(&mut stream).read_line(&mut request);
                let status = if request.starts_with("GET /down ") {
                    "503 Nope"
                } else {
                    "200 OK"
                };
                write!(stream, "HTTP/1.0 {status}\r\nContent-Length: 2\r\n\r\nOK").unwrap();
            }
        });
        let base = format!("http://{addr}");
        let health = read_health(
            &base,
            &base,
            &format!("{base}/tags"),
            &format!("{base}/down"),
        );
        assert!(health.api && health.castor && health.ollama, "{health:?}");
        assert!(!health.reranker);
        server.join().unwrap();
    }

    #[test]
    fn shuts_down_only_managed_process_group() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30 & wait"]);
        let mut processes = ManagedProcesses::default();
        processes
            .children
            .push(spawn(&mut command, &std::env::temp_dir().join("weir-test-logs")).unwrap());
        let pid = processes.children[0].id();
        processes.shutdown();
        assert!(processes.children.is_empty());
        #[cfg(unix)]
        assert_ne!(unsafe { libc::killpg(pid as i32, 0) }, 0);
    }

    #[test]
    fn reuses_healthy_service_and_starts_missing_service() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/health", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 256];
            let _ = stream.read(&mut request);
            write!(stream, "HTTP/1.0 200 OK\r\nContent-Length: 2\r\n\r\nOK").unwrap();
        });
        let logs = std::env::temp_dir().join("weir-test-logs");
        let mut unused = Command::new("false");
        assert!(launch_if_unhealthy(&url, &mut unused, &logs)
            .unwrap()
            .is_none());
        server.join().unwrap();

        let mut command = Command::new("sh");
        command.args(["-c", "sleep 30 & wait"]);
        let child = launch_if_unhealthy("http://127.0.0.1:1/health", &mut command, &logs)
            .unwrap()
            .unwrap();
        let mut managed = ManagedProcesses {
            children: vec![child],
        };
        managed.shutdown();
        assert!(managed.children.is_empty());
    }
}
