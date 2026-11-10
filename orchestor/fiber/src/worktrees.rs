use crate::contracts::is_git_sha;
use crate::safe_git::{
    assert_same_pin, create_safe_git, is_inside, repository_identity, restore_worktree_identity,
    serialize_identity, worktree_identity, GitIdentity, SafeGit, SafeGitError, SerializedIdentity,
};
use serde::{Deserialize, Serialize};
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code}")]
pub struct WorktreeError {
    pub code: String,
}

impl WorktreeError {
    pub fn boundary(short_code: &str) -> Self {
        Self {
            code: format!("ORCH_M05B1_{short_code}"),
        }
    }

    pub fn from_safe_git(err: SafeGitError) -> Self {
        if err.code == "ORCH_M0S_GIT_IDENTITY" {
            Self::boundary("DISPOSABLE_BOUNDARY")
        } else {
            Self { code: err.code }
        }
    }
}

pub const DISPOSABLE_MARKER: &str = "orchestor-disposable-v1\n";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvisionedWorktree {
    pub path: PathBuf,
    #[serde(default)]
    pub worktree_path: PathBuf,
    pub branch: String,
    pub base_sha: String,
    pub git_identity: SerializedIdentity,
    #[serde(default)]
    pub identity: SerializedIdentity,
}

pub struct VerifiedDisposableRepo {
    pub root: PathBuf,
    pub repository: PathBuf,
    pub repo_root: PathBuf,
    pub worktrees: PathBuf,
    pub git: SafeGit,
    pub head_sha: String,
}

pub struct DisposableRepoOptions<'a> {
    pub repo: &'a Path,
    pub disposable_root: &'a Path,
    pub worktree_root: &'a Path,
    pub base_sha: &'a str,
    pub pinned: Option<&'a GitIdentity>,
    pub marker_file: Option<String>,
}

pub struct StateFileOptions<'a> {
    pub state_file: &'a Path,
    pub disposable_root: &'a Path,
    pub repo: &'a Path,
    pub worktree_root: &'a Path,
    pub create: bool,
}

pub struct ProvisionWorktreeOptions<'a> {
    pub repo: &'a Path,
    pub disposable_root: &'a Path,
    pub worktree_root: &'a Path,
    pub task_id: &'a str,
    pub base_sha: &'a str,
    pub pinned: Option<&'a GitIdentity>,
}

fn has_dotdot_or_curdir(path: &Path) -> bool {
    path.components()
        .any(|c| matches!(c, Component::CurDir | Component::ParentDir))
}

