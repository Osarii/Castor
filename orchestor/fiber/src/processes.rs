use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;

use crate::platform::{
    configure_process_group, exit_signal, metadata_file_id, KILL_SIGNAL, TERM_SIGNAL,
};

pub const OUTPUT_LIMIT: usize = 256 * 1024;
pub const BROKER_MAX_OUTPUT_BYTES: usize = 64 * 1024;
pub const BROKER_DEFAULT_TIMEOUT_MS: u64 = 30_000;
pub const KILL_GRACE_MS: u64 = 1_500;
pub const TERMINATION_CONFIRM_MS: u64 = 2_000;
pub const PIPE_DRAIN_TIMEOUT_MS: u64 = 200;

pub const SAFE_ENV_KEYS: &[&str] = &[
    "PATH",
    "HOME",
    "LANG",
    "LC_ALL",
    "TMPDIR",
    "SystemRoot",
    "COMSPEC",
];

pub const AGY_ALLOWED_ENV_KEYS: &[&str] = &[
    "PATH", "HOME", "USER", "LOGNAME", "SHELL", "LANG", "LC_ALL", "TERM",
];

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProcessError {
    #[error("{code}: {message}")]
    Broker { code: String, message: String },
    #[error("Invalid worktree cwd: {0}")]
    InvalidCwd(String),
    #[error("Process spawn error: {0}")]
    Spawn(String),
}

impl ProcessError {
    pub fn broker(code: &str, message: impl Into<String>) -> Self {
        Self::Broker {
            code: code.to_string(),
            message: message.into(),
        }
    }

    pub fn code(&self) -> &str {
        match self {
            Self::Broker { code, .. } => code.as_str(),
            Self::InvalidCwd(_) => "INVALID_CWD",
            Self::Spawn(_) => "SPAWN_ERROR",
        }
    }
}

/// Format current UTC time as ISO-8601 (`YYYY-MM-DDTHH:MM:SS.mmmZ`).
pub fn now_iso8601() -> String {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let secs = dur.as_secs() as i64;
    let millis = dur.subsec_millis();
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;

    // Civil date from days since 1970-01-01 (Howard Hinnant algorithm)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        year, m, d, hour, minute, second, millis
    )
}

pub fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_millis() as u64
}

/// Minimal environment for TrustedRunnerDispatcher (`src/trusted-runner.mjs`).
pub fn minimal_env(
    overrides: &BTreeMap<String, Option<String>>,
    source_env: Option<&BTreeMap<String, String>>,
) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    for key in SAFE_ENV_KEYS {
        let val = if let Some(src) = source_env {
            src.get(*key).cloned()
        } else {
            std::env::var(key).ok()
        };
        if let Some(v) = val {
            if !v.is_empty() {
                env.insert((*key).to_string(), v);
            }
        }
    }
    env.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
    env.insert("CI".to_string(), "1".to_string());
    for (k, v) in overrides {
        match v {
            Some(val) => {
                env.insert(k.clone(), val.clone());
            }
            None => {
                env.remove(k);
            }
        }
    }
    env
}

/// Base minimal environment for LiveRunner (`server/live-runner.mjs`).
pub fn base_env(extra: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default();
    let path = std::env::var("PATH").unwrap_or_else(|_| {
        if cfg!(windows) {
            String::new()
        } else {
            "/opt/local/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin".to_string()
        }
    });
    let tmpdir = std::env::var("TMPDIR")
        .or_else(|_| std::env::var("TEMP"))
        .unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().to_string());
    let lang = std::env::var("LANG").unwrap_or_else(|_| "en_US.UTF-8".to_string());
    let user = std::env::var("USER").unwrap_or_default();
    let logname = std::env::var("LOGNAME").unwrap_or_else(|_| user.clone());
    let shell = std::env::var("SHELL")
        .or_else(|_| std::env::var("COMSPEC"))
        .unwrap_or_else(|_| if cfg!(windows) { "cmd.exe" } else { "/bin/zsh" }.to_string());

    env.insert("HOME".to_string(), home);
    env.insert("PATH".to_string(), path);
    env.insert("TMPDIR".to_string(), tmpdir);
    env.insert("LANG".to_string(), lang);
    env.insert("USER".to_string(), user);
    env.insert("LOGNAME".to_string(), logname);
    env.insert("SHELL".to_string(), shell);
    env.insert("CI".to_string(), "1".to_string());
    env.insert("NO_COLOR".to_string(), "1".to_string());
    env.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
    env.insert("GIT_ASKPASS".to_string(), "echo".to_string());
    env.insert("SSH_ASKPASS".to_string(), "echo".to_string());

    for (k, v) in extra {
        env.insert(k.clone(), v.clone());
    }
    env
}

/// Minimal environment for Agy child processes (`server/agy-provider.mjs`).
pub fn agy_child_env(
    source_env: Option<&BTreeMap<String, String>>,
    worktree_path: &Path,
) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    for key in AGY_ALLOWED_ENV_KEYS {
        let val = if let Some(src) = source_env {
            src.get(*key).cloned()
        } else {
            std::env::var(key).ok()
        };
        if let Some(v) = val {
            if !v.is_empty() {
                env.insert((*key).to_string(), v);
            }
        }
    }
    env.insert("CI".to_string(), "1".to_string());
    env.insert("NO_COLOR".to_string(), "1".to_string());
    env.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
    env.insert("GIT_CONFIG_NOSYSTEM".to_string(), "1".to_string());
    if !worktree_path.as_os_str().is_empty() {
        env.insert(
            "TMPDIR".to_string(),
            worktree_path.join(".tmp").to_string_lossy().to_string(),
        );
    }
    env
}

