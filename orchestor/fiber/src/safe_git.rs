use crate::contracts::sha256_hex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;

#[cfg(windows)]
use crate::platform::path_is_executable;
use crate::platform::{
    exit_signal, metadata_ctime_ns, metadata_file_id, metadata_links, metadata_mode,
    metadata_mtime_ns, metadata_size, metadata_volume_id, KILL_SIGNAL,
};

#[cfg(unix)]
pub const GIT_BINARY: &str = "/usr/bin/git";
#[cfg(windows)]
pub const GIT_BINARY: &str = "git.exe";
pub const METADATA_LIMIT: u64 = 1024 * 1024;

#[cfg(unix)]
pub const GIT_ENV: &[(&str, &str)] = &[
    ("PATH", "/usr/bin:/bin"),
    ("LANG", "C"),
    ("LC_ALL", "C"),
    ("HOME", "/var/empty"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_CONFIG_GLOBAL", "/dev/null"),
    ("GIT_ATTR_NOSYSTEM", "1"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_OPTIONAL_LOCKS", "0"),
    ("GIT_NO_REPLACE_OBJECTS", "1"),
    ("GIT_ADVICE", "0"),
];

#[cfg(windows)]
pub const GIT_ENV: &[(&str, &str)] = &[
    ("LANG", "C"),
    ("LC_ALL", "C"),
    ("GIT_CONFIG_NOSYSTEM", "1"),
    ("GIT_CONFIG_GLOBAL", "NUL"),
    ("GIT_ATTR_NOSYSTEM", "1"),
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_OPTIONAL_LOCKS", "0"),
    ("GIT_NO_REPLACE_OBJECTS", "1"),
    ("GIT_ADVICE", "0"),
];

pub const GIT_CONFIG_OVERRIDES: &[&str] = &[
    "core.fsmonitor=false",
    if cfg!(windows) {
        "core.hooksPath=NUL"
    } else {
        "core.hooksPath=/dev/null"
    },
    "core.untrackedCache=false",
    "core.splitIndex=false",
    "core.pager=cat",
    "core.sshCommand=false",
    "core.askPass=",
    "credential.helper=",
    "protocol.allow=never",
    "gc.auto=0",
    "maintenance.auto=false",
    "commit.gpgSign=false",
    "tag.gpgSign=false",
    "core.quotePath=false",
];

pub const ALLOWED_SUBCOMMANDS: &[&str] = &[
    "add",
    "apply",
    "cat-file",
    "check-ignore",
    "commit",
    "commit-tree",
    "update-ref",
    "diff",
    "hash-object",
    "log",
    "ls-files",
    "ls-tree",
    "merge-base",
    "remote",
    "rev-parse",
    "show",
    "status",
    "worktree",
    "write-tree",
];

const DIFF_FAMILY: &[&str] = &["diff", "log", "show"];
const EXTRA_CONFIG_KEYS: &[&str] = &["user.name", "user.email"];

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code}")]
pub struct SafeGitError {
    pub code: String,
    pub detail: Option<Value>,
}

impl SafeGitError {
    pub fn new(short_code: &str, detail: Option<Value>) -> Self {
        Self {
            code: format!("ORCH_M0S_{short_code}"),
            detail,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IdentityKind {
    Repository,
    Worktree,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectedFilePin {
    pub path: String,
    pub role: String,
    pub exists: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unsafe_file: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ino: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mtime_ns: Option<i128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ctime_ns: Option<i128>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip)]
    pub text: Option<String>,
}

impl ProtectedFilePin {
    pub fn comparable(&self) -> Self {
        let mut copy = self.clone();
        copy.text = None;
        copy
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitIdentity {
    pub kind: IdentityKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<PathBuf>,
    pub work_tree: PathBuf,
    pub git_dir: PathBuf,
    pub common_dir: PathBuf,
    pub protected: Vec<ProtectedFilePin>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerializedIdentity {
    pub kind: String,
    pub name: String,
    pub repo: String,
    #[serde(rename = "workTree")]
    pub work_tree: String,
    #[serde(rename = "gitDir")]
    pub git_dir: String,
    #[serde(rename = "commonDir")]
    pub common_dir: String,
    pub protected: Vec<ProtectedFilePin>,
}

fn is_valid_worktree_name(name: &str, registered: bool) -> bool {
    let len = name.len();
    if !(1..=64).contains(&len) {
        return false;
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if registered {
        first.is_ascii_alphanumeric()
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    } else {
        (first.is_ascii_lowercase() || first.is_ascii_digit())
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }
}

pub fn physical_path(path: &Path, short_code: &str) -> Result<PathBuf, SafeGitError> {
    let Some(s) = path.to_str() else {
        return Err(SafeGitError::new(short_code, None));
    };
    if s.is_empty()
        || !path.is_absolute()
        || s.bytes().any(|b| b <= 0x1f)
        || s.contains("//")
        || (s.len() > 1 && s.ends_with('/'))
    {
        return Err(SafeGitError::new(short_code, Some(json!(s))));
    }
    for comp in path.components() {
        if matches!(comp, Component::CurDir | Component::ParentDir) {
            return Err(SafeGitError::new(short_code, Some(json!(s))));
        }
    }
    let canonical =
        std::fs::canonicalize(path).map_err(|_| SafeGitError::new(short_code, Some(json!(s))))?;
    #[cfg(windows)]
    let _ = &canonical;
    #[cfg(unix)]
    if canonical != path {
        return Err(SafeGitError::new(short_code, Some(json!(s))));
    }
    let mut current = path.to_path_buf();
    loop {
        let meta = std::fs::symlink_metadata(&current)
            .map_err(|_| SafeGitError::new(short_code, Some(json!(current.to_string_lossy()))))?;
        if meta.file_type().is_symlink() {
            return Err(SafeGitError::new(
                short_code,
                Some(json!(current.to_string_lossy())),
            ));
        }
        let Some(parent) = current.parent() else {
            break;
        };
        if parent == current {
            break;
        }
        current = parent.to_path_buf();
    }
    Ok(path.to_path_buf())
}

pub fn is_inside(root: &Path, target: &Path) -> bool {
    if root == target {
        return false;
    }
    target.starts_with(root)
}

fn fingerprint(path: &Path, role: &str) -> Result<ProtectedFilePin, SafeGitError> {
    let path_str = path.to_string_lossy().to_string();
    let stat = match std::fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ProtectedFilePin {
                path: path_str,
                role: role.to_string(),
                exists: false,
                unsafe_file: false,
                dev: None,
                ino: None,
                mode: None,
                size: None,
                mtime_ns: None,
                ctime_ns: None,
                sha256: None,
                text: None,
            });
        }
        Err(_) => return Err(SafeGitError::new("GIT_IDENTITY", Some(json!(path_str)))),
    };

    if !stat.file_type().is_file()
        || metadata_links(&stat) != 1
        || metadata_size(&stat) > METADATA_LIMIT
    {
        return Ok(ProtectedFilePin {
            path: path_str,
            role: role.to_string(),
            exists: true,
            unsafe_file: true,
            dev: None,
            ino: Some(metadata_file_id(&stat)),
            mode: Some(metadata_mode(&stat)),
            size: None,
            mtime_ns: None,
            ctime_ns: None,
            sha256: None,
            text: None,
        });
    }

    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let mut file = options
        .open(path)
        .map_err(|_| SafeGitError::new("GIT_METADATA_TAMPERED", Some(json!(path_str))))?;

    let opened = file
        .metadata()
        .map_err(|_| SafeGitError::new("GIT_METADATA_TAMPERED", Some(json!(path_str))))?;
    if metadata_file_id(&opened) != metadata_file_id(&stat)
        || metadata_volume_id(&opened) != metadata_volume_id(&stat)
    {
        return Err(SafeGitError::new(
            "GIT_METADATA_TAMPERED",
            Some(json!(path_str)),
        ));
    }

    let mut bytes = vec![0u8; metadata_size(&opened) as usize];
    let mut offset = 0;
    while offset < bytes.len() {
        let n = file
            .read(&mut bytes[offset..])
            .map_err(|_| SafeGitError::new("GIT_METADATA_TAMPERED", Some(json!(path_str))))?;
        if n == 0 {
            break;
        }
        offset += n;
    }
    bytes.truncate(offset);

    let mtime_ns = metadata_mtime_ns(&opened);
    let ctime_ns = metadata_ctime_ns(&opened);

    Ok(ProtectedFilePin {
        path: path_str,
        role: role.to_string(),
        exists: true,
        unsafe_file: false,
        dev: Some(metadata_volume_id(&opened)),
        ino: Some(metadata_file_id(&opened)),
        mode: Some(metadata_mode(&opened)),
        size: Some(metadata_size(&opened)),
        mtime_ns: Some(mtime_ns),
        ctime_ns: Some(ctime_ns),
        sha256: Some(sha256_hex(&bytes)),
        text: Some(String::from_utf8_lossy(&bytes).to_string()),
    })
}

fn protected_common_files(common_dir: &Path) -> Result<Vec<ProtectedFilePin>, SafeGitError> {
    Ok(vec![
        fingerprint(&common_dir.join("config"), "metadata")?,
        fingerprint(&common_dir.join("info").join("attributes"), "metadata")?,
        fingerprint(&common_dir.join("info").join("exclude"), "metadata")?,
        fingerprint(&common_dir.join("commondir"), "metadata")?,
    ])
}

pub fn repository_identity(repo: &Path) -> Result<GitIdentity, SafeGitError> {
    let work_tree = physical_path(repo, "GIT_IDENTITY")?;
    let git_dir = work_tree.join(".git");
    let stat = std::fs::symlink_metadata(&git_dir)
        .map_err(|_| SafeGitError::new("GIT_IDENTITY", Some(json!(git_dir.to_string_lossy()))))?;
    if !stat.file_type().is_dir() || stat.file_type().is_symlink() {
        return Err(SafeGitError::new(
            "GIT_IDENTITY",
            Some(json!(git_dir.to_string_lossy())),
        ));
    }
    let protected_files = protected_common_files(&git_dir)?;
    let commondir_exists = protected_files
        .iter()
        .find(|f| f.path.ends_with("commondir"))
        .map(|f| f.exists)
        .unwrap_or(false);
    if protected_files.iter().any(|f| f.unsafe_file)
        || commondir_exists
        || !protected_files[0].exists
    {
        return Err(SafeGitError::new(
            "GIT_IDENTITY",
            Some(json!(git_dir.to_string_lossy())),
        ));
    }

    Ok(GitIdentity {
        kind: IdentityKind::Repository,
        name: None,
        repo: None,
        work_tree,
        git_dir: git_dir.clone(),
        common_dir: git_dir,
        protected: protected_files,
    })
}

fn worktree_identity_for(
    repo: &Path,
    worktree: &Path,
    name: &str,
    registered: bool,
) -> Result<GitIdentity, SafeGitError> {
    if !is_valid_worktree_name(name, registered) {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!(name))));
    }
    let repository = repository_identity(repo)?;
    let work_tree = physical_path(worktree, "GIT_IDENTITY")?;
    if work_tree == repository.work_tree
        || is_inside(&repository.work_tree, &work_tree)
        || is_inside(&work_tree, &repository.work_tree)
    {
        return Err(SafeGitError::new(
            "GIT_IDENTITY",
            Some(json!(work_tree.to_string_lossy())),
        ));
    }
    let git_dir = physical_path(
        &repository.git_dir.join("worktrees").join(name),
        "GIT_IDENTITY",
    )?;
    let git_dir_stat = std::fs::symlink_metadata(&git_dir)
        .map_err(|_| SafeGitError::new("GIT_IDENTITY", Some(json!(git_dir.to_string_lossy()))))?;
    if !git_dir_stat.file_type().is_dir() {
        return Err(SafeGitError::new(
            "GIT_IDENTITY",
            Some(json!(git_dir.to_string_lossy())),
        ));
    }

    let gitlink = fingerprint(&work_tree.join(".git"), "gitlink")?;
    let back = fingerprint(&git_dir.join("gitdir"), "gitlink")?;
    let common = fingerprint(&git_dir.join("commondir"), "gitlink")?;

    let expected_gitlink = format!("gitdir: {}\n", git_dir.to_string_lossy());
    if !gitlink.exists
        || gitlink.unsafe_file
        || gitlink.text.as_deref() != Some(expected_gitlink.as_str())
    {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))));
    }

    let expected_back = format!("{}/.git\n", work_tree.to_string_lossy());
    if !back.exists || back.unsafe_file || back.text.as_deref() != Some(expected_back.as_str()) {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("gitdir"))));
    }

    if !common.exists || common.unsafe_file || common.text.as_deref() != Some("../..\n") {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("commondir"))));
    }

    let worktree_config = fingerprint(&git_dir.join("config.worktree"), "metadata")?;
    if worktree_config.exists {
        return Err(SafeGitError::new(
            "GIT_IDENTITY",
            Some(json!("config.worktree")),
        ));
    }

    let common_files: Vec<ProtectedFilePin> = repository
        .protected
        .into_iter()
        .filter(|f| !f.path.ends_with("commondir"))
        .collect();

    let mut protected = vec![gitlink, back, common, worktree_config];
    protected.extend(common_files);

    Ok(GitIdentity {
        kind: IdentityKind::Worktree,
        name: Some(name.to_string()),
        repo: Some(repository.work_tree),
        work_tree,
        git_dir,
        common_dir: repository.git_dir,
        protected,
    })
}

