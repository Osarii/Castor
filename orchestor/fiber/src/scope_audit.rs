use crate::contracts::{sha256_hex, PROTECTED_PATHS};
use crate::safe_git::{
    verify_identity, GitIdentity, GitRunOptions, IdentityKind, SafeGit, SafeGitError,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{Metadata, OpenOptions};
use std::io::Read;
use std::path::Path;
use thiserror::Error;

use crate::platform::{
    metadata_ctime_ns, metadata_file_id, metadata_links, metadata_mode, metadata_mtime_ns,
    metadata_size, metadata_volume_id,
};

pub const SCOPE_AUDIT_SCHEMA: &str = "orchestor.scope-audit/v1";

pub const VIOLATION_CODES: &[&str] = &[
    "GIT_METADATA",
    "NESTED_GIT_METADATA",
    "UNEXPECTED_SYMLINK",
    "UNSAFE_FILE_TYPE",
    "UNSAFE_PATH",
    "PROTECTED_PATH",
    "SENSITIVE_PATH",
    "OUT_OF_SCOPE",
    "DELETION_NOT_ALLOWED",
];

const SPECIAL_BITS: u32 = 0o7000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeAuditLimits {
    pub max_entries: usize,
    pub max_file_bytes: u64,
    pub max_total_bytes: u64,
}

impl Default for ScopeAuditLimits {
    fn default() -> Self {
        Self {
            max_entries: 50_000,
            max_file_bytes: 64 * 1024 * 1024,
            max_total_bytes: 512 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code}")]
pub struct ScopeAuditError {
    pub code: String,
    pub detail: Option<Value>,
}

impl ScopeAuditError {
    pub fn new(short_code: &str, detail: Option<Value>) -> Self {
        Self {
            code: format!("ORCH_M0S_{short_code}"),
            detail,
        }
    }
}

impl From<SafeGitError> for ScopeAuditError {
    fn from(err: SafeGitError) -> Self {
        Self {
            code: err.code,
            detail: err.detail,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeChange {
    pub path: String,
    pub change: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    pub ignored: bool,
    pub in_scope: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeViolation {
    pub code: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeAuditReport {
    pub schema: String,
    pub ok: bool,
    pub base_sha: String,
    #[serde(default)]
    pub head_sha: String,
    pub object_format: String,
    pub write_scope: Vec<String>,
    pub changes: Vec<ScopeChange>,
    #[serde(default)]
    pub changed_files: Vec<String>,
    pub violations: Vec<ScopeViolation>,
    pub proves_isolation: bool,
}

pub struct ScopeAuditOptions<'a> {
    pub git: &'a SafeGit,
    pub base_sha: &'a str,
    pub write_scope: &'a [String],
    pub allow_deletions: bool,
    pub limits: ScopeAuditLimits,
    pub worktree_path: Option<&'a Path>,
    pub identity: Option<&'a GitIdentity>,
}

impl<'a> ScopeAuditOptions<'a> {
    pub fn new(git: &'a SafeGit, base_sha: &'a str, write_scope: &'a [String]) -> Self {
        Self {
            git,
            base_sha,
            write_scope,
            allow_deletions: false,
            limits: ScopeAuditLimits::default(),
            worktree_path: None,
            identity: None,
        }
    }
}

pub fn scope_allows<S: AsRef<str>>(scope: &[S], path: &str) -> bool {
    scope.iter().any(|rule| {
        let r = rule.as_ref();
        if let Some(prefix) = r.strip_suffix("/**") {
            path == prefix || path.starts_with(&format!("{prefix}/"))
        } else {
            path == r
        }
    })
}

fn check_scope(scope: &[String]) -> Result<Vec<String>, ScopeAuditError> {
    if scope.is_empty() || scope.len() > 64 {
        return Err(ScopeAuditError::new("SCOPE_RULES", None));
    }
    for rule in scope {
        let raw = rule.strip_suffix("/**").unwrap_or(rule.as_str());
        let has_bad_chars = raw
            .chars()
            .any(|c| (c as u32) <= 0x1f || matches!(c, '*' | '?' | '[' | ']' | '{' | '}'));
        if raw.is_empty()
            || raw.starts_with('/')
            || raw.contains('\\')
            || raw.contains("//")
            || has_bad_chars
            || raw
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
        {
            return Err(ScopeAuditError::new("SCOPE_RULES", Some(json!(rule))));
        }
    }
    Ok(scope.to_vec())
}

fn is_protected(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    PROTECTED_PATHS
        .iter()
        .any(|val| lower == *val || lower.starts_with(&format!("{val}/")))
}

fn is_sensitive(path: &str) -> bool {
    let file_name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    if file_name == ".env" || file_name.starts_with(".env.") {
        return true;
    }
    if let Some((stem, ext)) = file_name.rsplit_once('.') {
        if !stem.is_empty() && matches!(ext, "pem" | "key" | "p12" | "p8" | "pfx") {
            return true;
        }
    }
    if matches!(
        file_name.as_str(),
        "id_rsa"
            | "id_rsa.pub"
            | "id_dsa"
            | "id_dsa.pub"
            | "id_ecdsa"
            | "id_ecdsa.pub"
            | "id_ed25519"
            | "id_ed25519.pub"
            | ".netrc"
            | ".npmrc"
            | ".pypirc"
    ) {
        return true;
    }
    file_name.contains("credentials")
}

fn is_combining_mark(c: char) -> bool {
    let u = c as u32;
    (0x0300..=0x036F).contains(&u)
        || (0x1AB0..=0x1AFF).contains(&u)
        || (0x1DC0..=0x1DFF).contains(&u)
        || (0x20D0..=0x20FF).contains(&u)
        || (0xFE20..=0xFE2F).contains(&u)
}

fn unsafe_name(name: &str) -> bool {
    name.bytes().any(|b| b <= 0x1f || b == 0x7f || b == b'\\')
        || name.chars().any(is_combining_mark)
}

fn blob_id(format: &str, bytes: &[u8]) -> String {
    let header = format!("blob {}\0", bytes.len());
    if format == "sha256" {
        let mut hasher = Sha256::new();
        hasher.update(header.as_bytes());
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    } else {
        let mut hasher = Sha1::new();
        hasher.update(header.as_bytes());
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    }
}

fn read_regular(path: &Path, stat: &Metadata, max_bytes: u64) -> Result<Vec<u8>, ScopeAuditError> {
    let path_str = path.to_string_lossy().to_string();
    if metadata_size(stat) > max_bytes {
        return Err(ScopeAuditError::new(
            "SCOPE_UNVERIFIABLE",
            Some(json!({ "reason": "FILE_TOO_LARGE", "path": path_str })),
        ));
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let mut file = options.open(path).map_err(|_| {
        ScopeAuditError::new(
            "SCOPE_UNVERIFIABLE",
            Some(json!({ "reason": "OPEN_FAILED", "path": path_str })),
        )
    })?;
    let opened = file.metadata().map_err(|_| {
        ScopeAuditError::new(
            "SCOPE_UNVERIFIABLE",
            Some(json!({ "reason": "FSTAT_FAILED", "path": path_str })),
        )
    })?;
    if !opened.file_type().is_file()
        || metadata_file_id(&opened) != metadata_file_id(stat)
        || metadata_volume_id(&opened) != metadata_volume_id(stat)
        || metadata_size(&opened) != metadata_size(stat)
    {
        return Err(ScopeAuditError::new(
            "SCOPE_UNVERIFIABLE",
            Some(json!({ "reason": "CONCURRENT_MODIFICATION", "path": path_str })),
        ));
    }
    let mut bytes = vec![0u8; metadata_size(&opened) as usize];
    let mut offset = 0;
    while offset < bytes.len() {
        let n = file.read(&mut bytes[offset..]).map_err(|_| {
            ScopeAuditError::new(
                "SCOPE_UNVERIFIABLE",
                Some(json!({ "reason": "READ_ERROR", "path": path_str })),
            )
        })?;
        if n == 0 {
            break;
        }
        offset += n;
    }
    if offset != bytes.len() {
        return Err(ScopeAuditError::new(
            "SCOPE_UNVERIFIABLE",
            Some(json!({ "reason": "SHORT_READ", "path": path_str })),
        ));
    }
    Ok(bytes)
}

struct BaseEntry {
    mode: String,
    oid: String,
}

struct BaseTree {
    format: String,
    entries: HashMap<String, BaseEntry>,
}

fn base_tree(git: &SafeGit, base_sha: &str) -> Result<BaseTree, ScopeAuditError> {
    let valid_hex = (base_sha.len() == 40 || base_sha.len() == 64)
        && base_sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !valid_hex {
        return Err(ScopeAuditError::new("SCOPE_BASE", Some(json!(base_sha))));
    }
    let format = git
        .run(&["rev-parse", "--show-object-format"])?
        .trim()
        .to_string();
    let expected_len = match format.as_str() {
        "sha1" => 40,
        "sha256" => 64,
        _ => return Err(ScopeAuditError::new("SCOPE_BASE", Some(json!(format)))),
    };
    if base_sha.len() != expected_len {
        return Err(ScopeAuditError::new("SCOPE_BASE", Some(json!(format))));
    }
    let obj_type = git.run(&["cat-file", "-t", base_sha])?.trim().to_string();
    if obj_type != "commit" {
        return Err(ScopeAuditError::new("SCOPE_BASE", Some(json!(base_sha))));
    }

    let ls_tree_out = git.run(&["ls-tree", "-r", "-z", "--full-tree", base_sha])?;
    let mut entries = HashMap::new();
    for record in ls_tree_out.split('\0').filter(|s| !s.is_empty()) {
        let Some((meta_part, path)) = record.split_once('\t') else {
            return Err(ScopeAuditError::new(
                "SCOPE_UNVERIFIABLE",
                Some(json!({ "reason": "BASE_TREE_FORMAT" })),
            ));
        };
        let parts: Vec<&str> = meta_part.split(' ').collect();
        if parts.len() != 3 || parts[0].len() != 6 || path.is_empty() {
            return Err(ScopeAuditError::new(
                "SCOPE_UNVERIFIABLE",
                Some(json!({ "reason": "BASE_TREE_FORMAT" })),
            ));
        }
        let (mode, obj_kind, oid) = (parts[0], parts[1], parts[2]);
        if obj_kind != "blob" || !matches!(mode, "100644" | "100755" | "120000") {
            return Err(ScopeAuditError::new(
                "SCOPE_UNVERIFIABLE",
                Some(json!({ "reason": "BASE_ENTRY_TYPE", "path": path, "mode": mode })),
            ));
        }
        entries.insert(
            path.to_string(),
            BaseEntry {
                mode: mode.to_string(),
                oid: oid.to_string(),
            },
        );
    }

    Ok(BaseTree { format, entries })
}

struct WalkEntry {
    path: String,
    kind: &'static str,
    stat: Option<Metadata>,
}

fn walk(
    identity: &GitIdentity,
    limits: &ScopeAuditLimits,
) -> Result<Vec<WalkEntry>, ScopeAuditError> {
    let root = &identity.work_tree;
    let mut found = Vec::new();
    let mut stack = vec![String::new()];

    while let Some(directory) = stack.pop() {
        let dir_path = if directory.is_empty() {
            root.clone()
        } else {
            root.join(&directory)
        };
        let read_dir = std::fs::read_dir(&dir_path).map_err(|_| {
            ScopeAuditError::new(
                "SCOPE_UNVERIFIABLE",
                Some(json!({
                    "reason": "READDIR",
                    "path": if directory.is_empty() { "." } else { &directory }
                })),
            )
        })?;

        let mut names = Vec::new();
        for entry_res in read_dir {
            let entry = entry_res.map_err(|_| {
                ScopeAuditError::new(
                    "SCOPE_UNVERIFIABLE",
                    Some(json!({
                        "reason": "READDIR",
                        "path": if directory.is_empty() { "." } else { &directory }
                    })),
                )
            })?;
            names.push(entry.file_name().to_string_lossy().to_string());
        }
        names.sort();

        if !directory.is_empty() && names.is_empty() {
            found.push(WalkEntry {
                path: directory,
                kind: "empty_directory",
                stat: None,
            });
            continue;
        }

        for name in names {
            let path = if directory.is_empty() {
                name.clone()
            } else {
                format!("{directory}/{name}")
            };
            let absolute = root.join(&path);
            if found.len() >= limits.max_entries {
                return Err(ScopeAuditError::new(
                    "SCOPE_UNVERIFIABLE",
                    Some(json!({ "reason": "TOO_MANY_ENTRIES" })),
                ));
            }
            let stat = std::fs::symlink_metadata(&absolute).map_err(|_| {
                ScopeAuditError::new(
                    "SCOPE_UNVERIFIABLE",
                    Some(json!({ "reason": "LSTAT", "path": path })),
                )
            })?;

            if directory.is_empty() && name == ".git" {
                let expected = if identity.kind == IdentityKind::Worktree {
                    stat.file_type().is_file() && !stat.file_type().is_symlink()
                } else {
                    stat.file_type().is_dir() && absolute == identity.git_dir
                };
                if !expected {
                    found.push(WalkEntry {
                        path,
                        kind: "git_metadata",
                        stat: Some(stat),
                    });
                }
                continue;
            }

            if stat.file_type().is_dir() {
                found.push(WalkEntry {
                    path: path.clone(),
                    kind: "directory",
                    stat: Some(stat),
                });
                stack.push(path);
            } else {
                let kind = if stat.file_type().is_file() {
                    "file"
                } else if stat.file_type().is_symlink() {
                    "symlink"
                } else {
                    "other"
                };
                found.push(WalkEntry {
                    path,
                    kind,
                    stat: Some(stat),
                });
            }
        }
    }

    Ok(found)
}

fn shape(entries: &[WalkEntry]) -> String {
    entries
        .iter()
        .map(|entry| {
            if let Some(ref st) = entry.stat {
                let mtime_ns = metadata_mtime_ns(st);
                let ctime_ns = metadata_ctime_ns(st);
                format!(
                    "{}\0{}\0{}\0{}\0{}\0{}",
                    entry.path,
                    entry.kind,
                    metadata_file_id(st),
                    metadata_size(st),
                    mtime_ns,
                    ctime_ns
                )
            } else {
                format!("{}\0{}\0\0\0\0", entry.path, entry.kind)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn audit_worktree_scope(
    options: ScopeAuditOptions<'_>,
) -> Result<ScopeAuditReport, ScopeAuditError> {
    if options.limits.max_entries < 1
        || options.limits.max_file_bytes < 1
        || options.limits.max_total_bytes < 1
    {
        return Err(ScopeAuditError::new("SCOPE_OPTIONS", None));
    }
    let scope = check_scope(options.write_scope)?;
    let identity = &options.git.identity;
    verify_identity(identity)?;

    let base = base_tree(options.git, options.base_sha)?;
    let first = walk(identity, &options.limits)?;

    let mut seen = HashSet::new();
    let mut changes: Vec<ScopeChange> = Vec::new();
    let mut violations: Vec<ScopeViolation> = Vec::new();
    let mut total: u64 = 0;

    let mut violate = |code: &str, path: &str, detail: Option<&str>| {
        violations.push(ScopeViolation {
            code: code.to_string(),
            path: path.to_string(),
            detail: detail.map(ToString::to_string),
        });
    };

    let prefix_of_base = |dir: &str| -> bool {
        let prefix = format!("{dir}/");
        base.entries.keys().any(|k| k.starts_with(&prefix))
    };

    for entry in &first {
        let path = &entry.path;
        let before = base.entries.get(path);

        if path.split('/').any(unsafe_name) {
            violate("UNSAFE_PATH", path, None);
        }
        if entry.kind == "git_metadata" {
            violate("GIT_METADATA", path, None);
            continue;
        }
        if path
            .split('/')
            .any(|part| part.eq_ignore_ascii_case(".git"))
        {
            violate("NESTED_GIT_METADATA", path, None);
        }
        if entry.kind == "directory" {
            if before.is_some() {
                changes.push(ScopeChange {
                    path: path.clone(),
                    change: "type_changed".to_string(),
                    kind: "directory".to_string(),
                    mode: None,
                    size: None,
                    sha256: None,
                    ignored: false,
                    in_scope: false,
                });
            }
            continue;
        }
        if entry.kind == "empty_directory" {
            if !prefix_of_base(path) {
                changes.push(ScopeChange {
                    path: path.clone(),
                    change: "added".to_string(),
                    kind: "directory".to_string(),
                    mode: None,
                    size: None,
                    sha256: None,
                    ignored: false,
                    in_scope: false,
                });
            }
            continue;
        }

        seen.insert(path.clone());

        if entry.kind == "other" {
            violate("UNSAFE_FILE_TYPE", path, Some("special_file"));
            changes.push(ScopeChange {
                path: path.clone(),
                change: if before.is_some() {
                    "type_changed"
                } else {
                    "added"
                }
                .to_string(),
                kind: "other".to_string(),
                mode: None,
                size: None,
                sha256: None,
                ignored: false,
                in_scope: false,
            });
            continue;
        }

        if entry.kind == "symlink" {
            let target = std::fs::read_link(identity.work_tree.join(path)).map_err(|_| {
                ScopeAuditError::new(
                    "SCOPE_UNVERIFIABLE",
                    Some(json!({ "reason": "READLINK", "path": path })),
                )
            })?;
            let oid = blob_id(&base.format, target.as_os_str().as_encoded_bytes());
            if let Some(b) = before {
                if b.mode == "120000" && b.oid == oid {
                    continue;
                }
            }
            violate("UNEXPECTED_SYMLINK", path, None);
            let change_kind = match before {
                Some(b) if b.mode == "120000" => "modified",
                Some(_) => "type_changed",
                None => "added",
            };
            changes.push(ScopeChange {
                path: path.clone(),
                change: change_kind.to_string(),
                kind: "symlink".to_string(),
                mode: None,
                size: None,
                sha256: None,
                ignored: false,
                in_scope: false,
            });
            continue;
        }

        let stat = entry.stat.as_ref().ok_or_else(|| {
            ScopeAuditError::new(
                "SCOPE_UNVERIFIABLE",
                Some(json!({ "reason": "MISSING_STAT", "path": path })),
            )
        })?;
        if metadata_links(stat) != 1 {
            violate("UNSAFE_FILE_TYPE", path, Some("hard_link"));
        }
        if (metadata_mode(stat) & SPECIAL_BITS) != 0 {
            violate("UNSAFE_FILE_TYPE", path, Some("special_mode_bits"));
        }
        total += metadata_size(stat);
        if total > options.limits.max_total_bytes {
            return Err(ScopeAuditError::new(
                "SCOPE_UNVERIFIABLE",
                Some(json!({ "reason": "TOTAL_TOO_LARGE" })),
            ));
        }

        let bytes = read_regular(
            &identity.work_tree.join(path),
            stat,
            options.limits.max_file_bytes,
        )?;
        let mode = if (metadata_mode(stat) & 0o111) != 0 {
            "100755"
        } else {
            "100644"
        };
        let oid = blob_id(&base.format, &bytes);
        let sha256 = sha256_hex(&bytes);

        let change_opt = match before {
            None => Some("added"),
            Some(b) if b.mode == "120000" => Some("type_changed"),
            Some(b) if b.oid != oid => Some("modified"),
            Some(b) if b.mode != mode => Some("mode_changed"),
            Some(_) => None,
        };
        if let Some(ch) = change_opt {
            changes.push(ScopeChange {
                path: path.clone(),
                change: ch.to_string(),
                kind: "file".to_string(),
                mode: Some(mode.to_string()),
                size: Some(bytes.len()),
                sha256: Some(sha256),
                ignored: false,
                in_scope: false,
            });
        }
    }

    for (path, before) in &base.entries {
        if !seen.contains(path) {
            changes.push(ScopeChange {
                path: path.clone(),
                change: "deleted".to_string(),
                kind: if before.mode == "120000" {
                    "symlink"
                } else {
                    "file"
                }
                .to_string(),
                mode: None,
                size: None,
                sha256: None,
                ignored: false,
                in_scope: false,
            });
        }
    }

    let second = walk(identity, &options.limits)?;
    if shape(&second) != shape(&first) {
        return Err(ScopeAuditError::new(
            "SCOPE_UNVERIFIABLE",
            Some(json!({ "reason": "CONCURRENT_MODIFICATION" })),
        ));
    }

    let candidates: Vec<&str> = changes
        .iter()
        .filter(|c| c.change != "deleted")
        .map(|c| c.path.as_str())
        .collect();
    let ignored: HashSet<String> = if !candidates.is_empty() {
        let stdin_payload = format!("{}\0", candidates.join("\0")).into_bytes();
        let out = options.git.run_with_options(
            &["check-ignore", "--no-index", "-z", "--stdin"],
            &GitRunOptions {
                input: Some(stdin_payload),
                allow_exit_codes: vec![1],
                config: BTreeMap::new(),
            },
        )?;
        out.split('\0')
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect()
    } else {
        HashSet::new()
    };

    for change in &mut changes {
        change.ignored = ignored.contains(&change.path);
        change.in_scope = scope_allows(&scope, &change.path);
        if is_protected(&change.path) {
            violate("PROTECTED_PATH", &change.path, None);
        }
        if is_sensitive(&change.path) {
            violate("SENSITIVE_PATH", &change.path, None);
        }
        if !change.in_scope {
            violate("OUT_OF_SCOPE", &change.path, None);
        }
        if change.change == "deleted" && !options.allow_deletions {
            violate("DELETION_NOT_ALLOWED", &change.path, None);
        }
    }

    verify_identity(identity)?;

    changes.sort_by(|a, b| a.path.cmp(&b.path));
    let code_order = |code: &str| -> usize {
        VIOLATION_CODES
            .iter()
            .position(|c| *c == code)
            .unwrap_or(VIOLATION_CODES.len())
    };
    violations.sort_by(|a, b| {
        code_order(&a.code)
            .cmp(&code_order(&b.code))
            .then_with(|| a.path.cmp(&b.path))
    });

    let changed_files = changes.iter().map(|c| c.path.clone()).collect();

    Ok(ScopeAuditReport {
        schema: SCOPE_AUDIT_SCHEMA.to_string(),
        ok: violations.is_empty(),
        base_sha: options.base_sha.to_string(),
        head_sha: options.base_sha.to_string(),
        object_format: base.format,
        write_scope: scope,
        changes,
        changed_files,
        violations,
        proves_isolation: false,
    })
}

pub fn assert_scope_clean(report: &ScopeAuditReport) -> Result<&ScopeAuditReport, ScopeAuditError> {
    if report.schema != SCOPE_AUDIT_SCHEMA || !report.ok || !report.violations.is_empty() {
        return Err(ScopeAuditError::new(
            "SCOPE_VIOLATION",
            Some(serde_json::to_value(&report.violations).unwrap_or(Value::Null)),
        ));
    }
    Ok(report)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::safe_git::test_support::{create_git_fixture, fixture_git, GitFixture};
    use crate::safe_git::{create_safe_git, worktree_identity};
    use std::ffi::CString;
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    use std::os::unix::fs::{symlink, PermissionsExt};

    struct AuditSetup {
        fixture: GitFixture,
        git: SafeGit,
    }

    fn setup() -> AuditSetup {
        let fixture = create_git_fixture("task-one");
        let id = worktree_identity(&fixture.repo, &fixture.worktree, &fixture.name).unwrap();
        let git = create_safe_git(id).unwrap();
        AuditSetup { fixture, git }
    }

    fn default_scope() -> Vec<String> {
        vec!["src/one/**".to_string()]
    }

    fn run_audit(s: &AuditSetup) -> ScopeAuditReport {
        let scope = default_scope();
        audit_worktree_scope(ScopeAuditOptions::new(&s.git, &s.fixture.base_sha, &scope)).unwrap()
    }

    fn violation_codes(report: &ScopeAuditReport) -> Vec<String> {
        report
            .violations
            .iter()
            .map(|v| format!("{}:{}", v.code, v.path))
            .collect()
    }

    #[test]
    fn sc_01_an_ignored_write_outside_write_scope_is_detected_and_rejected() {
        let s = setup();
        std::fs::write(
            s.fixture.worktree.join("src").join("one").join("ok.txt"),
            "ok\n",
        )
        .unwrap();
        let bin_dir = s.fixture.worktree.join("node_modules").join(".bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        std::fs::write(bin_dir.join("planted"), "planted\n").unwrap();

        let report = run_audit(&s);
        assert!(!report.ok);
        assert_eq!(
            violation_codes(&report),
            vec!["OUT_OF_SCOPE:node_modules/.bin/planted"]
        );
        let planted = report
            .changes
            .iter()
            .find(|c| c.path == "node_modules/.bin/planted")
            .unwrap();
        assert!(planted.ignored);
        assert!(!planted.in_scope);
        assert_eq!(
            assert_scope_clean(&report).unwrap_err().code,
            "ORCH_M0S_SCOPE_VIOLATION"
        );
    }

    #[test]
    fn sc_02_tracked_modifications_and_untracked_files_are_inventoried_and_scope_checked() {
        let s = setup();
        std::fs::write(
            s.fixture.worktree.join("src").join("one").join("keep.txt"),
            "changed\n",
        )
        .unwrap();
        std::fs::write(
            s.fixture.worktree.join("src").join("one").join("new.txt"),
            "new\n",
        )
        .unwrap();

        let clean = run_audit(&s);
        assert!(clean.ok);
        assert!(assert_scope_clean(&clean).is_ok());

        let summary: Vec<(&str, &str, bool, bool)> = clean
            .changes
            .iter()
            .map(|c| (c.path.as_str(), c.change.as_str(), c.ignored, c.in_scope))
            .collect();
        assert_eq!(
            summary,
            vec![
                ("src/one/keep.txt", "modified", false, true),
                ("src/one/new.txt", "added", false, true),
            ]
        );
        assert_eq!(
            clean.changes[1].sha256.as_deref(),
            Some(sha256_hex("new\n").as_str())
        );
        assert!(!clean.proves_isolation);

        std::fs::write(s.fixture.worktree.join("README.md"), "tampered\n").unwrap();
        assert_eq!(
            violation_codes(&run_audit(&s)),
            vec!["OUT_OF_SCOPE:README.md"]
        );
    }

    #[test]
    fn sc_03_index_tricks_assume_unchanged_skip_worktree_cannot_hide_changes() {
        let s = setup();
        fixture_git(
            &s.fixture.worktree,
            &["update-index", "--assume-unchanged", "README.md"],
        );
        fixture_git(
            &s.fixture.worktree,
            &["update-index", "--skip-worktree", ".orchestor-disposable"],
        );
        std::fs::write(s.fixture.worktree.join("README.md"), "hidden change\n").unwrap();
        std::fs::write(s.fixture.worktree.join(".orchestor-disposable"), "hidden\n").unwrap();

        assert_eq!(
            violation_codes(&run_audit(&s)),
            vec![
                "OUT_OF_SCOPE:.orchestor-disposable",
                "OUT_OF_SCOPE:README.md"
            ]
        );
    }

    #[test]
    fn sc_04_a_provider_edited_gitignore_cannot_hide_out_of_scope_files() {
        let s = setup();
        std::fs::write(
            s.fixture.worktree.join(".gitignore"),
            "node_modules/\n*.log\nsecret-tool\n",
        )
        .unwrap();
        std::fs::write(s.fixture.worktree.join("secret-tool"), "#!/bin/sh\n").unwrap();

        let report = run_audit(&s);
        assert_eq!(
            violation_codes(&report),
            vec!["OUT_OF_SCOPE:.gitignore", "OUT_OF_SCOPE:secret-tool"]
        );
        let secret = report
            .changes
            .iter()
            .find(|c| c.path == "secret-tool")
            .unwrap();
        assert!(secret.ignored);
    }

    #[test]
    fn sc_05_unexpected_symlinks_are_rejected_even_inside_write_scope_unchanged_base_symlinks_are_not(
    ) {
        let s = setup();
        symlink(
            "/etc/hosts",
            s.fixture.worktree.join("src").join("one").join("link"),
        )
        .unwrap();
        let report = run_audit(&s);
        assert_eq!(
            violation_codes(&report),
            vec!["UNEXPECTED_SYMLINK:src/one/link"]
        );
        assert!(!report.changes.iter().any(|c| c.path == "docs/readme-link"));

        let g = setup();
        std::fs::remove_dir_all(g.fixture.worktree.join("src").join("one")).unwrap();
        symlink("/tmp", g.fixture.worktree.join("src").join("one")).unwrap();
        let swapped = run_audit(&g);
        let codes = violation_codes(&swapped);
        assert!(codes.contains(&"UNEXPECTED_SYMLINK:src/one".to_string()));
        assert!(codes.contains(&"DELETION_NOT_ALLOWED:src/one/keep.txt".to_string()));
    }

    #[test]
    fn sc_06_unsafe_file_types_are_rejected_fifo_hard_link_setuid_setgid_bits() {
        let s = setup();
        let pipe_path = s.fixture.worktree.join("src").join("one").join("pipe");
        let c_pipe = CString::new(pipe_path.to_str().unwrap()).unwrap();
        let rc = unsafe { libc::mkfifo(c_pipe.as_ptr(), 0o600) };
        assert_eq!(rc, 0, "mkfifo should succeed");

        let outside = s.fixture.root.join("outside.txt");
        std::fs::write(&outside, "outside\n").unwrap();
        std::fs::hard_link(
            &outside,
            s.fixture.worktree.join("src").join("one").join("hard.txt"),
        )
        .unwrap();

        let special = s.fixture.worktree.join("src").join("one").join("suid");
        std::fs::write(&special, "x").unwrap();
        let _ = std::fs::set_permissions(&special, std::fs::Permissions::from_mode(0o4755));
        if (std::fs::symlink_metadata(&special).unwrap().mode() & 0o4000) == 0 {
            std::fs::set_permissions(&special, std::fs::Permissions::from_mode(0o1755)).unwrap();
        }

        std::fs::set_permissions(
            s.fixture.worktree.join("src").join("one").join("keep.txt"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();

        let report = run_audit(&s);
        let mut details: Vec<String> = report
            .violations
            .iter()
            .map(|v| format!("{}:{}", v.path, v.detail.as_deref().unwrap_or("")))
            .collect();
        details.sort();
        assert_eq!(
            details,
            vec![
                "src/one/hard.txt:hard_link",
                "src/one/pipe:special_file",
                "src/one/suid:special_mode_bits"
            ]
        );
        let keep_change = report
            .changes
            .iter()
            .find(|c| c.path == "src/one/keep.txt")
            .unwrap();
        assert_eq!(keep_change.change, "mode_changed");
    }

    #[test]
    fn sc_07_a_nested_git_directory_inside_write_scope_is_rejected() {
        let s = setup();
        let alt_git = s
            .fixture
            .worktree
            .join("src")
            .join("one")
            .join("alt")
            .join(".git");
        std::fs::create_dir_all(&alt_git).unwrap();
        std::fs::write(alt_git.join("config"), "[core]\n").unwrap();

        let b_dir = s.fixture.worktree.join("src").join("one").join("b");
        std::fs::create_dir_all(&b_dir).unwrap();
        std::fs::write(b_dir.join(".GIT"), "gitdir: /x\n").unwrap();

        assert_eq!(
            violation_codes(&run_audit(&s)),
            vec![
                "NESTED_GIT_METADATA:src/one/alt/.git",
                "NESTED_GIT_METADATA:src/one/alt/.git/config",
                "NESTED_GIT_METADATA:src/one/b/.GIT"
            ]
        );
    }

    #[test]
    fn sc_08_deletions_sensitive_names_and_protected_paths_are_violations() {
        let s = setup();
        std::fs::remove_file(s.fixture.worktree.join("README.md")).unwrap();
        std::fs::write(
            s.fixture.worktree.join("src").join("one").join(".env"),
            "X=1\n",
        )
        .unwrap();
        std::fs::write(s.fixture.worktree.join("AGENTS.md"), "override\n").unwrap();

        assert_eq!(
            violation_codes(&run_audit(&s)),
            vec![
                "PROTECTED_PATH:AGENTS.md",
                "SENSITIVE_PATH:src/one/.env",
                "OUT_OF_SCOPE:AGENTS.md",
                "OUT_OF_SCOPE:README.md",
                "DELETION_NOT_ALLOWED:README.md"
            ]
        );

        let g = setup();
        std::fs::remove_file(g.fixture.worktree.join("src").join("one").join("keep.txt")).unwrap();
        let scope = default_scope();
        let mut opts = ScopeAuditOptions::new(&g.git, &g.fixture.base_sha, &scope);
        opts.allow_deletions = true;
        assert!(audit_worktree_scope(opts).unwrap().ok);
    }

    #[test]
    fn sc_09_unverifiable_states_fail_closed_throw_instead_of_reporting_clean() {
        let s = setup();
        for n in 0..5 {
            std::fs::write(
                s.fixture
                    .worktree
                    .join("src")
                    .join("one")
                    .join(format!("f{n}.txt")),
                "x",
            )
            .unwrap();
        }
        let scope = default_scope();
        {
            let mut opts = ScopeAuditOptions::new(&s.git, &s.fixture.base_sha, &scope);
            opts.limits.max_entries = 4;
            assert_eq!(
                audit_worktree_scope(opts).unwrap_err().code,
                "ORCH_M0S_SCOPE_UNVERIFIABLE"
            );
        }

        std::fs::write(
            s.fixture.worktree.join("src").join("one").join("big.bin"),
            vec![0u8; 2048],
        )
        .unwrap();
        {
            let mut opts = ScopeAuditOptions::new(&s.git, &s.fixture.base_sha, &scope);
            opts.limits.max_file_bytes = 1024;
            assert_eq!(
                audit_worktree_scope(opts).unwrap_err().code,
                "ORCH_M0S_SCOPE_UNVERIFIABLE"
            );
        }

        assert_eq!(
            audit_worktree_scope(ScopeAuditOptions::new(&s.git, &"z".repeat(40), &scope))
                .unwrap_err()
                .code,
            "ORCH_M0S_SCOPE_BASE"
        );
        assert_eq!(
            audit_worktree_scope(ScopeAuditOptions::new(&s.git, &"0".repeat(40), &scope))
                .unwrap_err()
                .code,
            "ORCH_M0S_GIT_FAILED"
        );

        let bad_scopes: &[Vec<String>] = &[
            vec!["../x/**".to_string()],
            vec!["/abs".to_string()],
            vec!["src/*.txt".to_string()],
            vec![],
            vec!["src//x".to_string()],
        ];
        for bad in bad_scopes {
            assert_eq!(
                audit_worktree_scope(ScopeAuditOptions::new(&s.git, &s.fixture.base_sha, bad))
                    .unwrap_err()
                    .code,
                "ORCH_M0S_SCOPE_RULES"
            );
        }

        std::fs::write(
            s.fixture.worktree.join(".git"),
            format!(
                "gitdir: {}\n",
                s.fixture.worktree.join("src").join("one").to_string_lossy()
            ),
        )
        .unwrap();
        assert_eq!(
            audit_worktree_scope(ScopeAuditOptions::new(&s.git, &s.fixture.base_sha, &scope))
                .unwrap_err()
                .code,
            "ORCH_M0S_GITLINK_TAMPERED"
        );
    }

    #[test]
    fn sc_10_one_scope_rule_set_matching_the_engine_semantics() {
        assert!(scope_allows(&["src/one/**"], "src/one"));
        assert!(scope_allows(&["src/one/**"], "src/one/a/b"));
        assert!(!scope_allows(&["src/one/**"], "src/one2/x"));
        assert!(!scope_allows(&["src/one/**"], "src"));
        assert!(scope_allows(&["README.md"], "README.md"));
        assert!(!scope_allows(&["README.md"], "README.md.bak"));
    }
}