/// Minimal environment for isolated test sandbox (`server/agy-provider.mjs`).
pub fn test_sandbox_env(
    source_env: Option<&BTreeMap<String, String>>,
    tmp_dir: &Path,
) -> BTreeMap<String, String> {
    let get_var = |k: &str| -> Option<String> {
        if let Some(src) = source_env {
            src.get(k).cloned()
        } else {
            std::env::var(k).ok()
        }
    };
    let path = get_var("PATH").unwrap_or_else(|| {
        if cfg!(windows) {
            String::new()
        } else {
            "/usr/bin:/bin:/usr/sbin:/sbin".to_string()
        }
    });
    let lang = get_var("LANG").unwrap_or_else(|| "en_US.UTF-8".to_string());
    let tmp_str = tmp_dir.to_string_lossy().to_string();

    let mut env = BTreeMap::new();
    env.insert("PATH".to_string(), path);
    env.insert("HOME".to_string(), tmp_str.clone());
    env.insert("TMPDIR".to_string(), tmp_str.clone());
    env.insert("LANG".to_string(), lang);
    env.insert("CI".to_string(), "1".to_string());
    env.insert("NO_COLOR".to_string(), "1".to_string());
    env.insert("NODE_OPTIONS".to_string(), String::new());
    env.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
    env.insert("GIT_CONFIG_NOSYSTEM".to_string(), "1".to_string());
    let null_device = if cfg!(windows) { "NUL" } else { "/dev/null" };
    env.insert("GIT_CONFIG_GLOBAL".to_string(), null_device.to_string());
    env.insert("NPM_CONFIG_USERCONFIG".to_string(), null_device.to_string());
    env.insert(
        "NPM_CONFIG_CACHE".to_string(),
        tmp_dir.join("npm-cache").to_string_lossy().to_string(),
    );
    env
}

/// Check if a process group `-pid` has at least one living member.
pub fn is_process_group_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(unix)]
    {
        let pgid = -(pid as i32);
        let rc = unsafe { libc::kill(pgid, 0) };
        if rc == 0 {
            return true;
        }
        let err = std::io::Error::last_os_error();
        err.raw_os_error() == Some(libc::EPERM)
    }
    #[cfg(windows)]
    {
        let filter = format!("PID eq {pid}");
        Command::new("tasklist.exe")
            .args(["/FI", &filter, "/NH"])
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).contains(&pid.to_string()))
            .unwrap_or(false)
    }
}