pub fn worktree_identity(
    repo: &Path,
    worktree: &Path,
    name: &str,
) -> Result<GitIdentity, SafeGitError> {
    worktree_identity_for(repo, worktree, name, false)
}

pub fn registered_worktree_identity(worktree: &Path) -> Result<GitIdentity, SafeGitError> {
    let work_tree = physical_path(worktree, "GIT_IDENTITY")?;
    let gitlink = fingerprint(&work_tree.join(".git"), "gitlink")?;
    let Some(text) = gitlink.text.as_deref() else {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))));
    };
    if !gitlink.exists
        || gitlink.unsafe_file
        || !text.starts_with("gitdir: /")
        || !text.ends_with('\n')
    {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))));
    }
    let git_dir_raw = &text["gitdir: ".len()..text.len() - 1];
    if git_dir_raw.contains('\n') {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))));
    }
    let git_dir = physical_path(Path::new(git_dir_raw), "GIT_IDENTITY")?;
    let name = git_dir
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))))?;
    let worktrees = git_dir
        .parent()
        .ok_or_else(|| SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))))?;
    let common_dir = worktrees
        .parent()
        .ok_or_else(|| SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))))?;
    let repo = common_dir
        .parent()
        .ok_or_else(|| SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))))?;

    if !is_valid_worktree_name(name, true)
        || worktrees != common_dir.join("worktrees")
        || common_dir != repo.join(".git")
    {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("gitlink"))));
    }
    worktree_identity_for(repo, &work_tree, name, true)
}

