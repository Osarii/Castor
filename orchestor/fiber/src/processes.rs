use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;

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
    let home = std::env::var("HOME").unwrap_or_default();
    let path = std::env::var("PATH").unwrap_or_else(|_| {
        "/opt/local/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin".to_string()
    });
    let tmpdir = std::env::var("TMPDIR").unwrap_or_else(|_| "/tmp".to_string());
    let lang = std::env::var("LANG").unwrap_or_else(|_| "en_US.UTF-8".to_string());
    let user = std::env::var("USER").unwrap_or_default();
    let logname = std::env::var("LOGNAME").unwrap_or_else(|_| user.clone());
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());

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
    let path = get_var("PATH").unwrap_or_else(|| "/usr/bin:/bin:/usr/sbin:/sbin".to_string());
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
    env.insert("GIT_CONFIG_GLOBAL".to_string(), "/dev/null".to_string());
    env.insert("NPM_CONFIG_USERCONFIG".to_string(), "/dev/null".to_string());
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
    let pgid = -(pid as i32);
    let rc = unsafe { libc::kill(pgid, 0) };
    if rc == 0 {
        return true;
    }
    let err = std::io::Error::last_os_error();
    err.raw_os_error() == Some(libc::EPERM)
}

/// Send signal to process group `-pid`, falling back to `pid`.
pub fn signal_process_group(pid: u32, sig: i32) {
    if pid == 0 {
        return;
    }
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

/// Detect leaked descendant PIDs belonging to process group `pid` or mentioning `cwd`.
pub fn leaked_descendants(pid: u32, cwd: Option<&Path>) -> Vec<u32> {
    if pid == 0 {
        return Vec::new();
    }
    let output = Command::new("/bin/ps")
        .args(["-axo", "pid=,pgid=,command="])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();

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
        let Some(pg_str) = parts.next() else { continue };
        let Ok(row_pid) = p_str.parse::<u32>() else {
            continue;
        };
        let Ok(row_pgid) = pg_str.parse::<u32>() else {
            continue;
        };
        if row_pid == self_pid {
            continue;
        }
        let cmd_rest: String = parts.collect::<Vec<_>>().join(" ");
        let in_group = row_pgid == pid;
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

pub fn kill_pids(pids: &[u32], sig: i32) {
    for &p in pids {
        if p > 0 {
            unsafe {
                libc::kill(p as i32, sig);
            }
        }
    }
}

pub fn signal_name(sig: i32) -> String {
    match sig {
        libc::SIGTERM => "SIGTERM".to_string(),
        libc::SIGKILL => "SIGKILL".to_string(),
        libc::SIGINT => "SIGINT".to_string(),
        libc::SIGHUP => "SIGHUP".to_string(),
        libc::SIGABRT => "SIGABRT".to_string(),
        libc::SIGALRM => "SIGALRM".to_string(),
        libc::SIGPIPE => "SIGPIPE".to_string(),
        other => format!("SIG{}", other),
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
                        let mut guard = buffer_clone.lock().unwrap();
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
        .process_group(0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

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
                    signal_process_group(pid, libc::SIGTERM);
                    kill_sent_at = Some(Instant::now());
                }
            }
        }

        if !killed && started_instant.elapsed() >= timeout_dur {
            timed_out = true;
            killed = true;
            signal_process_group(pid, libc::SIGTERM);
            kill_sent_at = Some(Instant::now());
        }

        if killed && !sigkill_sent {
            if let Some(sent_at) = kill_sent_at {
                if sent_at.elapsed() >= grace_dur {
                    sigkill_sent = true;
                    signal_process_group(pid, libc::SIGKILL);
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
        signal_process_group(pid, libc::SIGTERM);
        let grace_deadline = Instant::now() + grace_dur;
        while Instant::now() < grace_deadline && is_process_group_alive(pid) {
            thread::sleep(Duration::from_millis(20));
        }
        if is_process_group_alive(pid) {
            signal_process_group(pid, libc::SIGKILL);
        }
        if !leaked.is_empty() {
            kill_pids(&leaked, libc::SIGKILL);
        }

        let confirm_deadline =
            Instant::now() + Duration::from_millis(options.termination_confirm_ms);
        while Instant::now() < confirm_deadline {
            leaked = leaked_descendants(pid, Some(&options.cwd));
            if !is_process_group_alive(pid) && leaked.is_empty() {
                break;
            }
            signal_process_group(pid, libc::SIGKILL);
            if !leaked.is_empty() {
                kill_pids(&leaked, libc::SIGKILL);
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
    let signal = exit_status.and_then(|s| s.signal()).map(signal_name);

    let stdout_bytes = stdout_buf.lock().unwrap().clone();
    let stderr_bytes = stderr_buf.lock().unwrap().clone();
    let stdout = String::from_utf8_lossy(&stdout_bytes).into_owned();
    let stderr = String::from_utf8_lossy(&stderr_bytes).into_owned();
    let output_overflow = overflow_flag.load(Ordering::SeqCst);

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
        if rl.ino() == root_meta.ino()
            && cl.ino() != cwd_meta.ino()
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
