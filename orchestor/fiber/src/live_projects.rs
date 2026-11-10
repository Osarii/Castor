use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::safe_git::{create_safe_git, repository_identity, GitRunOptions};
use crate::worktrees::DISPOSABLE_MARKER;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LiveProject {
    pub id: String,
    pub label: String,
    pub root: PathBuf,
    pub repo_path: PathBuf,
    #[serde(default)]
    pub path: PathBuf,
    pub worktree_root: PathBuf,
    pub head: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

pub type ProjectEntry = LiveProject;

fn is_valid_project_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("project-") else {
        return false;
    };
    rest.len() == 36 && rest.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

fn init_repository(repo_path: &Path) -> Result<(), String> {
    let git_dir = repo_path.join(".git");
    fs::create_dir(&git_dir).map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
    let _ = fs::set_permissions(&git_dir, fs::Permissions::from_mode(0o700));
    for dir in ["objects", "refs", "refs/heads", "refs/tags"] {
        let sub = git_dir.join(dir);
        fs::create_dir(&sub).map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
        let _ = fs::set_permissions(&sub, fs::Permissions::from_mode(0o700));
    }
    let ignorecase = if repo_path.join("readme.md").exists() {
        "\tignorecase = true\n"
    } else {
        ""
    };
    let precompose = if cfg!(target_os = "macos") {
        "\tprecomposeunicode = true\n"
    } else {
        ""
    };
    let config = format!(
        "[core]\n\trepositoryformatversion = 0\n\tfilemode = true\n\tbare = false\n\tlogallrefupdates = true\n{ignorecase}{precompose}"
    );
    write_wx(&git_dir.join("config"), config.as_bytes())
        .map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
    write_wx(&git_dir.join("HEAD"), b"ref: refs/heads/main\n")
        .map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
    Ok(())
}

fn write_wx(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

fn write_0600(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut f = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}

#[derive(Debug, Clone)]
pub struct LiveProjects {
    pub root: PathBuf,
}

impl LiveProjects {
    pub fn new(data_dir: &Path) -> Result<Self, String> {
        let base = if data_dir.exists() {
            fs::canonicalize(data_dir).unwrap_or_else(|_| data_dir.to_path_buf())
        } else {
            data_dir.to_path_buf()
        };
        let root = if base.file_name().and_then(|s| s.to_str()) == Some("live-projects") {
            base
        } else {
            base.join("live-projects")
        };
        fs::create_dir_all(&root).map_err(|e| format!("failed to create projects root: {e}"))?;
        let _ = fs::set_permissions(&root, fs::Permissions::from_mode(0o700));
        let root = fs::canonicalize(&root).unwrap_or(root);
        Ok(Self { root })
    }

    pub fn create(&self, name: &str) -> Result<LiveProject, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() || name.len() > 64 || name.bytes().any(|b| b <= 0x1f || b == 0x7f) {
            return Err("PROJECT_NAME_INVALID".to_string());
        }
        let id = format!("project-{}", Uuid::new_v4());
        let root = self.root.join(&id);
        let repo_path = root.join("repo");
        let worktree_root = root.join("worktrees");

        fs::create_dir_all(&repo_path).map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
        let _ = fs::set_permissions(&root, fs::Permissions::from_mode(0o700));
        let _ = fs::set_permissions(&repo_path, fs::Permissions::from_mode(0o700));
        fs::create_dir_all(&worktree_root).map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
        let _ = fs::set_permissions(&worktree_root, fs::Permissions::from_mode(0o700));

        write_0600(
            &repo_path.join(".orchestor-disposable"),
            DISPOSABLE_MARKER.as_bytes(),
        )
        .map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
        write_0600(&repo_path.join(".gitignore"), b"node_modules/\n")
            .map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
        let pkg = serde_json::json!({
            "name": "orchestor-disposable-task",
            "private": true,
            "type": "module",
            "scripts": {
                "test": "node --test"
            }
        });
        let pkg_text = format!(
            "{}\n",
            serde_json::to_string_pretty(&pkg).unwrap_or_default()
        );
        write_0600(&repo_path.join("package.json"), pkg_text.as_bytes())
            .map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;
        let readme = format!(
            "# {trimmed}\n\nDisposable ORCHESTOR task project. Tests run with `npm test`.\n"
        );
        write_0600(&repo_path.join("README.md"), readme.as_bytes())
            .map_err(|_| "PROJECT_GIT_INIT_FAILED".to_string())?;

        init_repository(&repo_path)?;

        let id_pin =
            repository_identity(&repo_path).map_err(|e| format!("PROJECT_GIT_INIT_FAILED: {e}"))?;
        let git = create_safe_git(id_pin).map_err(|e| format!("PROJECT_GIT_INIT_FAILED: {e}"))?;
        git.run(&["add", "--", "."])
            .map_err(|e| format!("PROJECT_GIT_INIT_FAILED: {e}"))?;
        let mut config = BTreeMap::new();
        config.insert("user.name".to_string(), "ORCHESTOR".to_string());
        config.insert("user.email".to_string(), "orchestor@localhost".to_string());
        git.run_with_options(
            &["commit", "-m", "Initialize disposable task project"],
            &GitRunOptions {
                config,
                ..Default::default()
            },
        )
        .map_err(|e| format!("PROJECT_GIT_INIT_FAILED: {e}"))?;

        self.get(&id)
    }

    pub fn get(&self, id: &str) -> Result<LiveProject, String> {
        if !is_valid_project_id(id) {
            return Err("PROJECT_NOT_FOUND".to_string());
        }
        let root = self.root.join(id);
        let repo_path = root.join("repo");
        let worktree_root = root.join("worktrees");
        if !repo_path.starts_with(&self.root) || !repo_path.join(".orchestor-disposable").exists() {
            return Err("PROJECT_NOT_FOUND".to_string());
        }
        let id_pin =
            repository_identity(&repo_path).map_err(|_| "PROJECT_NOT_CLEAN".to_string())?;
        let git = create_safe_git(id_pin).map_err(|_| "PROJECT_NOT_CLEAN".to_string())?;
        let status = git
            .run(&["status", "--porcelain"])
            .map_err(|_| "PROJECT_NOT_CLEAN".to_string())?;
        let remote = git
            .run(&["remote"])
            .map_err(|_| "PROJECT_NOT_CLEAN".to_string())?;
        if !status.trim().is_empty() || !remote.trim().is_empty() {
            return Err("PROJECT_NOT_CLEAN".to_string());
        }
        let head = git
            .run(&["rev-parse", "HEAD"])
            .map_err(|_| "PROJECT_NOT_CLEAN".to_string())?
            .trim()
            .to_string();

        Ok(LiveProject {
            id: id.to_string(),
            label: id.to_string(),
            root,
            path: repo_path.clone(),
            repo_path,
            worktree_root,
            head,
            status: "AVAILABLE".to_string(),
            reason: None,
        })
    }

    pub fn list(&self) -> Vec<LiveProject> {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let mut projects = Vec::new();
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if !ft.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !is_valid_project_id(&name) {
                continue;
            }
            match self.get(&name) {
                Ok(p) => projects.push(p),
                Err(reason) => {
                    let root = self.root.join(&name);
                    let repo_path = root.join("repo");
                    projects.push(LiveProject {
                        id: name.clone(),
                        label: name,
                        path: repo_path.clone(),
                        repo_path,
                        worktree_root: root.join("worktrees"),
                        root,
                        head: String::new(),
                        status: "UNAVAILABLE".to_string(),
                        reason: Some(reason),
                    });
                }
            }
        }
        projects
    }
}
