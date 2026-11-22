//! Content-addressed list cache. A partial update never replaces a valid list.
use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(unix)]
use std::fs::File;

use sha2::{Digest, Sha256};
use thiserror::Error;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::{
    network::{
        NetworkClient, NetworkError, NetworkLimits, PolicyDecision, RequestContext, RequestPolicy,
    },
    privacy::{HostBlocklist, ListError},
};

const MAX_BYTES: u64 = 200 * 1024;
const MAX_PROFILE_BYTES: usize = 16 * 1024;
const MAX_EXCEPTIONS: usize = 256;
const OFFICIAL_SOURCE: &str =
    "https://raw.githubusercontent.com/StevenBlack/hosts/master/data/StevenBlack/hosts";
const CURRENT_LIST: &str = "current";

#[derive(Debug, Error)]
pub enum StoreError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("lista no es UTF-8")]
    InvalidUtf8,
    #[error(transparent)]
    List(#[from] ListError),
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error("servidor de lista devolvió HTTP {0}")]
    HttpStatus(reqwest::StatusCode),
}

/// Almacén local de excepciones de sesión. El perfil se descarta tras reiniciar
/// y solo se escribe cuando el usuario modifica una excepción explícitamente.
pub struct ExceptionProfile {
    path: PathBuf,
}

impl ExceptionProfile {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Aplica únicamente perfiles completos, acotados y válidos. Ante cualquier
    /// corrupción, elimina todas las excepciones para fallar de forma cerrada.
    pub fn apply(&self, list: &HostBlocklist) {
        list.replace_exceptions(self.read_valid().unwrap_or_default());
    }

    pub fn set(&self, list: &HostBlocklist, site: &Url, allowed: bool) -> Result<(), StoreError> {
        list.set_exception(site, allowed);
        self.persist(&list.exception_hosts())
    }

    pub fn revoke_all(&self, list: &HostBlocklist) -> Result<(), StoreError> {
        list.replace_exceptions(HashSet::new());
        self.persist(&HashSet::new())
    }

    fn read_valid(&self) -> Option<HashSet<String>> {
        let metadata = fs::metadata(&self.path).ok()?;
        if metadata.len() as usize > MAX_PROFILE_BYTES {
            return None;
        }
        let bytes = fs::read(&self.path).ok()?;
        if bytes.len() > MAX_PROFILE_BYTES {
            return None;
        }
        let text = std::str::from_utf8(&bytes).ok()?;
        let mut lines = text.lines();
        if lines.next()? != "CASTOR-EXCEPTIONS/1" {
            return None;
        }
        let mut hosts = HashSet::new();
        for line in lines {
            if line.is_empty() || line.len() > 253 || line.trim() != line {
                return None;
            }
            let parsed = Url::parse(&format!("https://{line}/")).ok()?;
            if parsed
                .host_str()
                .is_none_or(|host| !host.eq_ignore_ascii_case(line))
            {
                return None;
            }
            if !hosts.insert(line.to_ascii_lowercase()) {
                return None;
            }
            if hosts.len() > MAX_EXCEPTIONS {
                return None;
            }
        }
        Some(hosts)
    }

