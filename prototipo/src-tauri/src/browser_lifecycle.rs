//! Own only the temporary profiles created by this app, never a user's browser.
use castor_design_mode::browser::Browser;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub const IDLE_TIMEOUT: Duration = Duration::from_secs(15 * 60);

pub struct ManagedBrowser {
    browser: Browser,
    guard: ProfileGuard,
    pub last_used: Instant,
}

impl ManagedBrowser {
    pub fn launch(root: &Path, internet: bool) -> Result<Self, String> {
        let directory = root.join(format!("quimera-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let guard = ProfileGuard(directory.canonicalize().map_err(|e| e.to_string())?);
        let browser = if internet {
            Browser::launch_internet(&guard.0)
        } else {
            Browser::launch(&guard.0)
        }?;
        Ok(Self {
            guard,
            browser,
            last_used: Instant::now(),
        })
    }

    pub fn get(&mut self, activity: bool) -> &mut Browser {
        // Background preview polling must not keep an abandoned session alive.
        if activity {
            self.last_used = Instant::now();
        }
        &mut self.browser
    }

    pub fn expired(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.last_used) >= IDLE_TIMEOUT
    }
}

impl Drop for ManagedBrowser {
    fn drop(&mut self) {
        // Kill the group while the root is still identifiable, before Browser::drop reaps it.
        reap(&self.guard.0, false);
    }
}

impl std::ops::Deref for ManagedBrowser {
    type Target = Browser;
    fn deref(&self) -> &Browser {
        &self.browser
    }
}

struct ProfileGuard(PathBuf);

impl Drop for ProfileGuard {
    fn drop(&mut self) {
        reap(&self.0, false);
        // Browser owns removal of its profile; remove the empty launch directory only.
        let _ = std::fs::remove_dir(&self.0);
    }
}

/// Startup recovery is restricted to orphan roots of this user's processes.
pub fn recover(app_data: &Path) {
    for directory in ["design-mode", "internet-browser"] {
        reap(&app_data.join(directory), true);
    }
}

pub fn shutdown(app_data: &Path) {
    for directory in ["design-mode", "internet-browser"] {
        reap(&app_data.join(directory), false);
    }
}

#[cfg(unix)]
fn reap(root: &Path, orphan_only: bool) {
    use std::process::{Command, Stdio};
    let Ok(root) = root.canonicalize() else {
        return;
    };
    let output = match Command::new("ps")
        .args(["-x", "-ww", "-o", "pid=,ppid=,pgid=,args="])
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            log::warn!("No se pudieron inspeccionar los navegadores de Quimera: {error}");
            return;
        }
    };
    if !output.status.success() {
        log::warn!(
            "No se pudieron inspeccionar los navegadores de Quimera: {}",
            output.status
        );
        return;
    }
    let groups: std::collections::HashSet<_> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| owned_root(line, &root, orphan_only, std::process::id()))
        .collect();
    for pid in groups {
        let result = Command::new("kill")
            .args(["-KILL", "--", &format!("-{pid}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !result.is_ok_and(|status| status.success()) {
            log::warn!("No se pudo cerrar el grupo de navegador de Quimera {pid}");
        }
    }
}

#[cfg(not(unix))]
fn reap(_root: &Path, _orphan_only: bool) {
    // shortcut: Windows relies on Browser::drop/taskkill, add Job Objects in design-mode for crash recovery.
}

#[cfg(any(unix, test))]
fn owned_root(line: &str, root: &Path, orphan_only: bool, owner: u32) -> Option<u32> {
    let mut rest = line.trim();
    let mut number = || {
        let end = rest.find(char::is_whitespace)?;
        let value = rest[..end].parse::<u32>().ok()?;
        rest = rest[end..].trim_start();
        Some(value)
    };
    let (pid, parent, group) = (number()?, number()?, number()?);
    if pid <= 1 || group <= 1 || (parent != 1 && (orphan_only || parent != owner)) {
        return None;
    }
    let profile = rest.split_once(" --user-data-dir=")?.1;
    // Paths can contain spaces; helpers follow the profile with another flag.
    let profile = profile.split_once(" --").map_or(profile, |(path, _)| path);
    let profile = profile.strip_suffix(" about:blank").unwrap_or(profile);
    let relative = Path::new(profile).strip_prefix(root).ok()?;
    let parts = relative
        .iter()
        .map(|p| p.to_str())
        .collect::<Option<Vec<_>>>()?;
    let uuid = |part: &str, prefix| {
        part.strip_prefix(prefix)
            .is_some_and(|id| uuid::Uuid::parse_str(id).is_ok_and(|u| u.to_string() == id))
    };
    let managed = match parts.as_slice() {
        [browser] if uuid(browser, "browser-") => {
            root.file_name()?.to_str()?.starts_with("quimera-")
        }
        [launch, browser] if uuid(launch, "quimera-") && uuid(browser, "browser-") => true,
        _ => return None,
    };
    if pid == group {
        (rest.split_whitespace().any(|a| a == "--headless=new")
            && rest
                .split_whitespace()
                .any(|a| a == "--remote-debugging-port=0"))
        .then_some(group)
    } else {
        // After a failed launch the root may already be reaped, leaving helpers in its group.
        let executable = rest.split_once(" --")?.0;
        (managed
            && parent == 1
            && rest.split_whitespace().any(|a| a.starts_with("--type="))
            && ["Chrome", "chrome", "chromium", "Brave"]
                .iter()
                .any(|name| executable.contains(name)))
        .then_some(group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_owned_isolated_orphan_roots_are_recovered() {
        let root = Path::new("/Users/test/Library/Application Support/Quimera/design-mode");
        let profile = format!("{}/browser-{}", root.display(), uuid::Uuid::new_v4());
        let line = |pid, parent, group, profile: &str| {
            format!(
                " {pid} {parent} {group} /Applications/Google Chrome.app/Contents/MacOS/Google Chrome --headless=new --remote-debugging-port=0 --user-data-dir={profile} about:blank"
            )
        };
        assert_eq!(
            owned_root(&line(101, 1, 101, &profile), root, true, 50),
            Some(101)
        );
        assert_eq!(
            owned_root(&line(101, 50, 101, &profile), root, true, 50),
            None
        );
        assert_eq!(
            owned_root(&line(101, 50, 101, &profile), root, false, 50),
            Some(101)
        );
        assert_eq!(
            owned_root(&line(101, 60, 101, &profile), root, false, 50),
            None
        );
        assert_eq!(
            owned_root(&line(102, 1, 101, &profile), root, true, 50),
            None
        );
        for path in [
            "/Users/test/Library/Application Support/Google/Chrome",
            "/tmp/browser-abc",
            &format!("{profile}-extra"),
            &format!("{}/../{profile}", root.display()),
        ] {
            assert_eq!(owned_root(&line(101, 1, 101, path), root, true, 50), None);
        }
        let nested = format!(
            "{}/quimera-{}/browser-{}",
            root.display(),
            uuid::Uuid::new_v4(),
            uuid::Uuid::new_v4()
        );
        assert_eq!(
            owned_root(&line(101, 1, 101, &nested), root, true, 50),
            Some(101)
        );
        assert_eq!(
            owned_root(
                &line(101, 1, 101, &profile).replace("--headless=new", ""),
                root,
                true,
                50
            ),
            None
        );
        let helper = format!(
            "102 1 101 /Applications/Google Chrome Helper --type=renderer --user-data-dir={nested} --lang=es"
        );
        assert_eq!(owned_root(&helper, root, true, 50), Some(101));
        assert_eq!(
            owned_root(&helper.replace(&nested, &profile), root, true, 50),
            None
        );
        assert_eq!(
            owned_root(&helper.replace("102 1", "102 60"), root, false, 50),
            None
        );
    }
}