pub fn serialize_identity(identity: &GitIdentity) -> Result<SerializedIdentity, SafeGitError> {
    if identity.kind != IdentityKind::Worktree {
        return Err(SafeGitError::new("GIT_IDENTITY", None));
    }
    let name = identity
        .name
        .clone()
        .ok_or_else(|| SafeGitError::new("GIT_IDENTITY", None))?;
    let repo = identity
        .repo
        .as_ref()
        .ok_or_else(|| SafeGitError::new("GIT_IDENTITY", None))?;
    Ok(SerializedIdentity {
        kind: "worktree".to_string(),
        name,
        repo: repo.to_string_lossy().to_string(),
        work_tree: identity.work_tree.to_string_lossy().to_string(),
        git_dir: identity.git_dir.to_string_lossy().to_string(),
        common_dir: identity.common_dir.to_string_lossy().to_string(),
        protected: identity
            .protected
            .iter()
            .map(ProtectedFilePin::comparable)
            .collect(),
    })
}

pub fn restore_worktree_identity(
    record: &SerializedIdentity,
    repo: &Path,
    worktree: &Path,
    name: &str,
) -> Result<GitIdentity, SafeGitError> {
    if !is_valid_worktree_name(name, false) {
        return Err(SafeGitError::new("GIT_IDENTITY", None));
    }
    let repository = physical_path(repo, "GIT_IDENTITY")?;
    let work_tree = physical_path(worktree, "GIT_IDENTITY")?;
    let common_dir = repository.join(".git");
    let git_dir = common_dir.join("worktrees").join(name);

    let expected: [(PathBuf, &str, Option<bool>); 7] = [
        (work_tree.join(".git"), "gitlink", Some(true)),
        (git_dir.join("gitdir"), "gitlink", Some(true)),
        (git_dir.join("commondir"), "gitlink", Some(true)),
        (git_dir.join("config.worktree"), "metadata", Some(false)),
        (common_dir.join("config"), "metadata", Some(true)),
        (common_dir.join("info").join("attributes"), "metadata", None),
        (common_dir.join("info").join("exclude"), "metadata", None),
    ];

    if record.kind != "worktree"
        || record.name != name
        || Path::new(&record.repo) != repository
        || Path::new(&record.work_tree) != work_tree
        || Path::new(&record.git_dir) != git_dir
        || Path::new(&record.common_dir) != common_dir
        || record.protected.len() != expected.len()
    {
        return Err(SafeGitError::new("GIT_IDENTITY", Some(json!("record"))));
    }

    let mut pinned = Vec::with_capacity(expected.len());
    for (idx, entry) in record.protected.iter().enumerate() {
        let (exp_path, exp_role, exp_exists) = &expected[idx];
        let exp_path_str = exp_path.to_string_lossy().to_string();
        if entry.path != exp_path_str || entry.role != *exp_role {
            return Err(SafeGitError::new("GIT_IDENTITY", Some(json!(exp_path_str))));
        }
        if let Some(must_exist) = exp_exists {
            if entry.exists != *must_exist {
                return Err(SafeGitError::new("GIT_IDENTITY", Some(json!(exp_path_str))));
            }
        }
        if entry.exists {
            let valid_sha = entry
                .sha256
                .as_ref()
                .map(|s| {
                    s.len() == 64
                        && s.bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                })
                .unwrap_or(false);
            if entry.dev.is_none()
                || entry.ino.is_none()
                || entry.mode.is_none()
                || entry.size.is_none()
                || entry.mtime_ns.is_none()
                || entry.ctime_ns.is_none()
                || !valid_sha
            {
                return Err(SafeGitError::new("GIT_IDENTITY", Some(json!(exp_path_str))));
            }
        }
        pinned.push(entry.comparable());
    }

    Ok(GitIdentity {
        kind: IdentityKind::Worktree,
        name: Some(name.to_string()),
        repo: Some(repository),
        work_tree,
        git_dir,
        common_dir,
        protected: pinned,
    })
}

pub fn repository_identity_from(identity: &GitIdentity) -> Result<GitIdentity, SafeGitError> {
    if identity.kind != IdentityKind::Worktree {
        return Err(SafeGitError::new("GIT_IDENTITY", None));
    }
    let repo = identity
        .repo
        .clone()
        .ok_or_else(|| SafeGitError::new("GIT_IDENTITY", None))?;
    let common_prefix = format!("{}/", identity.common_dir.to_string_lossy());
    let git_dir_prefix = format!("{}/", identity.git_dir.to_string_lossy());

    let mut common: Vec<ProtectedFilePin> = identity
        .protected
        .iter()
        .filter(|f| f.path.starts_with(&common_prefix) && !f.path.starts_with(&git_dir_prefix))
        .cloned()
        .collect();
    common.push(ProtectedFilePin {
        path: identity
            .common_dir
            .join("commondir")
            .to_string_lossy()
            .to_string(),
        role: "metadata".to_string(),
        exists: false,
        unsafe_file: false,
        dev: None,
        ino: None,
        mode: None,
        size: None,
        mtime_ns: None,
        ctime_ns: None,
        sha256: None,
        text: None,
    });

    Ok(GitIdentity {
        kind: IdentityKind::Repository,
        name: None,
        repo: None,
        work_tree: repo,
        git_dir: identity.common_dir.clone(),
        common_dir: identity.common_dir.clone(),
        protected: common,
    })
}