    fn persist(&self, hosts: &HashSet<String>) -> Result<(), StoreError> {
        if hosts.len() > MAX_EXCEPTIONS {
            return Err(StoreError::List(ListError::TooManyRules));
        }
        let mut sorted: Vec<_> = hosts.iter().collect();
        sorted.sort();
        let mut bytes = b"CASTOR-EXCEPTIONS/1\n".to_vec();
        for host in sorted {
            let parsed =
                Url::parse(&format!("https://{host}/")).map_err(|_| StoreError::InvalidUtf8)?;
            if parsed
                .host_str()
                .is_none_or(|value| !value.eq_ignore_ascii_case(host))
            {
                return Err(StoreError::InvalidUtf8);
            }
            bytes.extend_from_slice(host.as_bytes());
            bytes.push(b'\n');
        }
        if bytes.len() > MAX_PROFILE_BYTES {
            return Err(StoreError::List(ListError::TooLarge));
        }
        let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temporary = parent.join(format!("exceptions.tmp-{}-{nonce}", std::process::id()));
        let result = (|| -> Result<(), std::io::Error> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            fs::rename(&temporary, &self.path)?;
            sync_directory(parent);
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        Ok(())
    }
}

pub struct BlocklistStore {
    directory: PathBuf,
}

impl BlocklistStore {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    pub fn load(&self) -> Result<(HostBlocklist, Option<String>), StoreError> {
        if !self.directory.exists() {
            return Ok((HostBlocklist::embedded()?, None));
        }
        let mut candidates = Vec::new();
        for entry in fs::read_dir(&self.directory)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_none_or(|extension| extension != "list") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|value| value.to_str()) else {
                continue;
            };
            if stem.len() != 64 || !stem.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                continue;
            }
            let modified = entry.metadata()?.modified().unwrap_or(UNIX_EPOCH);
            candidates.push((modified, path));
        }
        // The marker is committed only after a complete list has been installed.
        // If it is missing, invalid, or points at corrupt data, fall back to a
        // stable scan so older valid lists remain recoverable.
        if let Some(hash) = read_current_hash(&self.directory)
            && let Some((_, path)) = candidates.iter().find(|(_, path)| {
                path.file_stem().and_then(|value| value.to_str()) == Some(hash.as_str())
            })
            && let Some(list) = load_verified(path)
        {
            return Ok((list, Some(hash)));
        }
        candidates.sort_by(|left, right| {
            right
                .0
                .cmp(&left.0)
                .then_with(|| left.1.file_name().cmp(&right.1.file_name()))
        });
        for (_, path) in candidates {
            if let Some(list) = load_verified(&path) {
                let hash = path.file_stem().unwrap().to_string_lossy().into_owned();
                let _ = persist_current_hash(&self.directory, &hash);
                return Ok((list, Some(hash)));
            }
        }
        Ok((HostBlocklist::embedded()?, None))
    }

    /// Carga la lista y aplica el perfil transitorio de excepciones locales.
    pub fn load_with_profile(
        &self,
        profile: &ExceptionProfile,
    ) -> Result<(HostBlocklist, Option<String>), StoreError> {
        let (list, source) = self.load()?;
        profile.apply(&list);
        Ok((list, source))
    }

    pub fn install(&self, bytes: &[u8]) -> Result<String, StoreError> {
        if bytes.len() as u64 > MAX_BYTES {
            return Err(StoreError::List(ListError::TooLarge));
        }
        let text = std::str::from_utf8(bytes).map_err(|_| StoreError::InvalidUtf8)?;
        HostBlocklist::parse(text)?;
        let hash = format!("{:x}", Sha256::digest(bytes));
        fs::create_dir_all(&self.directory)?;
        let target = self.directory.join(format!("{hash}.list"));
        if load_verified(&target).is_some() {
            persist_current_hash(&self.directory, &hash)?;
            return Ok(hash);
        }
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temporary = self
            .directory
            .join(format!("{hash}.tmp-{}-{nonce}", std::process::id()));
        let result = (|| -> Result<(), std::io::Error> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            fs::rename(&temporary, &target)?;
            sync_directory(&self.directory);
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        // The list file is complete and verified before the current-version
        // marker is changed, so interrupted installs preserve the old version.
        if load_verified(&target).is_none() {
            return Err(StoreError::Io(std::io::Error::other(
                "lista instalada inválida",
            )));
        }
        persist_current_hash(&self.directory, &hash)?;
        Ok(hash)
    }

    /// Fetches only the configured source; redirects to other URLs are blocked.
    pub async fn refresh_official(
        &self,
        cancellation: &CancellationToken,
    ) -> Result<String, StoreError> {
        let source = Url::parse(OFFICIAL_SOURCE).expect("static HTTPS source");
        let limits = NetworkLimits {
            max_body_bytes: MAX_BYTES as usize,
            ..NetworkLimits::default()
        };
        let client = NetworkClient::new(limits)?;
        let response = client
            .get_document(OFFICIAL_SOURCE, &ExactSource(&source), cancellation)
            .await?;
        if !response.status.is_success() {
            return Err(StoreError::HttpStatus(response.status));
        }
        self.install(&response.body)
    }
}

fn read_current_hash(directory: &Path) -> Option<String> {
    let path = directory.join(CURRENT_LIST);
    let metadata = fs::metadata(&path).ok()?;
    if metadata.len() != 64 {
        return None;
    }
    let hash = fs::read_to_string(path).ok()?;
    if hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Some(hash.to_ascii_lowercase())
    } else {
        None
    }
}

fn persist_current_hash(directory: &Path, hash: &str) -> Result<(), std::io::Error> {
    let temporary = directory.join(format!("{CURRENT_LIST}.tmp-{}", std::process::id()));
    let target = directory.join(CURRENT_LIST);
    let result = (|| {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(hash.as_bytes())?;
        file.sync_all()?;
        replace_file(&temporary, &target)?;
        sync_directory(directory);
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn replace_file(source: &Path, target: &Path) -> Result<(), std::io::Error> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;

        let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
        let target: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
        // SAFETY: both paths are valid, NUL-terminated UTF-16 buffers that
        // remain alive for the duration of the call.
        let succeeded = unsafe {
            windows_sys::Win32::Storage::FileSystem::MoveFileExW(
                source.as_ptr(),
                target.as_ptr(),
                windows_sys::Win32::Storage::FileSystem::MOVEFILE_REPLACE_EXISTING
                    | windows_sys::Win32::Storage::FileSystem::MOVEFILE_WRITE_THROUGH,
            )
        };
        if succeeded == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(windows))]
    fs::rename(source, target)
}

struct ExactSource<'a>(&'a Url);

impl RequestPolicy for ExactSource<'_> {
    fn decide(&self, context: &RequestContext<'_>) -> PolicyDecision {
        if context.url == self.0 {
            PolicyDecision::Allow
        } else {
            PolicyDecision::Block {
                reason: "redirect fuera de la fuente oficial".into(),
            }
        }
    }
}

fn load_verified(path: &Path) -> Option<HostBlocklist> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.len() > MAX_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    if bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    let expected = path.file_stem()?.to_str()?;
    let actual = format!("{:x}", Sha256::digest(&bytes));
    if !actual.eq_ignore_ascii_case(expected) {
        return None;
    }
    HostBlocklist::parse(std::str::from_utf8(&bytes).ok()?).ok()
}

fn sync_directory(directory: &Path) {
    #[cfg(unix)]
    {
        if let Ok(file) = File::open(directory) {
            let _ = file.sync_all();
        }
    }
    #[cfg(not(unix))]
    {
        let _ = directory;
    }
}