fn physical(path: &Path, must_exist: bool) -> Result<PathBuf, WorktreeError> {
    if !path.is_absolute() || has_dotdot_or_curdir(path) {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    let meta = std::fs::symlink_metadata(path).ok();
    let existing = if must_exist || meta.is_some() {
        path.to_path_buf()
    } else {
        path.parent()
            .ok_or_else(|| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?
            .to_path_buf()
    };

    if std::fs::symlink_metadata(&existing).is_err() {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }

    let mut current = existing.clone();
    loop {
        let st = std::fs::symlink_metadata(&current)
            .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
        if st.file_type().is_symlink() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
        let Some(parent) = current.parent() else {
            break;
        };
        if parent == current {
            break;
        }
        current = parent.to_path_buf();
    }

    let canonical = std::fs::canonicalize(&existing)
        .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
    if canonical != existing {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }

    if must_exist || meta.is_some() {
        Ok(canonical)
    } else {
        let file_name = path
            .file_name()
            .ok_or_else(|| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
        Ok(canonical.join(file_name))
    }
}

fn repository_git(repo: &Path, pinned: Option<&GitIdentity>) -> Result<SafeGit, WorktreeError> {
    if let Some(pin) = pinned {
        create_safe_git(pin.clone()).map_err(WorktreeError::from_safe_git)
    } else {
        let id = repository_identity(repo).map_err(WorktreeError::from_safe_git)?;
        create_safe_git(id).map_err(WorktreeError::from_safe_git)
    }
}

pub fn assert_disposable_repository(
    opts: DisposableRepoOptions<'_>,
) -> Result<VerifiedDisposableRepo, WorktreeError> {
    let root = physical(opts.disposable_root, true)?;
    let repository = physical(opts.repo, true)?;
    let worktrees = physical(opts.worktree_root, false)?;

    if let Some(pin) = opts.pinned {
        if pin.work_tree != repository {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
    }

    let marker = std::fs::read_to_string(repository.join(".orchestor-disposable"))
        .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;

    if !is_inside(&root, &repository)
        || !is_inside(&root, &worktrees)
        || repository == worktrees
        || is_inside(&repository, &worktrees)
        || is_inside(&worktrees, &repository)
        || !is_git_sha(opts.base_sha)
        || marker != "orchestor-disposable-v1\n"
    {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }

    let client = repository_git(&repository, opts.pinned)?;
    let toplevel = client
        .run(&["rev-parse", "--show-toplevel"])
        .map_err(WorktreeError::from_safe_git)?;
    let head = client
        .run(&["rev-parse", "HEAD"])
        .map_err(WorktreeError::from_safe_git)?;
    let porcelain = client
        .run(&["status", "--porcelain"])
        .map_err(WorktreeError::from_safe_git)?;
    let remote = client
        .run(&["remote"])
        .map_err(WorktreeError::from_safe_git)?;

    if Path::new(toplevel.trim()) != repository
        || head.trim() != opts.base_sha
        || !porcelain.trim().is_empty()
        || !remote.trim().is_empty()
    {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }

    Ok(VerifiedDisposableRepo {
        root,
        repo_root: repository.clone(),
        repository,
        worktrees,
        git: client,
        head_sha: head.trim().to_string(),
    })
}

pub fn assert_state_file(opts: StateFileOptions<'_>) -> Result<PathBuf, WorktreeError> {
    let root = physical(opts.disposable_root, true)?;
    let repository = physical(opts.repo, true)?;
    let worktrees = physical(opts.worktree_root, false)?;

    if !opts.state_file.is_absolute() || has_dotdot_or_curdir(opts.state_file) {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    let file = opts.state_file.to_path_buf();
    let file_stat = std::fs::symlink_metadata(&file).ok();

    let mut current = if file_stat.is_some() {
        file.clone()
    } else {
        file.parent()
            .ok_or_else(|| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?
            .to_path_buf()
    };
    while std::fs::symlink_metadata(&current).is_err() {
        current = current
            .parent()
            .ok_or_else(|| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?
            .to_path_buf();
    }
    loop {
        let st = std::fs::symlink_metadata(&current)
            .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
        if st.file_type().is_symlink() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
        let Some(parent) = current.parent() else {
            break;
        };
        if parent == current {
            break;
        }
        current = parent.to_path_buf();
    }

    if (!opts.create && file_stat.is_none())
        || file_stat
            .as_ref()
            .map(|s| !s.file_type().is_file())
            .unwrap_or(false)
        || !is_inside(&root, &file)
        || is_inside(&repository, &file)
        || is_inside(&worktrees, &file)
    {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }

    if opts.create {
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
            let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
        }
    }

    Ok(file)
}

pub fn head_sha(repo: &Path) -> Result<String, WorktreeError> {
    let client = repository_git(repo, None)?;
    let sha = client
        .run(&["rev-parse", "HEAD"])
        .map_err(WorktreeError::from_safe_git)?
        .trim()
        .to_string();
    if !is_git_sha(&sha) {
        return Err(WorktreeError::boundary("GIT_SHA"));
    }
    Ok(sha)
}

pub fn head_sha_from_identity(identity: &GitIdentity) -> Result<String, WorktreeError> {
    let client = create_safe_git(identity.clone()).map_err(WorktreeError::from_safe_git)?;
    let sha = client
        .run(&["rev-parse", "HEAD"])
        .map_err(WorktreeError::from_safe_git)?
        .trim()
        .to_string();
    if !is_git_sha(&sha) {
        return Err(WorktreeError::boundary("GIT_SHA"));
    }
    Ok(sha)
}

pub fn is_valid_task_id(task_id: &str) -> bool {
    let len = task_id.len();
    if !(1..=64).contains(&len) {
        return false;
    }
    let mut chars = task_id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub fn provision_worktree(
    opts: ProvisionWorktreeOptions<'_>,
) -> Result<ProvisionedWorktree, WorktreeError> {
    let verified = assert_disposable_repository(DisposableRepoOptions {
        repo: opts.repo,
        disposable_root: opts.disposable_root,
        worktree_root: opts.worktree_root,
        base_sha: opts.base_sha,
        pinned: opts.pinned,
        marker_file: None,
    })?;

    if !is_valid_task_id(opts.task_id) {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }

    let path = verified.worktrees.join(opts.task_id);
    if !is_inside(&verified.worktrees, &path) || path.exists() {
        return Err(WorktreeError::boundary("WORKTREE_EXISTS"));
    }

    std::fs::create_dir_all(&verified.worktrees)
        .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
    let _ = std::fs::set_permissions(&verified.worktrees, std::fs::Permissions::from_mode(0o700));

    let branch = format!("task/{}", opts.task_id);
    let path_str = path
        .to_str()
        .ok_or_else(|| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;

    verified
        .git
        .run(&["worktree", "add", "-b", &branch, path_str, opts.base_sha])
        .map_err(WorktreeError::from_safe_git)?;

    let identity = worktree_identity(&verified.repository, &path, opts.task_id)
        .map_err(WorktreeError::from_safe_git)?;
    if let Some(pin) = opts.pinned {
        assert_same_pin(&identity, pin).map_err(WorktreeError::from_safe_git)?;
    }
    let git_identity = serialize_identity(&identity).map_err(WorktreeError::from_safe_git)?;

    Ok(ProvisionedWorktree {
        worktree_path: path.clone(),
        path,
        branch,
        base_sha: opts.base_sha.to_string(),
        identity: git_identity.clone(),
        git_identity,
    })
}

/// Builds the canonical worktree name `task-<id>-<agente>` (or `<task_id>-<agente>` if `task_id` already starts with `task-`).
pub fn agent_worktree_name(task_id: &str, agent: &str) -> Result<String, WorktreeError> {
    if task_id.is_empty() || agent.is_empty() {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    let name = if task_id.starts_with("task-") {
        format!("{task_id}-{agent}")
    } else {
        format!("task-{task_id}-{agent}")
    };
    if !is_valid_task_id(&name) {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    Ok(name)
}

/// Builds the canonical candidate worktree name `task-<id>-candidate-<cycle>`.
pub fn candidate_worktree_name(task_id: &str, cycle: usize) -> Result<String, WorktreeError> {
    if task_id.is_empty() {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    let name = if task_id.starts_with("task-") {
        format!("{task_id}-candidate-{cycle}")
    } else {
        format!("task-{task_id}-candidate-{cycle}")
    };
    if !is_valid_task_id(&name) {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    Ok(name)
}

/// Provisions a `task-<id>-<agente>` worktree and returns its pinned identity.
pub fn provision_agent_worktree(
    repo: &Path,
    disposable_root: &Path,
    worktree_root: &Path,
    task_id: &str,
    agent: &str,
    base_sha: &str,
    pinned: Option<&GitIdentity>,
) -> Result<ProvisionedWorktree, WorktreeError> {
    let name = agent_worktree_name(task_id, agent)?;
    provision_worktree(ProvisionWorktreeOptions {
        repo,
        disposable_root,
        worktree_root,
        task_id: &name,
        base_sha,
        pinned,
    })
}

fn remove_packed_ref(repository: &Path, target_ref: &str) -> Result<(), WorktreeError> {
    let packed_refs_path = repository.join(".git").join("packed-refs");
    if !packed_refs_path.exists() {
        return Ok(());
    }
    let content = match std::fs::read_to_string(&packed_refs_path) {
        Ok(c) => c,
        Err(_) => return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY")),
    };

    if !content
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some(target_ref))
    {
        return Ok(());
    }

    let mut new_lines = Vec::new();
    let mut skip_next_peel = false;
    for line in content.lines() {
        if line.starts_with('^') {
            if skip_next_peel {
                skip_next_peel = false;
                continue;
            }
            new_lines.push(line);
            continue;
        }
        skip_next_peel = false;
        let mut parts = line.split_whitespace();
        let _sha = parts.next();
        let ref_name = parts.next();
        if ref_name == Some(target_ref) {
            skip_next_peel = true;
            continue;
        }
        new_lines.push(line);
    }

    let temp_name = format!("packed-refs.tmp.{}", uuid::Uuid::new_v4());
    let temp_path = repository.join(".git").join(temp_name);
    let mut new_content = new_lines.join("\n");
    if !new_content.is_empty() {
        new_content.push('\n');
    }
    std::fs::write(&temp_path, new_content.as_bytes())
        .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
    std::fs::rename(&temp_path, &packed_refs_path)
        .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;

    let verify_content = std::fs::read_to_string(&packed_refs_path)
        .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
    if verify_content
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some(target_ref))
    {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    Ok(())
}

/// Safely removes a provisioned worktree (`<worktree_root>/<name>`) and its repository metadata (`<repo>/.git/worktrees/<name>`).
pub fn cleanup_worktree(
    repo: &Path,
    worktree_root: &Path,
    name: &str,
) -> Result<(), WorktreeError> {
    if !is_valid_task_id(name) {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    let repository = physical(repo, true)?;
    let worktrees = physical(worktree_root, false)?;

    if repository == worktrees
        || is_inside(&worktrees, &repository)
        || is_inside(&repository, &worktrees)
    {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }

    let wt_path = worktrees.join(name);
    if !is_inside(&worktrees, &wt_path) {
        return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
    }
    if let Ok(meta) = std::fs::symlink_metadata(&wt_path) {
        if meta.file_type().is_symlink() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
        std::fs::remove_dir_all(&wt_path)
            .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
        if wt_path.exists() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
    }

    let git_wt_dir = repository.join(".git").join("worktrees").join(name);
    if let Ok(meta) = std::fs::symlink_metadata(&git_wt_dir) {
        if meta.file_type().is_symlink() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
        std::fs::remove_dir_all(&git_wt_dir)
            .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
        if git_wt_dir.exists() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
    }

    let target_ref = format!("refs/heads/task/{name}");

    let _ = std::process::Command::new(crate::safe_git::GIT_BINARY)
        .current_dir(&repository)
        .args(["update-ref", "-d", &target_ref])
        .output();

    let branch_ref = repository
        .join(".git")
        .join("refs")
        .join("heads")
        .join("task")
        .join(name);
    if let Ok(meta) = std::fs::symlink_metadata(&branch_ref) {
        if meta.file_type().is_symlink() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
        std::fs::remove_file(&branch_ref)
            .map_err(|_| WorktreeError::boundary("DISPOSABLE_BOUNDARY"))?;
        if branch_ref.exists() {
            return Err(WorktreeError::boundary("DISPOSABLE_BOUNDARY"));
        }
    }

    remove_packed_ref(&repository, &target_ref)?;

    Ok(())
}

/// Cleans up a `task-<id>-<agente>` worktree.
pub fn cleanup_agent_worktree(
    repo: &Path,
    worktree_root: &Path,
    task_id: &str,
    agent: &str,
) -> Result<(), WorktreeError> {
    let name = agent_worktree_name(task_id, agent)?;
    cleanup_worktree(repo, worktree_root, &name)
}

/// Re-loads a worktree identity persisted at provisioning and binds it to the engine's paths.
pub fn restore_pinned_worktree(
    record: &SerializedIdentity,
    repo: &Path,
    worktree: &Path,
    name: &str,
) -> Result<GitIdentity, SafeGitError> {
    restore_worktree_identity(record, repo, worktree, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safe_git::test_support::fixture_git;
    use crate::safe_git::verify_identity;
    use std::os::unix::fs::symlink;
    use tempfile::TempDir;

    struct DisposableFixture {
        _temp: TempDir,
        root: PathBuf,
        repo: PathBuf,
        worktree_root: PathBuf,
        state_file: PathBuf,
        base_sha: String,
    }

    fn create_disposable_fixture() -> DisposableFixture {
        let temp = TempDir::new().unwrap();
        let root = std::fs::canonicalize(temp.path()).unwrap();
        let repo = root.join("repo");
        let worktree_root = root.join("worktrees");
        let state_file = root.join("state").join("engine.db");

        std::fs::create_dir_all(&repo).unwrap();
        fixture_git(&repo, &["init", "-q"]);
        std::fs::write(repo.join("README.md"), "fixture\n").unwrap();
        std::fs::write(
            repo.join(".orchestor-disposable"),
            "orchestor-disposable-v1\n",
        )
        .unwrap();
        fixture_git(&repo, &["add", "README.md", ".orchestor-disposable"]);
        fixture_git(
            &repo,
            &[
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "user.name=Test",
                "commit",
                "-qm",
                "fixture",
            ],
        );
        let base_sha = head_sha(&repo).expect("head sha");

        DisposableFixture {
            _temp: temp,
            root,
            repo,
            worktree_root,
            state_file,
            base_sha,
        }
    }

    #[test]
    fn provisions_and_cleans_up_agent_worktrees_task_id_agent() {
        let f = create_disposable_fixture();
        let wt = provision_agent_worktree(
            &f.repo,
            &f.root,
            &f.worktree_root,
            "006",
            "codex",
            &f.base_sha,
            None,
        )
        .expect("provision agent worktree");

        assert_eq!(wt.path, f.worktree_root.join("task-006-codex"));
        assert_eq!(wt.branch, "task/task-006-codex");
        assert!(wt.path.exists());

        let restored =
            restore_pinned_worktree(&wt.git_identity, &f.repo, &wt.path, "task-006-codex")
                .expect("restore identity");
        assert!(verify_identity(&restored).unwrap());

        // Duplicate provisioning of the same worktree fails
        let dup = provision_agent_worktree(
            &f.repo,
            &f.root,
            &f.worktree_root,
            "006",
            "codex",
            &f.base_sha,
            None,
        )
        .unwrap_err();
        assert_eq!(dup.code, "ORCH_M05B1_WORKTREE_EXISTS");

        // Cleanup removes the worktree and its metadata so it can be cleanly removed
        cleanup_agent_worktree(&f.repo, &f.worktree_root, "006", "codex")
            .expect("cleanup agent worktree");
        assert!(!wt.path.exists());
        assert!(!f
            .repo
            .join(".git")
            .join("worktrees")
            .join("task-006-codex")
            .exists());
    }

    #[test]
    fn rejects_symlinked_disposable_repository_and_nested_worktree_roots() {
        let f = create_disposable_fixture();
        let external = create_disposable_fixture();
        let alias = f.root.join("repo-alias");
        symlink(&external.repo, &alias).unwrap();

        let err = provision_worktree(ProvisionWorktreeOptions {
            repo: &alias,
            disposable_root: &f.root,
            worktree_root: &f.worktree_root,
            task_id: "first-task",
            base_sha: &external.base_sha,
            pinned: None,
        })
        .unwrap_err();
        assert_eq!(err.code, "ORCH_M05B1_DISPOSABLE_BOUNDARY");

        // Rejects worktree root nested in the primary repository
        let err_nested = provision_worktree(ProvisionWorktreeOptions {
            repo: &f.repo,
            disposable_root: &f.root,
            worktree_root: &f.repo,
            task_id: "first-task",
            base_sha: &f.base_sha,
            pinned: None,
        })
        .unwrap_err();
        assert_eq!(err_nested.code, "ORCH_M05B1_DISPOSABLE_BOUNDARY");
    }

    #[test]
    fn state_files_stay_inside_disposable_root_and_reject_symlinked_paths() {
        let f = create_disposable_fixture();
        let outside = f
            .root
            .parent()
            .unwrap()
            .join("outside-dir")
            .join("engine.db");

        assert_eq!(
            assert_state_file(StateFileOptions {
                state_file: &outside,
                disposable_root: &f.root,
                repo: &f.repo,
                worktree_root: &f.worktree_root,
                create: true,
            })
            .unwrap_err()
            .code,
            "ORCH_M05B1_DISPOSABLE_BOUNDARY"
        );

        let alias = f.root.join("state-alias");
        symlink(&f.root, &alias).unwrap();
        let through_alias = alias.join("engine.db");
        assert_eq!(
            assert_state_file(StateFileOptions {
                state_file: &through_alias,
                disposable_root: &f.root,
                repo: &f.repo,
                worktree_root: &f.worktree_root,
                create: true,
            })
            .unwrap_err()
            .code,
            "ORCH_M05B1_DISPOSABLE_BOUNDARY"
        );

        let valid = assert_state_file(StateFileOptions {
            state_file: &f.state_file,
            disposable_root: &f.root,
            repo: &f.repo,
            worktree_root: &f.worktree_root,
            create: true,
        })
        .expect("valid state file");
        assert_eq!(valid, f.state_file);
    }

    #[test]
    fn cleanup_worktree_rejects_invalid_task_names() {
        let f = create_disposable_fixture();
        for bad_name in [
            "..",
            "a/b",
            "",
            "TASK-UPPERCASE",
            "Task",
            "task_under",
            "/root",
        ] {
            let err = cleanup_worktree(&f.repo, &f.worktree_root, bad_name).unwrap_err();
            assert_eq!(
                err.code, "ORCH_M05B1_DISPOSABLE_BOUNDARY",
                "name {bad_name} must be rejected"
            );
        }
    }

    #[test]
    fn cleanup_worktree_rejects_worktree_root_equal_or_ancestor_or_inside_repo() {
        let f = create_disposable_fixture();

        // 1. worktree_root == repo
        let err_equal = cleanup_worktree(&f.repo, &f.repo, "task-test").unwrap_err();
        assert_eq!(err_equal.code, "ORCH_M05B1_DISPOSABLE_BOUNDARY");

        // 2. worktree_root is ancestor of repo (f.root contains f.repo)
        let err_ancestor = cleanup_worktree(&f.repo, &f.root, "task-test").unwrap_err();
        assert_eq!(err_ancestor.code, "ORCH_M05B1_DISPOSABLE_BOUNDARY");

        // 3. repo is ancestor of worktree_root (worktree_root inside repo)
        let inside_repo = f.repo.join("nested-worktrees");
        std::fs::create_dir_all(&inside_repo).unwrap();
        let err_inside = cleanup_worktree(&f.repo, &inside_repo, "task-test").unwrap_err();
        assert_eq!(err_inside.code, "ORCH_M05B1_DISPOSABLE_BOUNDARY");
    }

    #[test]
    fn cleanup_worktree_removes_ref_from_packed_refs() {
        let f = create_disposable_fixture();
        let wt = provision_worktree(ProvisionWorktreeOptions {
            repo: &f.repo,
            disposable_root: &f.root,
            worktree_root: &f.worktree_root,
            task_id: "task-packed-ref",
            base_sha: &f.base_sha,
            pinned: None,
        })
        .expect("provision worktree");

        assert!(wt.path.exists());
        let loose_ref = f
            .repo
            .join(".git")
            .join("refs")
            .join("heads")
            .join("task")
            .join("task-packed-ref");
        assert!(loose_ref.exists());

        // Pack all refs into .git/packed-refs
        fixture_git(&f.repo, &["pack-refs", "--all"]);
        let packed_refs_file = f.repo.join(".git").join("packed-refs");
        assert!(packed_refs_file.exists());
        let packed_content = std::fs::read_to_string(&packed_refs_file).unwrap();
        assert!(
            packed_content.contains("refs/heads/task/task-packed-ref"),
            "packed-refs must contain the task branch before cleanup"
        );

        // Perform cleanup
        cleanup_worktree(&f.repo, &f.worktree_root, "task-packed-ref")
            .expect("cleanup worktree with packed ref");

        assert!(!wt.path.exists(), "worktree dir must be deleted");
        assert!(
            !f.repo
                .join(".git")
                .join("worktrees")
                .join("task-packed-ref")
                .exists(),
            "git worktrees dir must be deleted"
        );
        assert!(!loose_ref.exists(), "loose ref must not exist");

        let packed_after = std::fs::read_to_string(&packed_refs_file).unwrap();
        assert!(
            !packed_after.contains("refs/heads/task/task-packed-ref"),
            "packed-refs must no longer contain the task branch"
        );
    }

    #[test]
    fn cleanup_worktree_preserves_external_directory_targeted_by_internal_symlink() {
        let f = create_disposable_fixture();
        let wt = provision_worktree(ProvisionWorktreeOptions {
            repo: &f.repo,
            disposable_root: &f.root,
            worktree_root: &f.worktree_root,
            task_id: "task-symlink-target",
            base_sha: &f.base_sha,
            pinned: None,
        })
        .expect("provision worktree");

        // External directory outside the worktree (and outside worktree_root)
        let external_dir = f.root.join("external-important-data");
        std::fs::create_dir_all(&external_dir).unwrap();
        let payload_file = external_dir.join("critical.txt");
        std::fs::write(&payload_file, "precious content that must not be deleted\n").unwrap();

        // Symlink inside the worktree pointing to external_dir
        let link_inside_tree = wt.path.join("external-symlink");
        symlink(&external_dir, &link_inside_tree).unwrap();
        assert!(link_inside_tree.exists());
        assert_eq!(
            std::fs::read_to_string(link_inside_tree.join("critical.txt")).unwrap(),
            "precious content that must not be deleted\n"
        );

        // Call cleanup
        cleanup_worktree(&f.repo, &f.worktree_root, "task-symlink-target")
            .expect("cleanup worktree with internal symlink");

        // Worktree itself is deleted
        assert!(!wt.path.exists(), "worktree must be deleted");

        // External directory and its files are COMPLETELY UNTOUCHED
        assert!(external_dir.exists(), "external dir must still exist");
        assert!(
            payload_file.exists(),
            "file inside external dir must still exist"
        );
        assert_eq!(
            std::fs::read_to_string(&payload_file).unwrap(),
            "precious content that must not be deleted\n"
        );
    }
}
