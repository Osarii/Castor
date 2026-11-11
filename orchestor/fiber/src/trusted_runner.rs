use crate::processes::{
    is_process_group_alive, minimal_env, signal_name, signal_process_group, validate_worktree_cwd,
    ProcessError,
};
use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::platform::{configure_process_group, exit_signal, KILL_SIGNAL, TERM_SIGNAL};

pub const DEFAULT_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_GRACE_MS: u64 = 200;
pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct TrustedRunnerOptions {
    pub allowed_root: PathBuf,
    pub timeout_ms: u64,
    pub grace_ms: u64,
    pub max_output_bytes: usize,
    pub env: BTreeMap<String, Option<String>>,
    pub base_env: Option<BTreeMap<String, String>>,
}

impl TrustedRunnerOptions {
    pub fn new(allowed_root: impl Into<PathBuf>) -> Self {
        Self {
            allowed_root: allowed_root.into(),
            timeout_ms: DEFAULT_TIMEOUT_MS,
            grace_ms: DEFAULT_GRACE_MS,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            env: BTreeMap::new(),
            base_env: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TrustedTaskSpec {
    pub id: String,
    pub command: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, Option<String>>,
    pub timeout_ms: Option<u64>,
    pub max_output_bytes: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct TrustedDispatchRequest {
    pub task: TrustedTaskSpec,
    pub execution_id: String,
    pub attempt: u32,
    pub cancel_flag: Option<Arc<AtomicBool>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedDispatchResult {
    pub ok: bool,
    pub status: String,
    pub exit_code: Option<i32>,
    pub signal: Option<String>,
    pub timed_out: bool,
    pub aborted: bool,
    pub output_overflow: bool,
    pub process_group_terminated: bool,
    pub stdout: String,
    pub stderr: String,
    pub reason: String,
}

#[derive(Clone)]
pub struct TrustedRunnerDispatcher {
    allowed_root: PathBuf,
    timeout_ms: u64,
    grace_ms: u64,
    max_output_bytes: usize,
    env: BTreeMap<String, Option<String>>,
    base_env: Option<BTreeMap<String, String>>,
    active: Arc<Mutex<HashSet<u32>>>,
}

impl TrustedRunnerDispatcher {
    pub fn new(options: TrustedRunnerOptions) -> Result<Self, ProcessError> {
        if options.allowed_root.as_os_str().is_empty() {
            return Err(ProcessError::InvalidCwd(
                "TrustedRunnerDispatcher requires an allowedRoot path".to_string(),
            ));
        }
        Ok(Self {
            allowed_root: options.allowed_root,
            timeout_ms: options.timeout_ms,
            grace_ms: options.grace_ms,
            max_output_bytes: options.max_output_bytes,
            env: options.env,
            base_env: options.base_env,
            active: Arc::new(Mutex::new(HashSet::new())),
        })
    }

    pub fn active_pids(&self) -> Vec<u32> {
        let guard = self.active.lock().unwrap();
        guard.iter().copied().collect()
    }

    fn wait_for_group_dead(&self, pid: u32) -> bool {
        let deadline = Instant::now() + Duration::from_millis(self.grace_ms.saturating_mul(4));
        while Instant::now() < deadline {
            if !is_process_group_alive(pid) {
                return true;
            }
            thread::sleep(Duration::from_millis(15));
        }
        !is_process_group_alive(pid)
    }

    pub fn kill_all(&self) {
        let pids = self.active_pids();
        for pid in pids {
            signal_process_group(pid, TERM_SIGNAL);
        }
        let deadline = Instant::now() + Duration::from_millis(self.grace_ms);
        while Instant::now() < deadline {
            if self
                .active_pids()
                .into_iter()
                .all(|p| !is_process_group_alive(p))
            {
                break;
            }
            thread::sleep(Duration::from_millis(15));
        }
        for pid in self.active_pids() {
            if is_process_group_alive(pid) {
                signal_process_group(pid, KILL_SIGNAL);
            }
            let _ = self.wait_for_group_dead(pid);
            self.active.lock().unwrap().remove(&pid);
        }
    }

    pub fn dispatch(
        &self,
        request: TrustedDispatchRequest,
    ) -> Result<TrustedDispatchResult, ProcessError> {
        let task = &request.task;
        if task.command.trim().is_empty() {
            return Err(ProcessError::InvalidCwd(format!(
                "Task \"{}\" requires a non-empty command string",
                task.id
            )));
        }

        let cwd = validate_worktree_cwd(&task.cwd, &self.allowed_root)?;
        let timeout_ms = task.timeout_ms.unwrap_or(self.timeout_ms);
        let max_output_bytes = task.max_output_bytes.unwrap_or(self.max_output_bytes);

        let mut merged_overrides = self.env.clone();
        for (k, v) in &task.env {
            merged_overrides.insert(k.clone(), v.clone());
        }
        let env = minimal_env(&merged_overrides, self.base_env.as_ref());

        let mut cmd = Command::new(&task.command);
        cmd.args(&task.args)
            .current_dir(&cwd)
            .env_clear()
            .envs(&env)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        configure_process_group(&mut cmd);

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(err) => {
                return Ok(TrustedDispatchResult {
                    ok: false,
                    status: "FAILED".to_string(),
                    exit_code: None,
                    signal: None,
                    timed_out: false,
                    aborted: false,
                    output_overflow: false,
                    process_group_terminated: true,
                    stdout: String::new(),
                    stderr: err.to_string(),
                    reason: "SPAWN_ERROR".to_string(),
                });
            }
        };

        let pid = child.id();
        self.active.lock().unwrap().insert(pid);

        let overflow_flag = Arc::new(AtomicBool::new(false));
        let stdout_buf = Arc::new(Mutex::new(Vec::<u8>::new()));
        let stderr_buf = Arc::new(Mutex::new(Vec::<u8>::new()));
        let (pipes_tx, pipes_rx) = mpsc::channel();

        let stdout_pipe = child.stdout.take().expect("stdout piped");
        let stderr_pipe = child.stderr.take().expect("stderr piped");

        {
            let buf = Arc::clone(&stdout_buf);
            let ovf = Arc::clone(&overflow_flag);
            let tx = pipes_tx.clone();
            thread::spawn(move || {
                let mut reader = stdout_pipe;
                let mut chunk = [0u8; 4096];
                loop {
                    match reader.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => {
                            let mut guard = buf.lock().unwrap();
                            if guard.len() + n > max_output_bytes {
                                let remaining = max_output_bytes.saturating_sub(guard.len());
                                if remaining > 0 {
                                    guard.extend_from_slice(&chunk[..remaining]);
                                }
                                ovf.store(true, Ordering::SeqCst);
                                break;
                            } else {
                                guard.extend_from_slice(&chunk[..n]);
                            }
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                let _ = tx.send(());
            });
        }

        {
            let buf = Arc::clone(&stderr_buf);
            let ovf = Arc::clone(&overflow_flag);
            let tx = pipes_tx;
            thread::spawn(move || {
                let mut reader = stderr_pipe;
                let mut chunk = [0u8; 4096];
                loop {
                    match reader.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => {
                            let mut guard = buf.lock().unwrap();
                            if guard.len() + n > max_output_bytes {
                                let remaining = max_output_bytes.saturating_sub(guard.len());
                                if remaining > 0 {
                                    guard.extend_from_slice(&chunk[..remaining]);
                                }
                                ovf.store(true, Ordering::SeqCst);
                                break;
                            } else {
                                guard.extend_from_slice(&chunk[..n]);
                            }
                        }
                        Err(ref e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                let _ = tx.send(());
            });
        }

        let started = Instant::now();
        let timeout_dur = Duration::from_millis(timeout_ms);
        let grace_dur = Duration::from_millis(self.grace_ms);

        let mut timed_out = false;
        let mut aborted = false;
        let mut output_overflow = false;
        let mut kill_initiated_at: Option<Instant> = None;
        let mut sigkill_sent = false;

        let exit_status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => {}
                Err(_) => break None,
            }

            if kill_initiated_at.is_none() {
                if let Some(cancel) = &request.cancel_flag {
                    if cancel.load(Ordering::SeqCst) {
                        aborted = true;
                        signal_process_group(pid, TERM_SIGNAL);
                        kill_initiated_at = Some(Instant::now());
                    }
                }
            }

            if kill_initiated_at.is_none() && overflow_flag.load(Ordering::SeqCst) {
                output_overflow = true;
                signal_process_group(pid, TERM_SIGNAL);
                kill_initiated_at = Some(Instant::now());
            }

            if kill_initiated_at.is_none() && started.elapsed() >= timeout_dur {
                timed_out = true;
                signal_process_group(pid, TERM_SIGNAL);
                kill_initiated_at = Some(Instant::now());
            }

            if let Some(sent_at) = kill_initiated_at {
                if !sigkill_sent && sent_at.elapsed() >= grace_dur {
                    sigkill_sent = true;
                    if is_process_group_alive(pid) {
                        signal_process_group(pid, KILL_SIGNAL);
                    }
                }
            }

            thread::sleep(Duration::from_millis(10));
        };

        // Check overflow flag once more after leader exit
        if overflow_flag.load(Ordering::SeqCst) {
            output_overflow = true;
        }

        // Wait for the entire process group to die, killing any background grandchildren
        // that survived the leader exit so they cannot hold stdio pipes or stay alive.
        if is_process_group_alive(pid) {
            signal_process_group(pid, TERM_SIGNAL);
            let grace_deadline = Instant::now() + grace_dur;
            while Instant::now() < grace_deadline && is_process_group_alive(pid) {
                thread::sleep(Duration::from_millis(15));
            }
            if is_process_group_alive(pid) {
                signal_process_group(pid, KILL_SIGNAL);
            }
        }

        let group_dead = self.wait_for_group_dead(pid);

        // Drain pipes briefly now that the group is dead
        let drain_deadline = Instant::now() + Duration::from_millis(100);
        let mut pipes_closed = 0;
        while pipes_closed < 2 && Instant::now() < drain_deadline {
            match pipes_rx.recv_timeout(Duration::from_millis(15)) {
                Ok(()) => pipes_closed += 1,
                Err(_) => break,
            }
        }

        self.active.lock().unwrap().remove(&pid);

        if overflow_flag.load(Ordering::SeqCst) {
            output_overflow = true;
        }

        let code = exit_status.and_then(|s| s.code());
        let signal = exit_status.and_then(exit_signal).map(signal_name);
        let group_alive = !group_dead;

        let reason = if aborted {
            "CANCELLED"
        } else if timed_out {
            "TIMEOUT"
        } else if output_overflow {
            "OUTPUT_OVERFLOW"
        } else if code == Some(0) {
            "OK"
        } else {
            "NON_ZERO_EXIT"
        };

        let ok = reason == "OK" && !group_alive;
        let stdout = String::from_utf8_lossy(&stdout_buf.lock().unwrap()).into_owned();
        let stderr = String::from_utf8_lossy(&stderr_buf.lock().unwrap()).into_owned();

        Ok(TrustedDispatchResult {
            ok,
            status: if ok {
                "COMPLETED".to_string()
            } else {
                "FAILED".to_string()
            },
            exit_code: code,
            signal,
            timed_out,
            aborted,
            output_overflow,
            process_group_terminated: !group_alive,
            stdout,
            stderr,
            reason: reason.to_string(),
        })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::processes::{run_command, BrokerOptions, BROKER_MAX_OUTPUT_BYTES};
    use std::fs;
    use tempfile::TempDir;

    fn is_pid_alive(pid: u32) -> bool {
        let rc = unsafe { libc::kill(pid as i32, 0) };
        if rc == 0 {
            return true;
        }
        std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }

    #[test]
    fn runs_a_bounded_command_inside_allowed_worktree() {
        let root = TempDir::new().unwrap();
        let worktree = root.path().join("wt-1");
        fs::create_dir_all(&worktree).unwrap();

        let runner = TrustedRunnerDispatcher::new(TrustedRunnerOptions::new(root.path())).unwrap();
        let result = runner
            .dispatch(TrustedDispatchRequest {
                task: TrustedTaskSpec {
                    id: "t1".to_string(),
                    command: "/bin/sh".to_string(),
                    args: vec!["-c".to_string(), "printf hello".to_string()],
                    cwd: worktree,
                    env: BTreeMap::new(),
                    timeout_ms: None,
                    max_output_bytes: None,
                },
                execution_id: "exec-1".to_string(),
                attempt: 1,
                cancel_flag: None,
            })
            .unwrap();

        assert!(result.ok);
        assert_eq!(result.status, "COMPLETED");
        assert_eq!(result.exit_code, Some(0));
        assert_eq!(result.stdout, "hello");
        assert!(result.process_group_terminated);
        assert_eq!(runner.active_pids().len(), 0);
    }

    #[test]
    fn rejects_cwd_outside_allowed_root() {
        let root = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();

        let runner = TrustedRunnerDispatcher::new(TrustedRunnerOptions::new(root.path())).unwrap();
        let err = runner
            .dispatch(TrustedDispatchRequest {
                task: TrustedTaskSpec {
                    id: "t1".to_string(),
                    command: "/bin/sh".to_string(),
                    args: vec!["-c".to_string(), "true".to_string()],
                    cwd: outside.path().to_path_buf(),
                    env: BTreeMap::new(),
                    timeout_ms: None,
                    max_output_bytes: None,
                },
                execution_id: "exec-1".to_string(),
                attempt: 1,
                cancel_flag: None,
            })
            .unwrap_err();

        assert!(err.to_string().contains("outside allowed root"));
    }

    #[test]
    fn strips_sensitive_host_env_variables_from_child_process() {
        let root = TempDir::new().unwrap();
        let mut fake_host_env = BTreeMap::new();
        fake_host_env.insert(
            "PATH".to_string(),
            std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".to_string()),
        );
        fake_host_env.insert(
            "HOME".to_string(),
            root.path().to_string_lossy().to_string(),
        );
        fake_host_env.insert(
            "ANTHROPIC_API_KEY".to_string(),
            "sk-secret-leak".to_string(),
        );
        fake_host_env.insert("OPENAI_API_KEY".to_string(), "sk-openai-leak".to_string());
        fake_host_env.insert("AWS_SECRET_ACCESS_KEY".to_string(), "aws-leak".to_string());

        let mut opts = TrustedRunnerOptions::new(root.path());
        opts.base_env = Some(fake_host_env);
        let runner = TrustedRunnerDispatcher::new(opts).unwrap();

        let result = runner
            .dispatch(TrustedDispatchRequest {
                task: TrustedTaskSpec {
                    id: "t1".to_string(),
                    command: "/usr/bin/env".to_string(),
                    args: vec![],
                    cwd: root.path().to_path_buf(),
                    env: BTreeMap::new(),
                    timeout_ms: None,
                    max_output_bytes: None,
                },
                execution_id: "exec-1".to_string(),
                attempt: 1,
                cancel_flag: None,
            })
            .unwrap();

        assert!(result.ok);
        assert!(!result.stdout.contains("ANTHROPIC_API_KEY"));
        assert!(!result.stdout.contains("OPENAI_API_KEY"));
        assert!(!result.stdout.contains("AWS_SECRET_ACCESS_KEY"));
        assert!(result.stdout.contains("GIT_TERMINAL_PROMPT=0"));
    }

    #[test]
    fn kills_the_entire_process_group_on_timeout_including_grandchildren() {
        let root = TempDir::new().unwrap();
        let pid_file = root.path().join("grandchild.pid");

        let mut opts = TrustedRunnerOptions::new(root.path());
        opts.timeout_ms = 250;
        opts.grace_ms = 100;
        let runner = TrustedRunnerDispatcher::new(opts).unwrap();

        let script = format!("sleep 30 & echo $! > \"{}\"; wait", pid_file.display());

        let result = runner
            .dispatch(TrustedDispatchRequest {
                task: TrustedTaskSpec {
                    id: "t-timeout".to_string(),
                    command: "/bin/sh".to_string(),
                    args: vec!["-c".to_string(), script],
                    cwd: root.path().to_path_buf(),
                    env: BTreeMap::new(),
                    timeout_ms: None,
                    max_output_bytes: None,
                },
                execution_id: "exec-timeout".to_string(),
                attempt: 1,
                cancel_flag: None,
            })
            .unwrap();

        assert!(!result.ok);
        assert!(result.timed_out);
        assert_eq!(result.reason, "TIMEOUT");
        assert!(result.process_group_terminated);

        let grandchild_pid: u32 = fs::read_to_string(&pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(grandchild_pid > 0);
        assert!(!is_pid_alive(grandchild_pid));
    }

    #[test]
    fn kills_process_group_when_aborted_via_cancel_flag() {
        let root = TempDir::new().unwrap();
        let pid_file = root.path().join("child.pid");

        let mut opts = TrustedRunnerOptions::new(root.path());
        opts.timeout_ms = 10_000;
        opts.grace_ms = 100;
        let runner = TrustedRunnerDispatcher::new(opts).unwrap();

        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_clone = Arc::clone(&cancel_flag);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            cancel_clone.store(true, Ordering::SeqCst);
        });

        let script = format!("sleep 30 & echo $! > \"{}\"; wait", pid_file.display());
        let result = runner
            .dispatch(TrustedDispatchRequest {
                task: TrustedTaskSpec {
                    id: "t-cancel".to_string(),
                    command: "/bin/sh".to_string(),
                    args: vec!["-c".to_string(), script],
                    cwd: root.path().to_path_buf(),
                    env: BTreeMap::new(),
                    timeout_ms: None,
                    max_output_bytes: None,
                },
                execution_id: "exec-cancel".to_string(),
                attempt: 1,
                cancel_flag: Some(cancel_flag),
            })
            .unwrap();

        assert!(!result.ok);
        assert!(result.aborted);
        assert_eq!(result.reason, "CANCELLED");
        assert!(result.process_group_terminated);

        let child_pid: u32 = fs::read_to_string(&pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(!is_pid_alive(child_pid));
    }

    #[test]
    fn enforces_bounded_stdout_and_terminates_runaway_output() {
        let root = TempDir::new().unwrap();
        let mut opts = TrustedRunnerOptions::new(root.path());
        opts.max_output_bytes = 1024;
        opts.grace_ms = 100;
        let runner = TrustedRunnerDispatcher::new(opts).unwrap();

        let result = runner
            .dispatch(TrustedDispatchRequest {
                task: TrustedTaskSpec {
                    id: "t-flood".to_string(),
                    command: "/bin/sh".to_string(),
                    args: vec![
                        "-c".to_string(),
                        "yes xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx".to_string(),
                    ],
                    cwd: root.path().to_path_buf(),
                    env: BTreeMap::new(),
                    timeout_ms: None,
                    max_output_bytes: None,
                },
                execution_id: "exec-flood".to_string(),
                attempt: 1,
                cancel_flag: None,
            })
            .unwrap();

        assert!(!result.ok);
        assert!(result.output_overflow);
        assert_eq!(result.reason, "OUTPUT_OVERFLOW");
        assert!(result.stdout.len() <= 1024);
        assert!(result.process_group_terminated);
    }

    #[test]
    fn broker_executes_command_and_refuses_cwd_outside_root_or_symlink() {
        let root = TempDir::new().unwrap();
        let outside = TempDir::new().unwrap();

        let res = run_command(
            "/bin/echo",
            &["hello-broker".to_string()],
            &BrokerOptions {
                cwd: root.path().to_path_buf(),
                allowed_root: root.path().to_path_buf(),
                env: BTreeMap::new(),
                timeout_ms: 5_000,
                max_output_bytes: BROKER_MAX_OUTPUT_BYTES,
                stdin: None,
            },
        )
        .unwrap();
        assert_eq!(res.exit_code, 0);
        assert_eq!(res.stdout.trim(), "hello-broker");

        let outside_err = run_command(
            "/bin/echo",
            &["nope".to_string()],
            &BrokerOptions {
                cwd: outside.path().to_path_buf(),
                allowed_root: root.path().to_path_buf(),
                env: BTreeMap::new(),
                timeout_ms: 5_000,
                max_output_bytes: BROKER_MAX_OUTPUT_BYTES,
                stdin: None,
            },
        )
        .unwrap_err();
        assert_eq!(outside_err.code(), "BROKER_CWD_OUTSIDE_ROOT");

        let symlink_path = root.path().join("escape-link");
        std::os::unix::fs::symlink(outside.path(), &symlink_path).unwrap();
        let sym_err = run_command(
            "/bin/echo",
            &["nope".to_string()],
            &BrokerOptions {
                cwd: symlink_path,
                allowed_root: root.path().to_path_buf(),
                env: BTreeMap::new(),
                timeout_ms: 5_000,
                max_output_bytes: BROKER_MAX_OUTPUT_BYTES,
                stdin: None,
            },
        )
        .unwrap_err();
        assert!(
            sym_err.code() == "BROKER_SYMLINK_CWD" || sym_err.code() == "BROKER_CWD_OUTSIDE_ROOT"
        );
    }
}