pub fn assert_same_pin(identity: &GitIdentity, pinned: &GitIdentity) -> Result<bool, SafeGitError> {
    if identity.protected.is_empty() || pinned.protected.is_empty() {
        return Err(SafeGitError::new("GIT_IDENTITY", None));
    }
    for expected in &pinned.protected {
        let actual =
            if let Some(found) = identity.protected.iter().find(|f| f.path == expected.path) {
                found.clone()
            } else {
                fingerprint(Path::new(&expected.path), &expected.role)?
            };
        if actual.comparable() != expected.comparable() {
            return Err(SafeGitError::new(
                "GIT_METADATA_TAMPERED",
                Some(json!(expected.path)),
            ));
        }
    }
    Ok(true)
}

pub fn verify_identity(identity: &GitIdentity) -> Result<bool, SafeGitError> {
    if identity.protected.is_empty() {
        return Err(SafeGitError::new("GIT_IDENTITY", None));
    }
    for expected in &identity.protected {
        let current = fingerprint(Path::new(&expected.path), &expected.role)?;
        if current.comparable() != expected.comparable() {
            let code = if expected.role == "gitlink" {
                "GITLINK_TAMPERED"
            } else {
                "GIT_METADATA_TAMPERED"
            };
            return Err(SafeGitError::new(code, Some(json!(expected.path))));
        }
    }
    for directory in [&identity.work_tree, &identity.git_dir, &identity.common_dir] {
        let code = if identity.kind == IdentityKind::Worktree && directory != &identity.work_tree {
            "GITLINK_TAMPERED"
        } else {
            "GIT_METADATA_TAMPERED"
        };
        physical_path(directory, code)?;
    }
    Ok(true)
}

fn check_binary(binary: &Path) -> Result<(), SafeGitError> {
    physical_path(binary, "GIT_BINARY")?;
    let stat = std::fs::symlink_metadata(binary)
        .map_err(|_| SafeGitError::new("GIT_BINARY", Some(json!(binary.to_string_lossy()))))?;
    #[cfg(unix)]
    let invalid = {
        use std::os::unix::fs::MetadataExt;
        !stat.file_type().is_file()
            || stat.uid() != 0
            || (stat.mode() & 0o022) != 0
            || (stat.mode() & 0o111) == 0
    };
    #[cfg(windows)]
    let invalid = !stat.file_type().is_file() || !path_is_executable(binary);
    if invalid {
        return Err(SafeGitError::new(
            "GIT_BINARY",
            Some(json!(binary.to_string_lossy())),
        ));
    }
    Ok(())
}

pub(crate) fn comprobar_git_del_host() -> Result<(), SafeGitError> {
    check_binary(&default_git_binary())
}

pub(crate) fn motivo_git_no_confiable() -> &'static str {
    #[cfg(target_os = "linux")]
    if let Ok(mapa) = std::fs::read_to_string("/proc/self/uid_map") {
        let uid_cero_visible = mapa.lines().any(|linea| {
            let mut campos = linea.split_whitespace();
            campos.next() == Some("0")
                && campos.next().is_some()
                && campos.next().and_then(|n| n.parse::<u64>().ok()).is_some_and(|n| n > 0)
        });
        if !uid_cero_visible {
            return "Este espacio de usuarios no hace visible el UID 0. Compruebe Git desde el host que ejecutará Fiber.";
        }
    }
    "El binario Git del sistema no cumple los requisitos de propiedad, permisos o ruta física."
}

fn default_git_binary() -> PathBuf {
    #[cfg(unix)]
    {
        PathBuf::from(GIT_BINARY)
    }
    #[cfg(windows)]
    {
        if let Some(path_env) = std::env::var_os("PATH") {
            for directory in std::env::split_paths(&path_env) {
                for name in ["git.exe", "git.cmd", "git.bat"] {
                    let candidate = directory.join(name);
                    if candidate.is_file() {
                        return candidate;
                    }
                }
            }
        }
        PathBuf::from(GIT_BINARY)
    }
}

fn process_path(path: &Path) -> String {
    let text = path.to_string_lossy();
    #[cfg(windows)]
    {
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return rest.to_string();
        }
    }
    text.to_string()
}

fn is_forbidden_option(opt: &str) -> bool {
    const FORBIDDEN_PREFIXES: &[&str] = &[
        "--exec-path",
        "--git-dir",
        "--work-tree",
        "--namespace",
        "--config-env",
        "--super-prefix",
        "--output",
        "--ext-diff",
        "--textconv",
        "--upload-pack",
        "--receive-pack",
        "--exec",
        "--template",
        "--separate-git-dir",
    ];
    for prefix in FORBIDDEN_PREFIXES {
        if opt == *prefix || opt.starts_with(&format!("{prefix}=")) {
            return true;
        }
    }
    false
}