/// Send signal to process group `-pid`, falling back to `pid`.
pub fn signal_process_group(pid: u32, sig: i32) {
    if pid == 0 {
        return;
    }
    #[cfg(unix)]
    {
        let pgid = -(pid as i32);
        let rc = unsafe { libc::kill(pgid, sig) };
        if rc != 0 {
            let err = std::io::Error::last_os_error();
            if err.raw_os_error() != Some(libc::ESRCH) {
                unsafe {
                    libc::kill(pid as i32, sig);
                }
            }
        }
    }
    #[cfg(windows)]
    {
        let mut command = Command::new("taskkill.exe");
        command.args(["/PID", &pid.to_string(), "/T"]);
        if sig == KILL_SIGNAL {
            command.arg("/F");
        }
        let _ = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// Detect leaked descendant PIDs belonging to process group `pid` or mentioning `cwd`.
pub fn leaked_descendants(pid: u32, cwd: Option<&Path>) -> Vec<u32> {
    if pid == 0 {
        return Vec::new();
    }
    #[cfg(unix)]
    let output = Command::new("/bin/ps")
        .args(["-axo", "pid=,pgid=,command="])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();

    #[cfg(windows)]
    let output = {
        let script = "Get-CimInstance Win32_Process | ForEach-Object { '{0} {1} {2}' -f $_.ProcessId,$_.ParentProcessId,$_.CommandLine }";
        Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
    };

    let Ok(out) = output else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let self_pid = std::process::id();
    let cwd_str = cwd.map(|p| p.to_string_lossy().to_string());
    let mut leaked = Vec::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(p_str) = parts.next() else { continue };
        let Some(group_or_parent_str) = parts.next() else {
            continue;
        };
        let Ok(row_pid) = p_str.parse::<u32>() else {
            continue;
        };
        let Ok(row_group_or_parent) = group_or_parent_str.parse::<u32>() else {
            continue;
        };
        if row_pid == self_pid {
            continue;
        }
        let cmd_rest: String = parts.collect::<Vec<_>>().join(" ");
        #[cfg(unix)]
        let in_group = row_group_or_parent == pid;
        #[cfg(windows)]
        let in_group = row_group_or_parent == pid;
        let in_cwd = cwd_str
            .as_ref()
            .map(|c| !c.is_empty() && cmd_rest.contains(c.as_str()))
            .unwrap_or(false)
            && row_pid != pid;
        if in_group || in_cwd {
            leaked.push(row_pid);
        }
    }
    leaked
}

/// Alias for `leaked_descendants` matching the specification name.
pub fn detect_leaked_descendants(pid: u32, cwd: Option<&Path>) -> Vec<u32> {
    leaked_descendants(pid, cwd)
}

/// Bound raw output bytes to `limit`, returning the UTF-8 lossy string and whether overflow occurred.
pub fn bounded_output(bytes: &[u8], limit: usize) -> (String, bool) {
    if bytes.len() <= limit {
        (String::from_utf8_lossy(bytes).into_owned(), false)
    } else {
        (String::from_utf8_lossy(&bytes[..limit]).into_owned(), true)
    }
}

pub fn kill_pids(pids: &[u32], sig: i32) {
    for &p in pids {
        if p > 0 {
            signal_process_group(p, sig);
        }
    }
}

pub fn signal_name(sig: i32) -> String {
    if sig == TERM_SIGNAL {
        return "SIGTERM".to_string();
    }
    if sig == KILL_SIGNAL {
        return "SIGKILL".to_string();
    }
    #[cfg(unix)]
    match sig {
        libc::SIGINT => "SIGINT".to_string(),
        libc::SIGHUP => "SIGHUP".to_string(),
        libc::SIGABRT => "SIGABRT".to_string(),
        libc::SIGALRM => "SIGALRM".to_string(),
        libc::SIGPIPE => "SIGPIPE".to_string(),
        other => format!("SIG{}", other),
    }
    #[cfg(windows)]
    {
        format!("SIG{sig}")
    }
}

pub type ChunkCallback = Arc<dyn Fn(&str, &str) + Send + Sync>;

#[derive(Clone)]
pub struct SpawnGroupOptions {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, String>,
    pub stdin_data: Option<Vec<u8>>,
    pub timeout_ms: u64,
    pub kill_grace_ms: u64,
    pub termination_confirm_ms: u64,
    pub pipe_drain_timeout_ms: u64,
    pub output_limit: usize,
    pub on_chunk: Option<ChunkCallback>,
    pub cancel_flag: Option<Arc<AtomicBool>>,
}

impl Default for SpawnGroupOptions {
    fn default() -> Self {
        Self {
            executable: PathBuf::new(),
            args: Vec::new(),
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            env: base_env(&BTreeMap::new()),
            stdin_data: None,
            timeout_ms: 60_000,
            kill_grace_ms: KILL_GRACE_MS,
            termination_confirm_ms: TERMINATION_CONFIRM_MS,
            pipe_drain_timeout_ms: PIPE_DRAIN_TIMEOUT_MS,
            output_limit: OUTPUT_LIMIT,
            on_chunk: None,
            cancel_flag: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnGroupResult {
    pub ok: bool,
    pub code: Option<i32>,
    pub signal: Option<String>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub cancelled: bool,
    pub output_overflow: bool,
    pub termination: String,
    pub pid: Option<u32>,
    pub started_at: String,
    pub finished_at: String,
    pub duration_ms: u64,
}

fn spawn_pipe_reader<R: Read + Send + 'static>(
    mut reader: R,
    stream_name: &'static str,
    limit: usize,
    on_chunk: Option<ChunkCallback>,
    overflow_flag: Arc<AtomicBool>,
    done_tx: mpsc::Sender<()>,
) -> Arc<Mutex<Vec<u8>>> {
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let buffer_clone = Arc::clone(&buffer);
    thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    let slice = &chunk[..n];
                    let text_piece = {
                        let mut guard = buffer_clone.lock().unwrap_or_else(|e| e.into_inner());
                        if guard.len() < limit {
                            let remaining = limit - guard.len();
                            let take = remaining.min(n);
                            guard.extend_from_slice(&slice[..take]);
                            if take < n {
                                overflow_flag.store(true, Ordering::SeqCst);
                            }
                            Some(String::from_utf8_lossy(&slice[..take]).into_owned())
                        } else {
                            overflow_flag.store(true, Ordering::SeqCst);
                            None
                        }
                    };
                    if let (Some(cb), Some(txt)) = (&on_chunk, text_piece) {
                        if !txt.is_empty() {
                            cb(stream_name, &txt);
                        }
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        let _ = done_tx.send(());
    });
    buffer
}

/// Spawn a process in its own process group (`setpgid(0, 0)`), enforce timeout/cancellation
/// and output limits, kill the entire group on timeout/cancel/leak, and confirm group death.
pub fn spawn_group(options: SpawnGroupOptions) -> SpawnGroupResult {
    let started_at = now_iso8601();
    let started_instant = Instant::now();

    let mut cmd = Command::new(&options.executable);
    cmd.args(&options.args)
        .current_dir(&options.cwd)
        .env_clear()
        .envs(&options.env)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    configure_process_group(&mut cmd);

    if options.stdin_data.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            return SpawnGroupResult {
                ok: false,
                code: None,
                signal: None,
                stdout: String::new(),
                stderr: err.to_string(),
                timed_out: false,
                cancelled: false,
                output_overflow: false,
                termination: "SPAWN_ERROR".to_string(),
                pid: None,
                started_at,
                finished_at: now_iso8601(),
                duration_ms: started_instant.elapsed().as_millis() as u64,
            };
        }
    };

    let pid = child.id();

    if let Some(stdin_bytes) = options.stdin_data {
        if let Some(mut stdin_pipe) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin_pipe.write_all(&stdin_bytes);
        }
    }

    let overflow_flag = Arc::new(AtomicBool::new(false));
    let (pipes_tx, pipes_rx) = mpsc::channel();
    let stdout_pipe = child.stdout.take().expect("stdout piped");
    let stderr_pipe = child.stderr.take().expect("stderr piped");

    let stdout_buf = spawn_pipe_reader(
        stdout_pipe,
        "stdout",
        options.output_limit,
        options.on_chunk.clone(),
        Arc::clone(&overflow_flag),
        pipes_tx.clone(),
    );
    let stderr_buf = spawn_pipe_reader(
        stderr_pipe,
        "stderr",
        options.output_limit,
        options.on_chunk.clone(),
        Arc::clone(&overflow_flag),
        pipes_tx,
    );

    let mut timed_out = false;
    let mut cancelled = false;
    let mut killed = false;
    let mut kill_sent_at: Option<Instant> = None;
    let mut sigkill_sent = false;
    let timeout_dur = Duration::from_millis(options.timeout_ms);
    let grace_dur = Duration::from_millis(options.kill_grace_ms);

    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {}
            Err(_) => break None,
        }

        if !killed {
            if let Some(cancel) = &options.cancel_flag {
                if cancel.load(Ordering::SeqCst) {
                    cancelled = true;
                    killed = true;
                    signal_process_group(pid, TERM_SIGNAL);
                    kill_sent_at = Some(Instant::now());
                }
            }
        }

        if !killed && started_instant.elapsed() >= timeout_dur {
            timed_out = true;
            killed = true;
            signal_process_group(pid, TERM_SIGNAL);
            kill_sent_at = Some(Instant::now());
        }

        if killed && !sigkill_sent {
            if let Some(sent_at) = kill_sent_at {
                if sent_at.elapsed() >= grace_dur {
                    sigkill_sent = true;
                    signal_process_group(pid, KILL_SIGNAL);
                }
            }
        }

        thread::sleep(Duration::from_millis(10));
    };

    // Leader has exited. Allow up to pipe_drain_timeout_ms for both stdout and stderr pipes to close.
    // If a leaked grandchild holds stdio open, do not block forever.
    let drain_deadline = Instant::now() + Duration::from_millis(options.pipe_drain_timeout_ms);
    let mut pipes_closed = 0;
    while pipes_closed < 2 {
        let now = Instant::now();
        if now >= drain_deadline {
            break;
        }
        match pipes_rx.recv_timeout(drain_deadline.saturating_duration_since(now)) {
            Ok(()) => pipes_closed += 1,
            Err(_) => break,
        }
    }

    let mut leaked = leaked_descendants(pid, Some(&options.cwd));
    let group_still_alive = is_process_group_alive(pid);

    let termination = if killed || group_still_alive || !leaked.is_empty() {
        signal_process_group(pid, TERM_SIGNAL);
        let grace_deadline = Instant::now() + grace_dur;
        while Instant::now() < grace_deadline && is_process_group_alive(pid) {
            thread::sleep(Duration::from_millis(20));
        }
        if is_process_group_alive(pid) {
            signal_process_group(pid, KILL_SIGNAL);
        }
        if !leaked.is_empty() {
            kill_pids(&leaked, KILL_SIGNAL);
        }

        let confirm_deadline =
            Instant::now() + Duration::from_millis(options.termination_confirm_ms);
        while Instant::now() < confirm_deadline {
            leaked = leaked_descendants(pid, Some(&options.cwd));
            if !is_process_group_alive(pid) && leaked.is_empty() {
                break;
            }
            signal_process_group(pid, KILL_SIGNAL);
            if !leaked.is_empty() {
                kill_pids(&leaked, KILL_SIGNAL);
            }
            thread::sleep(Duration::from_millis(25));
        }

        // Wait briefly for pipes to finish draining now that leaked descendants were killed
        let post_kill_drain = Instant::now() + Duration::from_millis(50);
        while pipes_closed < 2 && Instant::now() < post_kill_drain {
            match pipes_rx.recv_timeout(Duration::from_millis(10)) {
                Ok(()) => pipes_closed += 1,
                Err(_) => break,
            }
        }

        leaked = leaked_descendants(pid, Some(&options.cwd));
        if !is_process_group_alive(pid) && leaked.is_empty() {
            "CONFIRMED".to_string()
        } else {
            "UNCONFIRMED".to_string()
        }
    } else {
        "CLEAN".to_string()
    };

    let code = exit_status.and_then(|s| s.code());
    let signal = exit_status.and_then(exit_signal).map(signal_name);

    let stdout_bytes = stdout_buf.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let stderr_bytes = stderr_buf.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let (stdout, stdout_ovf) = bounded_output(&stdout_bytes, options.output_limit);
    let (stderr, stderr_ovf) = bounded_output(&stderr_bytes, options.output_limit);
    let output_overflow = overflow_flag.load(Ordering::SeqCst) || stdout_ovf || stderr_ovf;

    let ok = code == Some(0) && !timed_out && !cancelled && termination != "UNCONFIRMED";

    SpawnGroupResult {
        ok,
        code,
        signal,
        stdout,
        stderr,
        timed_out,
        cancelled,
        output_overflow,
        termination,
        pid: Some(pid),
        started_at,
        finished_at: now_iso8601(),
        duration_ms: started_instant.elapsed().as_millis() as u64,
    }
}

