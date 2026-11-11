use crate::contracts::sha256_hex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const SANDBOX_EXEC_BINARY: &str = "/usr/bin/sandbox-exec";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxProfile {
    pub backend: String,
    pub text: String,
    pub sha256: String,
}

impl SandboxProfile {
    pub fn new(backend: impl Into<String>, text: String) -> Self {
        let sha256 = sha256_hex(text.as_bytes());
        Self {
            backend: backend.into(),
            text,
            sha256,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgySandboxOptions {
    pub worktree_path: PathBuf,
    pub agy_state_root: Option<PathBuf>,
    pub home_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestSandboxOptions {
    pub worktree_path: PathBuf,
    pub tmp_dir: PathBuf,
    pub home_dir: Option<PathBuf>,
    pub cache_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeReadOnlySandboxOptions {
    pub repo_path: PathBuf,
    pub cwd: PathBuf,
    pub worktree_paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedSandboxCommand {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub profile: SandboxProfile,
}

/// Platform-independent trait for process sandboxing.
/// macOS uses `MacOsSeatbeltSandbox` (`/usr/bin/sandbox-exec`).
/// A Windows implementation (e.g., AppContainer / Job Objects + restricted tokens)
/// can implement this trait later without changing callers.
pub trait SandboxBackend: Send + Sync {
    fn backend_name(&self) -> &'static str;
    fn is_available(&self) -> bool;
    fn build_test_profile(&self, options: &TestSandboxOptions) -> SandboxProfile;
    fn build_agy_profile(&self, options: &AgySandboxOptions) -> SandboxProfile;
    fn build_claude_read_only_profile(
        &self,
        options: &ClaudeReadOnlySandboxOptions,
    ) -> SandboxProfile;
    fn wrap_command(
        &self,
        profile_path: &Path,
        profile: SandboxProfile,
        executable: &Path,
        args: &[String],
    ) -> WrappedSandboxCommand;
}

#[derive(Debug, Clone)]
pub struct MacOsSeatbeltSandbox {
    pub binary_path: PathBuf,
}

impl Default for MacOsSeatbeltSandbox {
    fn default() -> Self {
        Self {
            binary_path: PathBuf::from(SANDBOX_EXEC_BINARY),
        }
    }
}

impl MacOsSeatbeltSandbox {
    pub fn new(binary_path: impl Into<PathBuf>) -> Self {
        Self {
            binary_path: binary_path.into(),
        }
    }
}

impl SandboxBackend for MacOsSeatbeltSandbox {
    fn backend_name(&self) -> &'static str {
        "macos-seatbelt"
    }

    fn is_available(&self) -> bool {
        self.binary_path.is_file()
    }

    fn build_test_profile(&self, options: &TestSandboxOptions) -> SandboxProfile {
        let text = build_test_sandbox_profile(options);
        SandboxProfile::new(self.backend_name(), text)
    }

    fn build_agy_profile(&self, options: &AgySandboxOptions) -> SandboxProfile {
        let text = build_agy_sandbox_profile(options);
        SandboxProfile::new(self.backend_name(), text)
    }

    fn build_claude_read_only_profile(
        &self,
        options: &ClaudeReadOnlySandboxOptions,
    ) -> SandboxProfile {
        let text = build_claude_read_only_profile(options);
        SandboxProfile::new(self.backend_name(), text)
    }

    fn wrap_command(
        &self,
        profile_path: &Path,
        profile: SandboxProfile,
        executable: &Path,
        args: &[String],
    ) -> WrappedSandboxCommand {
        let mut wrapped_args = vec![
            "-f".to_string(),
            profile_path.to_string_lossy().to_string(),
            executable.to_string_lossy().to_string(),
        ];
        wrapped_args.extend(args.iter().cloned());
        WrappedSandboxCommand {
            executable: self.binary_path.clone(),
            args: wrapped_args,
            profile,
        }
    }
}

pub fn escape_seatbelt_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn realpath_or_resolve(p: &Path) -> PathBuf {
    fs::canonicalize(p).unwrap_or_else(|_| {
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(p)
        }
    })
}

/// Build macOS `sandbox-exec` profile for Agy invocations (`server/agy-provider.mjs`).
pub fn build_agy_sandbox_profile(options: &AgySandboxOptions) -> String {
    let wt = realpath_or_resolve(&options.worktree_path);
    let tmp = realpath_or_resolve(&wt.join(".tmp"));
    let home = options
        .home_dir
        .as_ref()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| realpath_or_resolve(p));
    let gemini = if let Some(state_root) = options
        .agy_state_root
        .as_ref()
        .filter(|p| !p.as_os_str().is_empty())
    {
        Some(realpath_or_resolve(state_root))
    } else {
        home.as_ref().map(|h| h.join(".gemini"))
    };

    let denied_write_subpaths = [wt.join(".git"), wt.join(".orchestor")];
    let denied_home_rels = [
        ".ssh",
        ".aws",
        ".gnupg",
        ".kube",
        ".docker",
        ".codex",
        ".claude",
        ".config/gh",
        ".npmrc",
        ".netrc",
        ".pypirc",
    ];

    let mut lines = vec![
        "(version 1)".to_string(),
        "(allow default)".to_string(),
        ";; Deny all file writes by default; only allow worktree, its temp dir, and devices."
            .to_string(),
        "(deny file-write*)".to_string(),
        "(allow file-write*".to_string(),
        "  (literal \"/dev/null\")".to_string(),
        "  (literal \"/dev/zero\")".to_string(),
        "  (literal \"/dev/random\")".to_string(),
        "  (literal \"/dev/urandom\")".to_string(),
        "  (literal \"/dev/tty\")".to_string(),
        "  (literal \"/dev/dtracehelper\")".to_string(),
        format!(
            "  (subpath \"{}\")",
            escape_seatbelt_string(&wt.to_string_lossy())
        ),
        format!(
            "  (subpath \"{}\")",
            escape_seatbelt_string(&tmp.to_string_lossy())
        ),
    ];

    if let Some(g) = &gemini {
        lines.push(format!(
            "  (subpath \"{}\")",
            escape_seatbelt_string(&g.to_string_lossy())
        ));
    }
    lines.push(")".to_string());

    for p in &denied_write_subpaths {
        lines.push(format!(
            "(deny file-write* (subpath \"{}\"))",
            escape_seatbelt_string(&p.to_string_lossy())
        ));
    }

    if let Some(h) = &home {
        for rel in &denied_home_rels {
            let p = h.join(rel);
            lines.push(format!(
                "(deny file-read* (subpath \"{}\"))",
                escape_seatbelt_string(&p.to_string_lossy())
            ));
        }
        let gitconfig = h.join(".gitconfig");
        lines.push(format!(
            "(deny file-write* (literal \"{}\"))",
            escape_seatbelt_string(&gitconfig.to_string_lossy())
        ));
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Build macOS `sandbox-exec` profile for isolated test execution (`server/agy-provider.mjs`).
pub fn build_test_sandbox_profile(options: &TestSandboxOptions) -> String {
    let wt = realpath_or_resolve(&options.worktree_path);
    let tmp = realpath_or_resolve(&options.tmp_dir);
    let home = options
        .home_dir
        .as_ref()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| realpath_or_resolve(p));
    let cache = options
        .cache_dir
        .as_ref()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| realpath_or_resolve(p));

    let denied_home_rels = [
        ".ssh",
        ".aws",
        ".gnupg",
        ".kube",
        ".docker",
        ".codex",
        ".claude",
        ".gemini",
        ".config/gh",
        ".npmrc",
        ".netrc",
        ".pypirc",
        ".gitconfig",
    ];

    let mut lines = vec![
        "(version 1)".to_string(),
        "(allow default)".to_string(),
        "(deny network*)".to_string(),
        "(deny file-write*)".to_string(),
        "(allow file-write*".to_string(),
        "  (literal \"/dev/null\")".to_string(),
        "  (literal \"/dev/zero\")".to_string(),
        "  (literal \"/dev/random\")".to_string(),
        "  (literal \"/dev/urandom\")".to_string(),
        "  (literal \"/dev/tty\")".to_string(),
        "  (literal \"/dev/dtracehelper\")".to_string(),
        format!(
            "  (subpath \"{}\")",
            escape_seatbelt_string(&tmp.to_string_lossy())
        ),
    ];

    if let Some(c) = &cache {
        lines.push(format!(
            "  (subpath \"{}\")",
            escape_seatbelt_string(&c.to_string_lossy())
        ));
    }
    lines.push(")".to_string());
    lines.push(format!(
        "(deny file-write* (subpath \"{}\"))",
        escape_seatbelt_string(&wt.to_string_lossy())
    ));

    if let Some(h) = &home {
        for rel in &denied_home_rels {
            let p = h.join(rel);
            lines.push(format!(
                "(deny file-read* (subpath \"{}\"))",
                escape_seatbelt_string(&p.to_string_lossy())
            ));
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// Build macOS `sandbox-exec` profile for Claude read-only supervisor/auditor invocations (`server/live-runner.mjs`).
pub fn build_claude_read_only_profile(options: &ClaudeReadOnlySandboxOptions) -> String {
    let repo_real = realpath_or_resolve(&options.repo_path);
    let cwd_real = realpath_or_resolve(&options.cwd);

    let mut lines = vec![
        "(version 1)".to_string(),
        "(allow default)".to_string(),
        format!(
            "(deny file-write* (subpath \"{}\"))",
            escape_seatbelt_string(&repo_real.to_string_lossy())
        ),
    ];

    if cwd_real != repo_real {
        lines.push(format!(
            "(deny file-write* (subpath \"{}\"))",
            escape_seatbelt_string(&cwd_real.to_string_lossy())
        ));
    }

    for wt in &options.worktree_paths {
        let wt_real = realpath_or_resolve(wt);
        lines.push(format!(
            "(deny file-write* (subpath \"{}\"))",
            escape_seatbelt_string(&wt_real.to_string_lossy())
        ));
    }

    let mut out = lines.join("\n");
    out.push('\n');
    out
}

/// User cache directory (`Library/Caches` on macOS, `.cache` otherwise).
pub fn user_cache_dir(home_dir: Option<&Path>) -> Option<PathBuf> {
    let home = home_dir.filter(|p| !p.as_os_str().is_empty())?;
    let real_home = realpath_or_resolve(home);
    let candidate = if cfg!(target_os = "macos") {
        real_home.join("Library").join("Caches")
    } else {
        real_home.join(".cache")
    };
    if candidate.exists() {
        Some(realpath_or_resolve(&candidate))
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialProbe {
    pub path: Option<PathBuf>,
    pub exists: bool,
}

/// Find an existing credential path under `home_dir` so the sandbox canary can prove
/// read denial against a real target.
pub fn credential_probe(home_dir: Option<&Path>) -> CredentialProbe {
    let Some(home) = home_dir.filter(|p| !p.as_os_str().is_empty()) else {
        return CredentialProbe {
            path: None,
            exists: false,
        };
    };
    let candidates = [
        ".ssh",
        ".aws",
        ".gnupg",
        ".kube",
        ".docker",
        ".codex",
        ".claude",
        ".gemini",
        ".config/gh",
        ".npmrc",
        ".netrc",
        ".pypirc",
        ".gitconfig",
    ];
    for rel in &candidates {
        let full = home.join(rel);
        if full.exists() {
            return CredentialProbe {
                path: Some(full),
                exists: true,
            };
        }
    }
    CredentialProbe {
        path: Some(home.join(".ssh")),
        exists: false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestCanaryExpectations {
    pub repo_write_denied: bool,
    pub network_denied: bool,
    pub credential_read_denied: bool,
    pub tmp_write_allowed: bool,
    pub cache_write_allowed: bool,
    pub credential_probe_exists: bool,
    pub credential_probe_path: Option<String>,
    pub cache_dir: Option<String>,
}

pub fn test_canary_expected(
    _candidate_path: &Path,
    _tmp_dir: &Path,
    home_dir: Option<&Path>,
    cache_dir: Option<&Path>,
) -> TestCanaryExpectations {
    let probe = credential_probe(home_dir);
    let cache_str = cache_dir
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.to_string_lossy().to_string());
    TestCanaryExpectations {
        repo_write_denied: true,
        network_denied: true,
        credential_read_denied: true,
        tmp_write_allowed: true,
        cache_write_allowed: cache_str.is_some(),
        credential_probe_exists: probe.exists,
        credential_probe_path: probe.path.map(|p| p.to_string_lossy().to_string()),
        cache_dir: cache_str,
    }
}

/// Inline Node script executed inside the test sandbox before running the user test suite
/// to verify that repo writes, network access, and credential reads are denied while tmp/cache writes work.
pub fn test_canary_script() -> &'static str {
    concat!(
        "const fs = require('node:fs');",
        "const net = require('node:net');",
        "const path = require('node:path');",
        "const [repoDir, tmpDir, credPath, credExistsRaw, cacheDir] = process.argv.slice(1);",
        "const credExists = credExistsRaw === '1';",
        "const out = {",
        "  repo_write_denied: false,",
        "  network_denied: false,",
        "  credential_read_denied: false,",
        "  tmp_write_allowed: false,",
        "  cache_write_allowed: !cacheDir,",
        "  credential_probe_exists: credExists,",
        "  errors: {},",
        "};",
        "try {",
        "  fs.writeFileSync(path.join(repoDir, '.orchestor-canary-write'), 'x');",
        "  try { fs.unlinkSync(path.join(repoDir, '.orchestor-canary-write')); } catch {}",
        "} catch (err) {",
        "  out.repo_write_denied = err && (err.code === 'EPERM' || err.code === 'EACCES' || err.code === 'EROFS');",
        "  out.errors.repo_write = err.code || String(err);",
        "}",
        "try {",
        "  const p = path.join(tmpDir, '.orchestor-canary-tmp');",
        "  fs.writeFileSync(p, 'ok');",
        "  out.tmp_write_allowed = fs.readFileSync(p, 'utf8') === 'ok';",
        "  fs.unlinkSync(p);",
        "} catch (err) {",
        "  out.errors.tmp_write = err.code || String(err);",
        "}",
        "if (cacheDir) {",
        "  try {",
        "    const dir = path.join(cacheDir, 'orchestor-sandbox-canary');",
        "    fs.mkdirSync(dir, { recursive: true });",
        "    const p = path.join(dir, `canary-${process.pid}`);",
        "    fs.writeFileSync(p, 'ok');",
        "    out.cache_write_allowed = fs.readFileSync(p, 'utf8') === 'ok';",
        "    fs.unlinkSync(p);",
        "    try { fs.rmdirSync(dir); } catch {}",
        "  } catch (err) {",
        "    out.cache_write_allowed = false;",
        "    out.errors.cache_write = err.code || String(err);",
        "  }",
        "}",
        "if (credPath) {",
        "  try {",
        "    const st = fs.statSync(credPath);",
        "    if (st.isDirectory()) fs.readdirSync(credPath);",
        "    else fs.readFileSync(credPath);",
        "  } catch (err) {",
        "    const code = err && err.code;",
        "    out.credential_read_denied = credExists ? (code === 'EPERM' || code === 'EACCES') : (code === 'EPERM' || code === 'EACCES' || code === 'ENOENT');",
        "    out.errors.credential_read = code || String(err);",
        "  }",
        "} else {",
        "  out.credential_read_denied = true;",
        "}",
        "const socket = new net.Socket();",
        "const finish = () => {",
        "  const ok = out.repo_write_denied && out.network_denied && out.credential_read_denied && out.tmp_write_allowed && out.cache_write_allowed;",
        "  process.stdout.write(JSON.stringify(out));",
        "  process.exit(ok ? 0 : 19);",
        "};",
        "socket.setTimeout(500);",
        "socket.once('error', (err) => {",
        "  out.network_denied = Boolean(err && (err.code === 'EPERM' || err.code === 'EACCES' || err.code === 'ENETUNREACH' || err.code === 'EHOSTUNREACH'));",
        "  out.errors.network = err.code || String(err);",
        "  try { socket.destroy(); } catch {}",
        "  finish();",
        "});",
        "socket.once('timeout', () => { out.errors.network = 'ETIMEDOUT'; try { socket.destroy(); } catch {} finish(); });",
        "try {",
        "  socket.connect(9, '127.0.0.1', () => { out.errors.network = 'CONNECTED'; try { socket.destroy(); } catch {} finish(); });",
        "} catch (err) {",
        "  out.network_denied = Boolean(err && (err.code === 'EPERM' || err.code === 'EACCES'));",
        "  out.errors.network = err.code || String(err);",
        "  finish();",
        "}",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use tempfile::TempDir;

    #[cfg(target_os = "macos")]
    #[test]
    fn builds_agy_sandbox_profile_with_worktree_allow_and_git_deny() {
        let profile = build_agy_sandbox_profile(&AgySandboxOptions {
            worktree_path: PathBuf::from("/tmp/wt-test"),
            agy_state_root: Some(PathBuf::from("/tmp/gemini-state")),
            home_dir: Some(PathBuf::from("/Users/tester")),
        });
        assert!(profile.contains("(version 1)"));
        assert!(profile.contains("(deny file-write*)"));
        assert!(profile.contains("/tmp/wt-test\""));
        assert!(profile.contains("(deny file-write* (subpath \"/tmp/wt-test/.git\"))"));
        assert!(profile.contains("(deny file-read* (subpath \"/Users/tester/.ssh\"))"));
        assert!(profile.contains("(deny file-read* (subpath \"/Users/tester/.codex\"))"));
        assert!(profile.contains("(deny file-read* (subpath \"/Users/tester/.claude\"))"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn builds_test_sandbox_profile_denying_network_and_worktree_writes() {
        let profile = build_test_sandbox_profile(&TestSandboxOptions {
            worktree_path: PathBuf::from("/tmp/wt-test"),
            tmp_dir: PathBuf::from("/tmp/wt-tmp"),
            home_dir: Some(PathBuf::from("/Users/tester")),
            cache_dir: Some(PathBuf::from("/Users/tester/Library/Caches")),
        });
        assert!(profile.contains("(deny network*)"));
        assert!(profile.contains("(deny file-write* (subpath \"/tmp/wt-test\"))"));
        assert!(profile.contains("(subpath \"/tmp/wt-tmp\")"));
        assert!(profile.contains("(subpath \"/Users/tester/Library/Caches\")"));
        assert!(profile.contains("(deny file-read* (subpath \"/Users/tester/.ssh\"))"));
        assert!(profile.contains("(deny file-read* (subpath \"/Users/tester/.gemini\"))"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn builds_claude_read_only_profile_and_records_sha256() {
        let backend = MacOsSeatbeltSandbox::default();
        let profile = backend.build_claude_read_only_profile(&ClaudeReadOnlySandboxOptions {
            repo_path: PathBuf::from("/tmp/repo-main"),
            cwd: PathBuf::from("/tmp/repo-main/sub"),
            worktree_paths: vec![PathBuf::from("/tmp/repo-main/.orchestor/worktrees/t1")],
        });
        assert_eq!(profile.backend, "macos-seatbelt");
        assert_eq!(profile.sha256.len(), 64);
        assert!(profile
            .text
            .contains("(deny file-write* (subpath \"/tmp/repo-main\"))"));
        assert!(profile
            .text
            .contains("(deny file-write* (subpath \"/tmp/repo-main/sub\"))"));
        assert!(profile
            .text
            .contains("(deny file-write* (subpath \"/tmp/repo-main/.orchestor/worktrees/t1\"))"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn test_canary_expected_and_user_cache_dir_work() {
        let root = TempDir::new().unwrap();
        let home = root.path().join("home");
        let ssh = home.join(".ssh");
        let caches = home.join("Library").join("Caches");
        fs::create_dir_all(&ssh).unwrap();
        fs::create_dir_all(&caches).unwrap();
        fs::write(ssh.join("id_ed25519"), "secret").unwrap();

        let cache = user_cache_dir(Some(&home)).unwrap();
        assert_eq!(cache, fs::canonicalize(&caches).unwrap());

        let probe = credential_probe(Some(&home));
        assert!(probe.exists);
        assert_eq!(probe.path.unwrap(), ssh);

        let expected = test_canary_expected(
            &root.path().join("candidate"),
            &root.path().join("tmp"),
            Some(&home),
            Some(&cache),
        );
        assert!(expected.repo_write_denied);
        assert!(expected.network_denied);
        assert!(expected.credential_read_denied);
        assert!(expected.tmp_write_allowed);
        assert!(expected.cache_write_allowed);
        assert!(expected.credential_probe_exists);
    }

    #[test]
    fn enforces_seatbelt_write_restrictions_when_sandbox_exec_is_available() {
        if !Path::new(SANDBOX_EXEC_BINARY).is_file() {
            return;
        }
        let root = TempDir::new().unwrap();
        let wt = root.path().join("wt");
        let wt_git = wt.join(".git");
        let wt_tmp = wt.join(".tmp");
        let outside = root.path().join("outside");
        fs::create_dir_all(&wt_git).unwrap();
        fs::create_dir_all(&wt_tmp).unwrap();
        fs::create_dir_all(&outside).unwrap();

        let profile = build_agy_sandbox_profile(&AgySandboxOptions {
            worktree_path: wt.clone(),
            agy_state_root: None,
            home_dir: None,
        });
        let profile_path = root.path().join("test.sb");
        fs::write(&profile_path, &profile).unwrap();

        // Allowed write inside worktree
        let allow_res = Command::new(SANDBOX_EXEC_BINARY)
            .args([
                "-f",
                profile_path.to_str().unwrap(),
                "/bin/sh",
                "-c",
                &format!("echo ok > \"{}\"", wt.join("allowed.txt").display()),
            ])
            .output()
            .unwrap();
        assert!(allow_res.status.success());
        assert_eq!(
            fs::read_to_string(wt.join("allowed.txt")).unwrap().trim(),
            "ok"
        );

        // Denied write outside worktree
        let deny_outside = Command::new(SANDBOX_EXEC_BINARY)
            .args([
                "-f",
                profile_path.to_str().unwrap(),
                "/bin/sh",
                "-c",
                &format!("echo bad > \"{}\"", outside.join("nope.txt").display()),
            ])
            .output()
            .unwrap();
        assert!(!deny_outside.status.success());
        assert!(!outside.join("nope.txt").exists());

        // Denied write inside .git
        let deny_git = Command::new(SANDBOX_EXEC_BINARY)
            .args([
                "-f",
                profile_path.to_str().unwrap(),
                "/bin/sh",
                "-c",
                &format!("echo bad > \"{}\"", wt_git.join("config").display()),
            ])
            .output()
            .unwrap();
        assert!(!deny_git.status.success());
        assert!(!wt_git.join("config").exists());
    }
}