fn check_args(
    args: &[&str],
    config: &BTreeMap<String, String>,
    kind: IdentityKind,
) -> Result<(), SafeGitError> {
    if args.is_empty()
        || args.len() > 256
        || args
            .iter()
            .any(|v| v.is_empty() || v.len() > 4096 || v.contains('\0'))
    {
        return Err(SafeGitError::new("GIT_ARGS", None));
    }
    let subcommand = args[0];
    if !ALLOWED_SUBCOMMANDS.contains(&subcommand) {
        return Err(SafeGitError::new("GIT_ARGS", Some(json!(subcommand))));
    }
    if subcommand == "worktree"
        && (kind != IdentityKind::Repository || args.get(1).copied() != Some("add"))
    {
        return Err(SafeGitError::new("GIT_ARGS", Some(json!("worktree"))));
    }
    if subcommand == "merge-base"
        && (kind != IdentityKind::Repository
            || args.len() != 3
            || !args[1..].iter().all(|sha| crate::contracts::is_git_sha(sha)))
    {
        return Err(SafeGitError::new("GIT_ARGS", Some(json!("merge-base"))));
    }
    if subcommand == "commit-tree"
        && (kind != IdentityKind::Repository
            || args.len() != 6
            || !crate::contracts::is_git_sha(args[1])
            || args[2] != "-p"
            || !crate::contracts::is_git_sha(args[3])
            || args[4] != "-m"
            || args[5] != "Weir: revertir candidato verificado")
    {
        return Err(SafeGitError::new("GIT_ARGS", Some(json!("commit-tree"))));
    }
    if subcommand == "update-ref"
        && (kind != IdentityKind::Repository
            || args.len() != 4
            || args[1].strip_prefix("refs/weir/reversiones/")
                .and_then(|id| uuid::Uuid::parse_str(id).ok())
                .is_none_or(|id| args[1] != format!("refs/weir/reversiones/{id}"))
            || !crate::contracts::is_git_sha(args[2])
            || args[3] != "0000000000000000000000000000000000000000")
    {
        return Err(SafeGitError::new("GIT_ARGS", Some(json!("update-ref"))));
    }
    if subcommand == "remote" && args.len() != 1 {
        return Err(SafeGitError::new("GIT_ARGS", Some(json!("remote"))));
    }
    let options = match args.iter().position(|a| *a == "--") {
        Some(sep) => &args[..sep],
        None => args,
    };
    if options.iter().any(|opt| is_forbidden_option(opt)) {
        return Err(SafeGitError::new("GIT_ARGS", Some(json!("option"))));
    }
    for (k, v) in config {
        if !EXTRA_CONFIG_KEYS.contains(&k.as_str()) || v.bytes().any(|b| b <= 0x1f) || v.len() > 256
        {
            return Err(SafeGitError::new("GIT_ARGS", Some(json!(k))));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub struct GitRunOptions {
    pub input: Option<Vec<u8>>,
    pub allow_exit_codes: Vec<i32>,
    pub config: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct RunnerInvocation {
    pub file: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: BTreeMap<String, String>,
    pub input: Option<Vec<u8>>,
    pub timeout_ms: u64,
    pub max_buffer: usize,
}

#[derive(Debug, Clone)]
pub struct RunnerOutput {
    pub status: Option<i32>,
    pub signal: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub type GitRunnerFn =
    Arc<dyn Fn(&RunnerInvocation) -> Result<RunnerOutput, RunnerOutput> + Send + Sync>;

#[derive(Clone)]
pub struct SafeGit {
    pub identity: GitIdentity,
    binary: PathBuf,
    timeout_ms: u64,
    max_buffer: usize,
    runner: Option<GitRunnerFn>,
}

impl std::fmt::Debug for SafeGit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SafeGit")
            .field("identity", &self.identity)
            .field("binary", &self.binary)
            .field("timeout_ms", &self.timeout_ms)
            .field("max_buffer", &self.max_buffer)
            .finish()
    }
}

pub struct SafeGitConfig {
    pub binary: PathBuf,
    pub timeout_ms: u64,
    pub max_buffer: usize,
    pub runner: Option<GitRunnerFn>,
}

impl Default for SafeGitConfig {
    fn default() -> Self {
        Self {
            binary: default_git_binary(),
            timeout_ms: 30_000,
            max_buffer: 16 * 1024 * 1024,
            runner: None,
        }
    }
}

pub fn create_safe_git(identity: GitIdentity) -> Result<SafeGit, SafeGitError> {
    create_safe_git_with_config(identity, SafeGitConfig::default())
}

pub fn create_safe_git_with_config(
    identity: GitIdentity,
    config: SafeGitConfig,
) -> Result<SafeGit, SafeGitError> {
    if config.binary.as_os_str().is_empty()
        || !(1..=600_000).contains(&config.timeout_ms)
        || config.max_buffer == 0
    {
        return Err(SafeGitError::new("GIT_OPTIONS", None));
    }
    Ok(SafeGit {
        identity,
        binary: config.binary,
        timeout_ms: config.timeout_ms,
        max_buffer: config.max_buffer,
        runner: config.runner,
    })
}

impl SafeGit {
    fn build_argv(&self, args: &[&str], config: &BTreeMap<String, String>) -> Vec<String> {
        let command = args[0];
        let rest = &args[1..];
        let mut argv = vec![
            "--git-dir".to_string(),
            process_path(&self.identity.git_dir),
            "--work-tree".to_string(),
            process_path(&self.identity.work_tree),
            "--no-replace-objects".to_string(),
        ];
        for ov in GIT_CONFIG_OVERRIDES {
            argv.push("-c".to_string());
            argv.push((*ov).to_string());
        }
        for (k, v) in config {
            argv.push("-c".to_string());
            argv.push(format!("{k}={v}"));
        }
        argv.push(command.to_string());
        if DIFF_FAMILY.contains(&command) {
            argv.push("--no-ext-diff".to_string());
            argv.push("--no-textconv".to_string());
        }
        for r in rest {
            argv.push((*r).to_string());
        }
        argv
    }

    pub fn argv_for(
        &self,
        args: &[&str],
        config: &BTreeMap<String, String>,
    ) -> Result<Vec<String>, SafeGitError> {
        check_args(args, config, self.identity.kind)?;
        Ok(self.build_argv(args, config))
    }

    pub fn run(&self, args: &[&str]) -> Result<String, SafeGitError> {
        self.run_with_options(args, &GitRunOptions::default())
    }

    pub fn run_with_options(
        &self,
        args: &[&str],
        options: &GitRunOptions,
    ) -> Result<String, SafeGitError> {
        let bytes = self.run_bytes(args, options)?;
        Ok(String::from_utf8_lossy(&bytes).to_string())
    }

    pub fn run_bytes(
        &self,
        args: &[&str],
        options: &GitRunOptions,
    ) -> Result<Vec<u8>, SafeGitError> {
        check_args(args, &options.config, self.identity.kind)?;
        verify_identity(&self.identity)?;
        check_binary(&self.binary)?;

        let argv = self.build_argv(args, &options.config);
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut env: BTreeMap<String, String> = GIT_ENV
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        #[cfg(windows)]
        for key in [
            "PATH",
            "SystemRoot",
            "COMSPEC",
            "TEMP",
            "TMP",
            "USERPROFILE",
        ] {
            if let Ok(value) = std::env::var(key) {
                env.insert(key.to_string(), value);
            }
        }

        let invocation = RunnerInvocation {
            file: self.binary.clone(),
            args: argv,
            cwd: self.identity.work_tree.clone(),
            env,
            input: options.input.clone(),
            timeout_ms: self.timeout_ms,
            max_buffer: self.max_buffer,
        };

        let result = if let Some(ref custom_runner) = self.runner {
            custom_runner(&invocation)
        } else {
            default_exec_git(&invocation)
        };

        let output_bytes = match result {
            Ok(out) => out.stdout,
            Err(err_out) => {
                if let Some(status) = err_out.status {
                    if options.allow_exit_codes.contains(&status) {
                        err_out.stdout
                    } else {
                        verify_identity(&self.identity)?;
                        let stderr_str = String::from_utf8_lossy(&err_out.stderr);
                        let truncated: String = stderr_str.chars().take(2048).collect();
                        return Err(SafeGitError::new(
                            "GIT_FAILED",
                            Some(json!({
                                "command": args[0],
                                "status": status,
                                "signal": err_out.signal,
                                "stderr": truncated
                            })),
                        ));
                    }
                } else {
                    verify_identity(&self.identity)?;
                    let stderr_str = String::from_utf8_lossy(&err_out.stderr);
                    let truncated: String = stderr_str.chars().take(2048).collect();
                    return Err(SafeGitError::new(
                        "GIT_FAILED",
                        Some(json!({
                            "command": args[0],
                            "status": Value::Null,
                            "signal": err_out.signal,
                            "stderr": truncated
                        })),
                    ));
                }
            }
        };

        verify_identity(&self.identity)?;
        Ok(output_bytes)
    }
}

fn default_exec_git(inv: &RunnerInvocation) -> Result<RunnerOutput, RunnerOutput> {
    let mut cmd = Command::new(&inv.file);
    cmd.args(&inv.args)
        .current_dir(&inv.cwd)
        .env_clear()
        .envs(&inv.env)
        .stdin(if inv.input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return Err(RunnerOutput {
                status: None,
                signal: None,
                stdout: Vec::new(),
                stderr: e.to_string().into_bytes(),
            });
        }
    };

    if let Some(ref input_bytes) = inv.input {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input_bytes);
        }
    }

    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();

    let stdout_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut pipe) = stdout_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut pipe) = stderr_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Instant::now() + Duration::from_millis(inv.timeout_ms);
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Ok(s),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err("TIMEOUT".to_string());
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => break Err(e.to_string()),
        }
    };

    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();

    if stdout.len() > inv.max_buffer || stderr.len() > inv.max_buffer {
        return Err(RunnerOutput {
            status: None,
            signal: Some(KILL_SIGNAL),
            stdout,
            stderr: b"maxBuffer exceeded".to_vec(),
        });
    }

    match status {
        Ok(exit_status) => {
            let out = RunnerOutput {
                status: exit_status.code(),
                signal: exit_signal(exit_status),
                stdout,
                stderr,
            };
            if exit_status.success() {
                Ok(out)
            } else {
                Err(out)
            }
        }
        Err(reason) => Err(RunnerOutput {
            status: None,
            signal: Some(KILL_SIGNAL),
            stdout,
            stderr: reason.into_bytes(),
        }),
    }
}