/// Validate that a `cwd` is a physical directory inside `allowed_root` (`src/trusted-runner.mjs`).
pub fn validate_worktree_cwd(cwd: &Path, allowed_root: &Path) -> Result<PathBuf, ProcessError> {
    if cwd.as_os_str().is_empty() {
        return Err(ProcessError::InvalidCwd(
            "Task execution requires a non-empty cwd".to_string(),
        ));
    }
    if allowed_root.as_os_str().is_empty() {
        return Err(ProcessError::InvalidCwd(
            "TrustedRunnerDispatcher requires an allowedRoot path".to_string(),
        ));
    }
    let resolved_cwd = fs::canonicalize(cwd).map_err(|e| {
        ProcessError::InvalidCwd(format!("Cannot resolve cwd {}: {}", cwd.display(), e))
    })?;
    let resolved_root = fs::canonicalize(allowed_root).map_err(|e| {
        ProcessError::InvalidCwd(format!(
            "Cannot resolve allowedRoot {}: {}",
            allowed_root.display(),
            e
        ))
    })?;
    if resolved_cwd != resolved_root && !resolved_cwd.starts_with(&resolved_root) {
        return Err(ProcessError::InvalidCwd(format!(
            "Task cwd \"{}\" is outside allowed root \"{}\"",
            resolved_cwd.display(),
            resolved_root.display()
        )));
    }
    Ok(resolved_cwd)
}

