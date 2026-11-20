use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};
use chrono::Utc;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::PathBuf,
};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub role: String,
    pub hash: String,
    #[serde(default = "enabled")]
    pub active: bool,
}
fn enabled() -> bool {
    true
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Data {
    pub version: u8,
    pub reports: Vec<Value>,
    #[serde(default)]
    pub users: Vec<User>,
    #[serde(default)]
    pub audit: Vec<Value>,
}
pub struct Store {
    pub path: PathBuf,
    pub data: Data,
    _lock: File,
}
pub fn password_hash(password: &str) -> Result<String, String> {
    if !(12..=128).contains(&password.len()) {
        return Err("La contraseña debe tener entre 12 y 128 bytes".into());
    }
    let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes()).map_err(|_| "Sal inválida")?;
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|p| p.to_string())
        .map_err(|_| "No se pudo proteger la contraseña".into())
}
impl Store {
    pub fn open(path: PathBuf, bootstrap: Option<(String, String)>) -> Result<Self, String> {
        let path = if path.is_absolute() {
            path
        } else {
            std::env::current_dir()
                .map_err(|e| e.to_string())?
                .join(path)
        };
        let parent = path.parent().ok_or("Ruta inválida")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let lock_path = path.with_extension("lock");
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock_path)
            .map_err(|e| e.to_string())?;
        lock.try_lock_exclusive()
            .map_err(|_| "Otro proceso está usando el CRM")?;
        let mut data: Data = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| "JSON inválido; el archivo no se modificó")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data {
                version: 2,
                reports: vec![],
                users: vec![],
                audit: vec![],
            },
            Err(e) => return Err(e.to_string()),
        };
        if ![1, 2].contains(&data.version) {
            return Err("Versión de datos desconocida".into());
        }
        let mut ids = std::collections::HashSet::new();
        for row in &data.reports {
            for field in [
                "id",
                "kind",
                "title",
                "description",
                "steps",
                "expected",
                "version",
                "platform",
                "name",
                "email",
                "status",
                "priority",
                "notes",
                "created_at",
                "updated_at",
            ] {
                if !row[field].is_string() {
                    return Err("Reporte inválido; no se sobrescribirá".into());
                }
            }
            if !ids.insert(row["id"].as_str().unwrap()) {
                return Err("Identificador duplicado".into());
            }
        }
        if data.version == 1 {
            let backup = path.with_extension("v1.backup.json");
            if !backup.exists() {
                fs::copy(&path, &backup).map_err(|e| e.to_string())?;
                private(&backup)?;
            }
            data.version = 2;
        }
        if data.users.is_empty() {
            let (name, password) = bootstrap.ok_or("Configure CRM_BOOTSTRAP_USER y CRM_BOOTSTRAP_PASSWORD para crear la primera cuenta")?;
            if name.trim().is_empty() || name.len() > 80 {
                return Err("Usuario inicial inválido".into());
            }
            data.users.push(User {
                id: Uuid::new_v4().to_string(),
                name,
                role: "admin".into(),
                hash: password_hash(&password)?,
                active: true,
            });
        }
        let s = Self {
            path,
            data,
            _lock: lock,
        };
        s.save()?;
        Ok(s)
    }
    pub fn save(&self) -> Result<(), String> {
        let mut tmp = tempfile::NamedTempFile::new_in(self.path.parent().unwrap())
            .map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut tmp, &self.data).map_err(|e| e.to_string())?;
        tmp.flush()
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        private(tmp.path())?;
        tmp.persist(&self.path).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        File::open(self.path.parent().unwrap())
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn audit(&mut self, actor: &str, action: &str, id: &str) {
        self.data
            .audit
            .push(json!({"actor":actor,"action":action,"target":id,"at":Utc::now().to_rfc3339()}));
    }
}
fn private(path: &std::path::Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