#[cfg(all(test, unix))]
pub(crate) mod test_support {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::sync::Mutex;
    use tempfile::TempDir;

    pub struct GitFixture {
        pub _temp: TempDir,
        pub root: PathBuf,
        pub repo: PathBuf,
        pub worktree: PathBuf,
        pub name: String,
        pub base_sha: String,
        pub git_dir: PathBuf,
    }

    pub fn fixture_git(cwd: &Path, args: &[&str]) -> String {
        let mut cmd = Command::new(GIT_BINARY);
        cmd.args(args)
            .current_dir(cwd)
            .env_clear()
            .envs(GIT_ENV.iter().copied());
        let out = cmd.output().expect("fixture git command");
        assert!(
            out.status.success(),
            "fixture git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    pub fn create_git_fixture(name: &str) -> GitFixture {
        let temp = TempDir::new().expect("tempdir");
        let root = std::fs::canonicalize(temp.path()).expect("canonicalize tempdir");
        let repo = root.join("repo");
        let worktree = root.join("worktrees").join(name);

        std::fs::create_dir_all(&repo).unwrap();
        fixture_git(&repo, &["init", "-q"]);
        std::fs::write(repo.join("README.md"), "fixture\n").unwrap();
        std::fs::write(
            repo.join(".orchestor-disposable"),
            "orchestor-disposable-v1\n",
        )
        .unwrap();
        std::fs::write(repo.join(".gitignore"), "node_modules/\n*.log\n").unwrap();
        std::fs::create_dir_all(repo.join("src").join("one")).unwrap();
        std::fs::write(repo.join("src").join("one").join("keep.txt"), "keep\n").unwrap();
        std::fs::create_dir_all(repo.join("docs")).unwrap();
        symlink("../README.md", repo.join("docs").join("readme-link")).unwrap();

        fixture_git(&repo, &["add", "."]);
        fixture_git(
            &repo,
            &[
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "user.name=Fixture",
                "commit",
                "-qm",
                "base",
            ],
        );
        let base_sha = fixture_git(&repo, &["rev-parse", "HEAD"])
            .trim()
            .to_string();

        std::fs::create_dir_all(root.join("worktrees")).unwrap();
        fixture_git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                &format!("task/{name}"),
                worktree.to_str().unwrap(),
                &base_sha,
            ],
        );
        let git_dir = repo.join(".git").join("worktrees").join(name);
        GitFixture {
            _temp: temp,
            root,
            repo,
            worktree,
            name: name.to_string(),
            base_sha,
            git_dir,
        }
    }

    #[derive(Clone, Default)]
    pub struct RunnerSpy {
        pub calls: Arc<Mutex<Vec<RunnerInvocation>>>,
        output: Vec<u8>,
    }

    impl RunnerSpy {
        pub fn new(output: &str) -> Self {
            Self {
                calls: Arc::new(Mutex::new(Vec::new())),
                output: output.as_bytes().to_vec(),
            }
        }

        pub fn call_count(&self) -> usize {
            self.calls.lock().unwrap().len()
        }

        pub fn as_runner(&self) -> GitRunnerFn {
            let calls = Arc::clone(&self.calls);
            let output = self.output.clone();
            Arc::new(move |inv: &RunnerInvocation| {
                calls.lock().unwrap().push(inv.clone());
                Ok(RunnerOutput {
                    status: Some(0),
                    signal: None,
                    stdout: output.clone(),
                    stderr: Vec::new(),
                })
            })
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::test_support::{create_git_fixture, RunnerSpy};
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn comandos_de_reversion_no_permiten_mover_ramas_existentes() {
        let sha = "a".repeat(40);
        let zeros = "0".repeat(40);
        let referencia = format!("refs/weir/reversiones/{}", uuid::Uuid::new_v4());
        let validar = |args: &[&str]| check_args(args, &BTreeMap::new(), IdentityKind::Repository);
        assert!(validar(&["update-ref", &referencia, &sha, &zeros]).is_ok());
        assert!(validar(&["update-ref", "refs/heads/main", &sha, &zeros]).is_err());
        assert!(validar(&["update-ref", &referencia, &sha, &sha]).is_err());
        assert!(validar(&["update-ref", "-d", &referencia]).is_err());
        assert!(validar(&["commit-tree", &sha, "-p", &sha, "-m", "Weir: revertir candidato verificado"]).is_ok());
        assert!(validar(&["commit-tree", &sha, "-p", "HEAD", "-m", "Weir: revertir candidato verificado"]).is_err());
    }

    #[test]
    fn sg_01_capturing_an_identity_and_constructing_a_client_run_no_git() {
        let f = create_git_fixture("task-one");
        let spy = RunnerSpy::new("");
        let identity = worktree_identity(&f.repo, &f.worktree, &f.name).expect("identity");
        let git = create_safe_git_with_config(
            identity,
            SafeGitConfig {
                runner: Some(spy.as_runner()),
                ..SafeGitConfig::default()
            },
        )
        .expect("safe git");

        assert_eq!(spy.call_count(), 0);
        assert_eq!(git.identity.git_dir, f.git_dir);
        assert_eq!(git.identity.common_dir, f.repo.join(".git"));
    }

    #[test]
    fn sg_02_a_rewritten_gitlink_fails_gitlink_tampered_before_any_git_process_starts() {
        let f = create_git_fixture("task-one");
        let spy = RunnerSpy::new("");
        let identity = worktree_identity(&f.repo, &f.worktree, &f.name).expect("identity");
        let git = create_safe_git_with_config(
            identity,
            SafeGitConfig {
                runner: Some(spy.as_runner()),
                ..SafeGitConfig::default()
            },
        )
        .expect("safe git");

        let alt_git = f.worktree.join("src").join("one").join("alt").join(".git");
        std::fs::create_dir_all(&alt_git).unwrap();
        std::fs::write(
            f.worktree.join(".git"),
            format!("gitdir: {}\n", alt_git.to_string_lossy()),
        )
        .unwrap();

        let err = git.run(&["status", "--porcelain"]).unwrap_err();
        assert_eq!(err.code, "ORCH_M0S_GITLINK_TAMPERED");
        assert_eq!(spy.call_count(), 0);
    }

    #[test]
    fn sg_03_tampering_with_the_back_link_or_commondir_fails_closed() {
        // Case 1: rewrite commondir
        {
            let f = create_git_fixture("task-one");
            let spy = RunnerSpy::new("");
            let git = create_safe_git_with_config(
                worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
                SafeGitConfig {
                    runner: Some(spy.as_runner()),
                    ..SafeGitConfig::default()
                },
            )
            .unwrap();
            std::fs::write(f.git_dir.join("commondir"), "../../\n").unwrap();
            assert_eq!(
                git.run(&["rev-parse", "HEAD"]).unwrap_err().code,
                "ORCH_M0S_GITLINK_TAMPERED"
            );
            assert_eq!(spy.call_count(), 0);
        }

        // Case 2: same-length rewrite by unlinking and recreating gitdir
        {
            let f = create_git_fixture("task-one");
            let spy = RunnerSpy::new("");
            let git = create_safe_git_with_config(
                worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
                SafeGitConfig {
                    runner: Some(spy.as_runner()),
                    ..SafeGitConfig::default()
                },
            )
            .unwrap();
            let back = f.git_dir.join("gitdir");
            let text = std::fs::read_to_string(&back).unwrap();
            std::fs::remove_file(&back).unwrap();
            std::fs::write(&back, text).unwrap();
            assert_eq!(
                git.run(&["rev-parse", "HEAD"]).unwrap_err().code,
                "ORCH_M0S_GITLINK_TAMPERED"
            );
            assert_eq!(spy.call_count(), 0);
        }

        // Case 3: replace commondir with symlink
        {
            let f = create_git_fixture("task-one");
            let spy = RunnerSpy::new("");
            let git = create_safe_git_with_config(
                worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
                SafeGitConfig {
                    runner: Some(spy.as_runner()),
                    ..SafeGitConfig::default()
                },
            )
            .unwrap();
            let common = f.git_dir.join("commondir");
            let orig = f.git_dir.join("commondir.orig");
            std::fs::rename(&common, &orig).unwrap();
            symlink(&orig, &common).unwrap();
            assert_eq!(
                git.run(&["rev-parse", "HEAD"]).unwrap_err().code,
                "ORCH_M0S_GITLINK_TAMPERED"
            );
            assert_eq!(spy.call_count(), 0);
        }
    }

    #[test]
    fn sg_04_a_mutated_repository_config_attributes_or_worktree_config_fails_git_metadata_tampered()
    {
        // Case 1: append to .git/config
        {
            let f = create_git_fixture("task-one");
            let spy = RunnerSpy::new("");
            let git = create_safe_git_with_config(
                worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
                SafeGitConfig {
                    runner: Some(spy.as_runner()),
                    ..SafeGitConfig::default()
                },
            )
            .unwrap();
            let cfg_path = f.repo.join(".git").join("config");
            let mut content = std::fs::read_to_string(&cfg_path).unwrap();
            content.push_str("[core]\n\tfsmonitor = /nonexistent/not-run\n");
            std::fs::write(&cfg_path, content).unwrap();
            assert_eq!(
                git.run(&["status"]).unwrap_err().code,
                "ORCH_M0S_GIT_METADATA_TAMPERED"
            );
            assert_eq!(spy.call_count(), 0);
        }

        // Case 2: write .git/info/attributes
        {
            let f = create_git_fixture("task-one");
            let spy = RunnerSpy::new("");
            let git = create_safe_git_with_config(
                worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
                SafeGitConfig {
                    runner: Some(spy.as_runner()),
                    ..SafeGitConfig::default()
                },
            )
            .unwrap();
            let info_dir = f.repo.join(".git").join("info");
            std::fs::create_dir_all(&info_dir).unwrap();
            std::fs::write(info_dir.join("attributes"), "* filter=x\n").unwrap();
            assert_eq!(
                git.run(&["status"]).unwrap_err().code,
                "ORCH_M0S_GIT_METADATA_TAMPERED"
            );
            assert_eq!(spy.call_count(), 0);
        }

        // Case 3: create config.worktree
        {
            let f = create_git_fixture("task-one");
            let spy = RunnerSpy::new("");
            let git = create_safe_git_with_config(
                worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
                SafeGitConfig {
                    runner: Some(spy.as_runner()),
                    ..SafeGitConfig::default()
                },
            )
            .unwrap();
            std::fs::write(
                f.git_dir.join("config.worktree"),
                "[core]\n\thooksPath = /tmp\n",
            )
            .unwrap();
            assert_eq!(
                git.run(&["status"]).unwrap_err().code,
                "ORCH_M0S_GIT_METADATA_TAMPERED"
            );
            assert_eq!(spy.call_count(), 0);
        }
    }

    #[test]
    fn sg_05_the_child_receives_explicit_git_dir_work_tree_neutralising_config_and_a_minimal_env() {
        let f = create_git_fixture("task-one");
        let spy = RunnerSpy::new("");
        let git = create_safe_git_with_config(
            worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
            SafeGitConfig {
                runner: Some(spy.as_runner()),
                ..SafeGitConfig::default()
            },
        )
        .unwrap();

        git.run(&["diff", "--name-only", &f.base_sha, "--"])
            .expect("run diff");

        let calls = spy.calls.lock().unwrap();
        assert_eq!(calls.len(), 1);
        let call = &calls[0];
        assert_eq!(call.file, PathBuf::from("/usr/bin/git"));
        assert_eq!(
            &call.args[0..5],
            &[
                "--git-dir".to_string(),
                f.git_dir.to_string_lossy().to_string(),
                "--work-tree".to_string(),
                f.worktree.to_string_lossy().to_string(),
                "--no-replace-objects".to_string()
            ]
        );
        for value in GIT_CONFIG_OVERRIDES {
            assert!(call.args.contains(&(*value).to_string()), "missing {value}");
        }
        let diff_idx = call
            .args
            .iter()
            .position(|a| a == "diff")
            .expect("diff arg");
        assert_eq!(
            &call.args[diff_idx..diff_idx + 3],
            &[
                "diff".to_string(),
                "--no-ext-diff".to_string(),
                "--no-textconv".to_string()
            ]
        );
        let expected_env: BTreeMap<String, String> = GIT_ENV
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        assert_eq!(call.env, expected_env);
        assert_eq!(call.cwd, f.worktree);
    }

    #[test]
    fn sg_06_identity_capture_rejects_worktrees_that_are_not_exactly_what_was_provisioned() {
        let a = create_git_fixture("task-one");
        std::fs::rename(a.worktree.join(".git"), a.worktree.join("gitlink")).unwrap();
        symlink(a.worktree.join("gitlink"), a.worktree.join(".git")).unwrap();
        assert_eq!(
            worktree_identity(&a.repo, &a.worktree, &a.name)
                .unwrap_err()
                .code,
            "ORCH_M0S_GIT_IDENTITY"
        );

        let b = create_git_fixture("task-one");
        std::fs::write(
            b.worktree.join(".git"),
            format!("gitdir: {}\n", b.repo.join(".git").to_string_lossy()),
        )
        .unwrap();
        assert_eq!(
            worktree_identity(&b.repo, &b.worktree, &b.name)
                .unwrap_err()
                .code,
            "ORCH_M0S_GIT_IDENTITY"
        );

        let c = create_git_fixture("task-one");
        assert_eq!(
            worktree_identity(&c.repo, &c.worktree, "../x")
                .unwrap_err()
                .code,
            "ORCH_M0S_GIT_IDENTITY"
        );
        let repo_link = c.root.join("repo-link");
        symlink(&c.repo, &repo_link).unwrap();
        assert_eq!(
            worktree_identity(&repo_link, &c.worktree, &c.name)
                .unwrap_err()
                .code,
            "ORCH_M0S_GIT_IDENTITY"
        );
        assert_eq!(
            worktree_identity(&c.repo, &c.repo.join("src"), &c.name)
                .unwrap_err()
                .code,
            "ORCH_M0S_GIT_IDENTITY"
        );
        assert_eq!(
            repository_identity(&c.repo.join("src")).unwrap_err().code,
            "ORCH_M0S_GIT_IDENTITY"
        );
    }

    #[test]
    fn sg_07_subcommands_and_options_that_escape_the_identity_are_refused_before_git_runs() {
        let f = create_git_fixture("task-one");
        let spy = RunnerSpy::new("");
        let git = create_safe_git_with_config(
            worktree_identity(&f.repo, &f.worktree, &f.name).unwrap(),
            SafeGitConfig {
                runner: Some(spy.as_runner()),
                ..SafeGitConfig::default()
            },
        )
        .unwrap();

        let bad_calls: &[&[&str]] = &[
            &["config", "core.fsmonitor", "x"],
            &["worktree", "add", "x"],
            &["fetch"],
            &["-c", "core.fsmonitor=x", "status"],
            &["diff", "--output=/tmp/x"],
            &["diff", "--ext-diff"],
            &["log", "--exec-path=/tmp"],
            &["status", "--git-dir=/tmp"],
            &["status", "a\0b"],
            &[],
        ];
        for args in bad_calls {
            assert_eq!(
                git.run(args).unwrap_err().code,
                "ORCH_M0S_GIT_ARGS",
                "failed for {args:?}"
            );
        }

        let mut bad_cfg = BTreeMap::new();
        bad_cfg.insert("core.fsmonitor".to_string(), "x".to_string());
        assert_eq!(
            git.run_with_options(
                &["commit", "-m", "x"],
                &GitRunOptions {
                    config: bad_cfg,
                    ..GitRunOptions::default()
                }
            )
            .unwrap_err()
            .code,
            "ORCH_M0S_GIT_ARGS"
        );

        assert!(git.run(&["diff", "--", "--output=literal-path"]).is_ok());
        assert!(!ALLOWED_SUBCOMMANDS.contains(&"config"));
        assert_eq!(spy.call_count(), 1);
    }

    #[test]
    fn sg_08_git_failures_surface_as_git_failed_with_bounded_detail_allowed_exit_codes_return_output(
    ) {
        let f = create_git_fixture("task-one");
        let identity = worktree_identity(&f.repo, &f.worktree, &f.name).unwrap();

        let failing_runner: GitRunnerFn = Arc::new(|_| {
            Err(RunnerOutput {
                status: Some(128),
                signal: None,
                stdout: b"partial".to_vec(),
                stderr: "e".repeat(10_000).into_bytes(),
            })
        });
        let git_fail = create_safe_git_with_config(
            identity.clone(),
            SafeGitConfig {
                runner: Some(failing_runner),
                ..SafeGitConfig::default()
            },
        )
        .unwrap();
        let caught = git_fail.run(&["status"]).unwrap_err();
        assert_eq!(caught.code, "ORCH_M0S_GIT_FAILED");
        let detail = caught.detail.unwrap();
        assert_eq!(detail["status"], json!(128));
        assert_eq!(detail["stderr"].as_str().unwrap().len(), 2048);

        let one_runner: GitRunnerFn = Arc::new(|_| {
            Err(RunnerOutput {
                status: Some(1),
                signal: None,
                stdout: b"out".to_vec(),
                stderr: Vec::new(),
            })
        });
        let git_one = create_safe_git_with_config(
            identity,
            SafeGitConfig {
                runner: Some(one_runner),
                ..SafeGitConfig::default()
            },
        )
        .unwrap();
        let out = git_one
            .run_with_options(
                &["check-ignore", "--stdin"],
                &GitRunOptions {
                    input: Some(b"a\n".to_vec()),
                    allow_exit_codes: vec![1],
                    config: BTreeMap::new(),
                },
            )
            .unwrap();
        assert_eq!(out, "out");
    }

    #[test]
    fn sg_09_real_git_works_through_the_pinned_identity_on_a_benign_fixture() {
        let f = create_git_fixture("task-one");
        let git =
            create_safe_git(worktree_identity(&f.repo, &f.worktree, &f.name).unwrap()).unwrap();
        assert_eq!(git.run(&["rev-parse", "HEAD"]).unwrap().trim(), f.base_sha);

        std::fs::write(f.worktree.join("src").join("one").join("new.txt"), "x\n").unwrap();
        let status = git
            .run(&["status", "--porcelain=v1", "--untracked-files=all"])
            .unwrap();
        assert!(status.contains("?? src/one/new.txt"));

        let ls_tree = git
            .run(&["ls-tree", "-r", "--name-only", &f.base_sha])
            .unwrap();
        assert!(ls_tree.contains("src/one/keep.txt"));
        assert!(verify_identity(&git.identity).unwrap());

        let main = create_safe_git(repository_identity(&f.repo).unwrap()).unwrap();
        assert_eq!(main.run(&["rev-parse", "HEAD"]).unwrap().trim(), f.base_sha);
    }
}