// ============================================================================
// Broker (`src/broker.mjs`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokerOptions {
    pub cwd: PathBuf,
    pub allowed_root: PathBuf,
    pub env: BTreeMap<String, String>,
    pub timeout_ms: u64,
    pub max_output_bytes: usize,
    pub stdin: Option<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokerResult {
    pub exit_code: i32,
    pub signal: Option<String>,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u64,
}

fn assert_no_symlink_in_path(target_path: &Path, stop_at_root: &Path) -> Result<(), ProcessError> {
    let resolved_target = PathBuf::from(target_path);
    let resolved_root =
        fs::canonicalize(stop_at_root).unwrap_or_else(|_| stop_at_root.to_path_buf());

    let mut current = PathBuf::from("/");
    for component in resolved_target.components() {
        use std::path::Component;
        match component {
            Component::RootDir => {
                current = PathBuf::from("/");
                continue;
            }
            Component::CurDir => continue,
            Component::ParentDir => {
                current.pop();
                continue;
            }
            Component::Prefix(p) => {
                current.push(p.as_os_str());
                continue;
            }
            Component::Normal(seg) => {
                current.push(seg);
            }
        }

        let st = fs::symlink_metadata(&current).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                ProcessError::broker(
                    "BROKER_CWD_MISSING",
                    format!(
                        "Working directory does not exist: {}",
                        target_path.display()
                    ),
                )
            } else {
                ProcessError::broker("BROKER_CWD_STAT_FAILED", e.to_string())
            }
        })?;

        if st.file_type().is_symlink() {
            let real_current = fs::canonicalize(&current).unwrap_or_else(|_| current.clone());
            if current.starts_with(&resolved_root) || real_current.starts_with(&resolved_root) {
                return Err(ProcessError::broker(
                    "BROKER_SYMLINK_CWD",
                    format!("Refusing symlink segment in cwd: {}", current.display()),
                ));
            }
        }
    }
    Ok(())
}

pub fn validate_broker_cwd(cwd: &Path, allowed_root: &Path) -> Result<PathBuf, ProcessError> {
    if cwd.as_os_str().is_empty() {
        return Err(ProcessError::broker(
            "BROKER_INVALID_CWD",
            "cwd is required and must be a non-empty string",
        ));
    }
    if allowed_root.as_os_str().is_empty() {
        return Err(ProcessError::broker(
            "BROKER_INVALID_ROOT",
            "allowedRoot is required and must be a non-empty string",
        ));
    }

    let real_root = fs::canonicalize(allowed_root).map_err(|_| {
        ProcessError::broker(
            "BROKER_ROOT_MISSING",
            format!("Allowed root does not exist: {}", allowed_root.display()),
        )
    })?;
    let root_meta = fs::metadata(&real_root).map_err(|_| {
        ProcessError::broker(
            "BROKER_ROOT_MISSING",
            format!("Allowed root does not exist: {}", allowed_root.display()),
        )
    })?;
    if !root_meta.is_dir() {
        return Err(ProcessError::broker(
            "BROKER_ROOT_NOT_DIR",
            format!(
                "Allowed root is not a directory: {}",
                allowed_root.display()
            ),
        ));
    }

    assert_no_symlink_in_path(cwd, &real_root)?;

    let real_cwd = fs::canonicalize(cwd).map_err(|_| {
        ProcessError::broker(
            "BROKER_CWD_MISSING",
            format!("Working directory does not exist: {}", cwd.display()),
        )
    })?;
    let cwd_meta = fs::metadata(&real_cwd).map_err(|_| {
        ProcessError::broker(
            "BROKER_CWD_MISSING",
            format!("Working directory does not exist: {}", cwd.display()),
        )
    })?;
    if !cwd_meta.is_dir() {
        return Err(ProcessError::broker(
            "BROKER_CWD_NOT_DIR",
            format!("cwd is not a directory: {}", cwd.display()),
        ));
    }

    if real_cwd != real_root && !real_cwd.starts_with(&real_root) {
        return Err(ProcessError::broker(
            "BROKER_CWD_OUTSIDE_ROOT",
            format!(
                "cwd ({}) is outside allowedRoot ({})",
                real_cwd.display(),
                real_root.display()
            ),
        ));
    }

    let root_lstat = fs::symlink_metadata(allowed_root).ok();
    let cwd_lstat = fs::symlink_metadata(cwd).ok();
    if let (Some(rl), Some(cl)) = (root_lstat, cwd_lstat) {
        if metadata_file_id(&rl) == metadata_file_id(&root_meta)
            && metadata_file_id(&cl) != metadata_file_id(&cwd_meta)
            && cwd.starts_with(allowed_root)
        {
            return Err(ProcessError::broker(
                "BROKER_SYMLINK_CWD",
                format!("cwd resolves through a symlink: {}", cwd.display()),
            ));
        }
    }

    Ok(real_cwd)
}

/// Safe subprocess execution without a shell (`src/broker.mjs`).
pub fn run_command(
    executable: &str,
    args: &[String],
    options: &BrokerOptions,
) -> Result<BrokerResult, ProcessError> {
    if executable.trim().is_empty() || executable.contains('\0') {
        return Err(ProcessError::broker(
            "BROKER_INVALID_EXECUTABLE",
            "executable must be a non-empty string without null bytes",
        ));
    }
    for (i, arg) in args.iter().enumerate() {
        if arg.contains('\0') {
            return Err(ProcessError::broker(
                "BROKER_INVALID_ARG",
                format!("args[{}] must be a string without null bytes", i),
            ));
        }
    }
    if options.timeout_ms == 0 {
        return Err(ProcessError::broker(
            "BROKER_INVALID_TIMEOUT",
            "timeoutMs must be a positive integer",
        ));
    }
    if options.max_output_bytes == 0 {
        return Err(ProcessError::broker(
            "BROKER_INVALID_MAX_OUTPUT",
            "maxOutputBytes must be a positive integer",
        ));
    }
    for (k, v) in &options.env {
        if k.is_empty() || k.contains('=') || k.contains('\0') || v.contains('\0') {
            return Err(ProcessError::broker(
                "BROKER_INVALID_ENV_KEY",
                format!("Invalid environment variable: {}", k),
            ));
        }
    }

    let real_cwd = validate_broker_cwd(&options.cwd, &options.allowed_root)?;

    let mut env = BTreeMap::new();
    for key in ["PATH", "HOME", "TMPDIR", "LANG"] {
        if let Ok(val) = std::env::var(key) {
            if !val.is_empty() {
                env.insert(key.to_string(), val);
            }
        }
    }
    env.insert("CI".to_string(), "true".to_string());
    env.insert("NO_COLOR".to_string(), "1".to_string());
    for (k, v) in &options.env {
        env.insert(k.clone(), v.clone());
    }

    let started = Instant::now();
    let res = spawn_group(SpawnGroupOptions {
        executable: PathBuf::from(executable),
        args: args.to_vec(),
        cwd: real_cwd,
        env,
        stdin_data: options.stdin.clone(),
        timeout_ms: options.timeout_ms,
        kill_grace_ms: 100,
        termination_confirm_ms: 500,
        pipe_drain_timeout_ms: 100,
        output_limit: options.max_output_bytes,
        on_chunk: None,
        cancel_flag: None,
    });

    if res.termination == "SPAWN_ERROR" {
        return Err(ProcessError::broker("BROKER_SPAWN_FAILED", res.stderr));
    }
    if res.output_overflow {
        return Err(ProcessError::broker(
            "BROKER_OUTPUT_LIMIT",
            format!("Output exceeded {} bytes", options.max_output_bytes),
        ));
    }
    if res.timed_out {
        return Err(ProcessError::broker(
            "BROKER_TIMEOUT",
            format!("Command timed out after {}ms", options.timeout_ms),
        ));
    }

    Ok(BrokerResult {
        exit_code: res.code.unwrap_or(-1),
        signal: res.signal,
        stdout: res.stdout,
        stderr: res.stderr,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

/// Build a set of active PIDs helper for process management.
pub type ActivePidSet = Arc<Mutex<HashSet<u32>>>;

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::process::CommandExt;
    use tempfile::TempDir;

    fn is_pid_alive(pid: u32) -> bool {
        if pid == 0 {
            return false;
        }
        let rc = unsafe { libc::kill(pid as i32, 0) };
        if rc == 0 {
            return true;
        }
        std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }

    #[test]
    fn spawns_in_own_process_group_setpgid() {
        let tmp = TempDir::new().unwrap();
        let parent_pgid = unsafe { libc::getpgrp() } as u32;

        let res = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), "ps -o pgid= -p $$".to_string()],
            cwd: tmp.path().to_path_buf(),
            env: base_env(&BTreeMap::new()),
            ..Default::default()
        });

        assert!(res.ok, "spawn_group failed: {:?}", res);
        let child_pid = res.pid.expect("child pid recorded");
        let reported_pgid: u32 = res.stdout.trim().parse().expect("pgid in stdout");
        assert_eq!(
            reported_pgid, child_pid,
            "child must lead its own process group (setpgid)"
        );
        assert_ne!(
            reported_pgid, parent_pgid,
            "child process group must differ from parent process group"
        );
        assert_eq!(res.termination, "CLEAN");
    }

    #[test]
    fn enforces_strict_timeout_and_confirms_group_death() {
        let tmp = TempDir::new().unwrap();
        let child_pid_file = tmp.path().join("subsleep.pid");
        let script = format!(
            "sleep 30 & echo $! > \"{}\"; wait",
            child_pid_file.display()
        );

        let res = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), script],
            cwd: tmp.path().to_path_buf(),
            env: base_env(&BTreeMap::new()),
            timeout_ms: 150,
            kill_grace_ms: 100,
            termination_confirm_ms: 500,
            ..Default::default()
        });

        assert!(!res.ok);
        assert!(res.timed_out);
        assert!(!res.cancelled);
        assert_eq!(res.termination, "CONFIRMED");
        assert!(res.duration_ms >= 140 && res.duration_ms < 2_500);

        let leader_pid = res.pid.unwrap();
        assert!(!is_process_group_alive(leader_pid));

        let grandchild_pid: u32 = fs::read_to_string(&child_pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(!is_pid_alive(grandchild_pid));
    }

    #[test]
    fn cascades_sigterm_grace_then_sigkill_with_group_death_confirmation() {
        let tmp = TempDir::new().unwrap();

        // Case 1: Process traps SIGTERM and exits within the grace window, while a background child is also cleaned up.
        let bg_pid_file = tmp.path().join("bg1.pid");
        let script_graceful = format!(
            "trap 'echo term_caught; exit 0' TERM; sleep 30 & echo $! > \"{}\"; wait",
            bg_pid_file.display()
        );
        let res_graceful = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), script_graceful],
            cwd: tmp.path().to_path_buf(),
            env: base_env(&BTreeMap::new()),
            timeout_ms: 120,
            kill_grace_ms: 400,
            termination_confirm_ms: 500,
            ..Default::default()
        });
        assert!(!res_graceful.ok);
        assert!(res_graceful.timed_out);
        assert_eq!(res_graceful.termination, "CONFIRMED");
        assert!(!is_process_group_alive(res_graceful.pid.unwrap()));
        if let Ok(raw) = fs::read_to_string(&bg_pid_file) {
            if let Ok(bg_pid) = raw.trim().parse::<u32>() {
                assert!(!is_pid_alive(bg_pid));
            }
        }

        // Case 2: Process ignores SIGTERM (`trap '' TERM`) so it survives the grace period and is killed by SIGKILL.
        let bg_pid_file2 = tmp.path().join("bg2.pid");
        let script_stubborn = format!(
            "trap '' TERM; (trap '' TERM; sleep 30) & echo $! > \"{}\"; while :; do sleep 1; done",
            bg_pid_file2.display()
        );
        let res_stubborn = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), script_stubborn],
            cwd: tmp.path().to_path_buf(),
            env: base_env(&BTreeMap::new()),
            timeout_ms: 120,
            kill_grace_ms: 150,
            termination_confirm_ms: 600,
            ..Default::default()
        });
        assert!(!res_stubborn.ok);
        assert!(res_stubborn.timed_out);
        assert_eq!(res_stubborn.signal.as_deref(), Some("SIGKILL"));
        assert_eq!(res_stubborn.termination, "CONFIRMED");
        assert!(
            res_stubborn.duration_ms >= 250,
            "must wait timeout + grace before SIGKILL"
        );
        let leader2 = res_stubborn.pid.unwrap();
        assert!(!is_process_group_alive(leader2));
        let bg_pid2: u32 = fs::read_to_string(&bg_pid_file2)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(!is_pid_alive(bg_pid2));
    }

    #[test]
    fn detects_and_kills_leaked_descendants_when_leader_exits_early() {
        let tmp = TempDir::new().unwrap();

        // Direct test of detect_leaked_descendants on a live process group:
        let mut child = Command::new("/bin/sh")
            .args(["-c", "sleep 30"])
            .current_dir(tmp.path())
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        thread::sleep(Duration::from_millis(50));
        let detected = detect_leaked_descendants(pid, Some(tmp.path()));
        assert!(
            detected.contains(&pid),
            "detect_leaked_descendants should find process in group {pid}: got {detected:?}"
        );
        signal_process_group(pid, libc::SIGKILL);
        let _ = child.wait();

        // End-to-end test via spawn_group: leader spawns background sleep and exits 0 immediately.
        let leaked_pid_file = tmp.path().join("leaked.pid");
        let script = format!(
            "sleep 30 >/dev/null 2>&1 & echo $! > \"{}\"; exit 0",
            leaked_pid_file.display()
        );
        let res = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), script],
            cwd: tmp.path().to_path_buf(),
            env: base_env(&BTreeMap::new()),
            timeout_ms: 5_000,
            kill_grace_ms: 100,
            termination_confirm_ms: 600,
            pipe_drain_timeout_ms: 100,
            ..Default::default()
        });

        // Because a leaked descendant was left behind, termination goes through the kill+confirm path.
        assert_eq!(res.termination, "CONFIRMED");
        let leaked_pid: u32 = fs::read_to_string(&leaked_pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(leaked_pid > 0);
        assert!(
            !is_pid_alive(leaked_pid),
            "leaked background sleep must be killed and confirmed dead"
        );
        assert!(detect_leaked_descendants(res.pid.unwrap(), Some(tmp.path())).is_empty());
    }

    #[test]
    fn minimal_env_does_not_inherit_arbitrary_variables() {
        let tmp = TempDir::new().unwrap();
        let mut source = BTreeMap::new();
        source.insert("PATH".to_string(), "/usr/bin:/bin".to_string());
        source.insert("HOME".to_string(), tmp.path().to_string_lossy().to_string());
        source.insert(
            "TMPDIR".to_string(),
            tmp.path().to_string_lossy().to_string(),
        );
        source.insert("LANG".to_string(), "C".to_string());
        source.insert(
            "ARBITRARY_SECRET_VAR".to_string(),
            "should-never-leak".to_string(),
        );
        source.insert("OPENAI_API_KEY".to_string(), "sk-secret-key".to_string());
        source.insert("ANTHROPIC_API_KEY".to_string(), "sk-ant-secret".to_string());

        let mut overrides = BTreeMap::new();
        overrides.insert("CUSTOM_ALLOWED".to_string(), Some("ok-val".to_string()));
        let env = minimal_env(&overrides, Some(&source));

        assert!(!env.contains_key("ARBITRARY_SECRET_VAR"));
        assert!(!env.contains_key("OPENAI_API_KEY"));
        assert!(!env.contains_key("ANTHROPIC_API_KEY"));
        assert_eq!(env.get("CI").map(String::as_str), Some("1"));
        assert_eq!(
            env.get("GIT_TERMINAL_PROMPT").map(String::as_str),
            Some("0")
        );
        assert_eq!(
            env.get("CUSTOM_ALLOWED").map(String::as_str),
            Some("ok-val")
        );

        let sandbox_env = test_sandbox_env(Some(&source), tmp.path());
        assert!(!sandbox_env.contains_key("ARBITRARY_SECRET_VAR"));
        assert!(!sandbox_env.contains_key("OPENAI_API_KEY"));

        // Verify actual child process environment via `sh -c env`
        std::env::set_var("FIBER_TEST_SECRET_HOST_VAR", "host-secret-value-999");
        let clean_env = minimal_env(&BTreeMap::new(), Some(&source));
        let res = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), "/usr/bin/env".to_string()],
            cwd: tmp.path().to_path_buf(),
            env: clean_env,
            ..Default::default()
        });
        std::env::remove_var("FIBER_TEST_SECRET_HOST_VAR");

        assert!(res.ok);
        assert!(!res.stdout.contains("FIBER_TEST_SECRET_HOST_VAR"));
        assert!(!res.stdout.contains("ARBITRARY_SECRET_VAR"));
        assert!(!res.stdout.contains("OPENAI_API_KEY"));
        assert!(res.stdout.contains("GIT_TERMINAL_PROMPT=0"));
    }

    #[test]
    fn enforces_bounded_output_byte_limit() {
        let (within, ovf1) = bounded_output(b"hello world", 32);
        assert_eq!(within, "hello world");
        assert!(!ovf1);

        let (clipped, ovf2) = bounded_output(b"0123456789abcdef", 10);
        assert_eq!(clipped, "0123456789");
        assert!(ovf2);

        let tmp = TempDir::new().unwrap();
        let res = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), "printf '%0200d' 0".to_string()],
            cwd: tmp.path().to_path_buf(),
            env: base_env(&BTreeMap::new()),
            output_limit: 64,
            ..Default::default()
        });

        assert!(res.output_overflow);
        assert_eq!(res.stdout.len(), 64);

        let broker_err = run_command(
            "/bin/sh",
            &["-c".to_string(), "printf '%0200d' 0".to_string()],
            &BrokerOptions {
                cwd: tmp.path().to_path_buf(),
                allowed_root: tmp.path().to_path_buf(),
                env: BTreeMap::new(),
                timeout_ms: 5_000,
                max_output_bytes: 64,
                stdin: None,
            },
        )
        .unwrap_err();
        assert_eq!(broker_err.code(), "BROKER_OUTPUT_LIMIT");
    }

    #[test]
    fn cancel_flag_stops_group_and_confirms_death() {
        let tmp = TempDir::new().unwrap();
        let pid_file = tmp.path().join("cancel_child.pid");
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_clone = Arc::clone(&cancel_flag);

        thread::spawn(move || {
            thread::sleep(Duration::from_millis(120));
            cancel_clone.store(true, Ordering::SeqCst);
        });

        let script = format!("sleep 30 & echo $! > \"{}\"; wait", pid_file.display());
        let res = spawn_group(SpawnGroupOptions {
            executable: PathBuf::from("/bin/sh"),
            args: vec!["-c".to_string(), script],
            cwd: tmp.path().to_path_buf(),
            env: base_env(&BTreeMap::new()),
            timeout_ms: 10_000,
            kill_grace_ms: 100,
            termination_confirm_ms: 500,
            cancel_flag: Some(cancel_flag),
            ..Default::default()
        });

        assert!(!res.ok);
        assert!(res.cancelled);
        assert!(!res.timed_out);
        assert_eq!(res.termination, "CONFIRMED");
        let child_pid: u32 = fs::read_to_string(&pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(!is_pid_alive(child_pid));
    }
}
