//! File-backed operation history. Revert refuses files changed after the operation.
use crate::{source::project_root, store::Store};
use base64::{Engine, engine::general_purpose::STANDARD};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Version {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Operation {
    pub id: String,
    pub project_id: String,
    pub root: PathBuf,
    pub annotation_ids: Vec<String>,
    pub summary: String,
    pub status: String,
    pub files: Vec<Version>,
    pub verification: serde_json::Value,
    pub created_at: u64,
}
pub fn scoped_file(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let p = Path::new(relative);
    if relative.len() > 500
        || relative.contains('\\')
        || p.is_absolute()
        || p.components().any(|c| !matches!(c, Component::Normal(_)))
        || p.components()
            .any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
    {
        return Err("Ruta de archivo no autorizada".into());
    }
    if !matches!(
        p.extension().and_then(|e| e.to_str()),
        Some(
            "svelte"
                | "html"
                | "css"
                | "scss"
                | "js"
                | "ts"
                | "jsx"
                | "tsx"
                | "vue"
                | "rs"
                | "json"
                | "md"
        )
    ) {
        return Err("Tipo de archivo no autorizado".into());
    }
    let mut full = root.to_path_buf();
    for c in p.components() {
        full.push(c);
        if let Ok(meta) = fs::symlink_metadata(&full)
            && meta.file_type().is_symlink()
        {
            return Err("No se permiten enlaces simbólicos".into());
        }
    }
    let parent = full
        .parent()
        .ok_or("Ruta inválida")?
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !parent.starts_with(root) {
        return Err("Archivo fuera del repositorio".into());
    }
    Ok(full)
}
fn read(root: &Path, path: &str) -> Result<Option<String>, String> {
    let p = scoped_file(root, path)?;
    match fs::metadata(&p) {
        Ok(m) => {
            if !m.is_file() || m.len() > 1024 * 1024 {
                return Err("Archivo no regular o mayor de 1 MiB".into());
            }
            Ok(Some(
                STANDARD.encode(fs::read(p).map_err(|e| e.to_string())?),
            ))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
pub(crate) fn read_text(root: &Path, path: &str) -> Result<Option<String>, String> {
    read(root, path)?
        .map(|s| {
            let bytes = STANDARD.decode(s).map_err(|e| e.to_string())?;
            String::from_utf8(bytes).map_err(|e| e.to_string())
        })
        .transpose()
}
pub(crate) fn write(root: &Path, path: &str, content: &Option<String>) -> Result<(), String> {
    let p = scoped_file(root, path)?;
    if let Some(s) = content {
        let bytes = STANDARD.decode(s).map_err(|e| e.to_string())?;
        let temp = p.with_extension(format!("quimera-{}", uuid::Uuid::new_v4()));
        fs::write(&temp, bytes).map_err(|e| e.to_string())?;
        if let Ok(meta) = fs::metadata(&p) {
            fs::set_permissions(&temp, meta.permissions()).map_err(|e| e.to_string())?;
        }
        if let Err(e) = fs::rename(&temp, &p) {
            let _ = fs::remove_file(&temp);
            return Err(e.to_string());
        }
    } else if p.exists() {
        fs::remove_file(p).map_err(|e| e.to_string())?;
    }
    Ok(())
}
impl Store {
    pub fn operations(&self, project: &str) -> Result<Vec<Operation>, String> {
        self.0.execute_batch("CREATE TABLE IF NOT EXISTS design_operations(id TEXT PRIMARY KEY,project TEXT NOT NULL,data TEXT NOT NULL)").map_err(|e|e.to_string())?;
        let mut q = self
            .0
            .prepare("SELECT data FROM design_operations WHERE project=?1 ORDER BY rowid DESC")
            .map_err(|e| e.to_string())?;
        q.query_map([project], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .map(|r| {
                serde_json::from_str(&r.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
            })
            .collect()
    }
    fn save_operation(&self, o: &Operation) -> Result<(), String> {
        self.0.execute("INSERT INTO design_operations VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET data=excluded.data",params![o.id,o.project_id,serde_json::to_string(o).map_err(|e|e.to_string())?]).map_err(|e|e.to_string())?;
        Ok(())
    }
    pub fn begin_operation(
        &self,
        project: &str,
        root: &Path,
        paths: &[String],
        annotations: Vec<String>,
    ) -> Result<Operation, String> {
        let root = project_root(root)?;
        if paths.is_empty() || paths.len() > 30 {
            return Err("Selecciona entre 1 y 30 archivos exactos".into());
        }
        self.operations(project)?;
        if self
            .operations(project)?
            .iter()
            .any(|o| o.status == "running")
        {
            return Err("Cierra o cancela la operación anterior primero".into());
        }
        let mut files = Vec::new();
        for path in paths {
            if files.iter().any(|v: &Version| v.path == *path) {
                return Err("Archivo duplicado".into());
            }
            let before = read(&root, path)?;
            files.push(Version {
                path: path.clone(),
                before,
                after: None,
            });
        }
        let o = Operation {
            id: uuid::Uuid::new_v4().to_string(),
            project_id: project.into(),
            root,
            annotation_ids: annotations,
            summary: "Edición visual".into(),
            status: "running".into(),
            files,
            verification: serde_json::Value::Null,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs(),
        };
        self.save_operation(&o)?;
        Ok(o)
    }
    pub fn finish_operation(
        &self,
        project: &str,
        id: &str,
        verification: serde_json::Value,
    ) -> Result<Operation, String> {
        let mut o = self
            .operations(project)?
            .into_iter()
            .find(|o| o.id == id)
            .ok_or("Operación no encontrada")?;
        if o.status != "running" {
            return Err("La operación ya está cerrada".into());
        }
        for f in &mut o.files {
            f.after = read(&o.root, &f.path)?;
        }
        o.status = if verification["status"] == "operator_closed" {
            "interrupted"
        } else {
            "recorded"
        }
        .into();
        let before = o.verification["before_capture_id"].clone();
        o.verification = if verification.is_object() {
            verification
        } else {
            serde_json::json!({"result":verification})
        };
        if before.is_string() {
            o.verification["before_capture_id"] = before;
        }
        self.save_operation(&o)?;
        Ok(o)
    }
    pub fn revert_operation(
        &self,
        project: &str,
        id: &str,
        root: &Path,
    ) -> Result<Operation, String> {
        let mut o = self
            .operations(project)?
            .into_iter()
            .find(|o| o.id == id)
            .ok_or("Operación no encontrada")?;
        if o.status != "recorded" || o.root != project_root(root)? {
            return Err("Esta operación no se puede revertir en el proyecto actual".into());
        }
        for f in &o.files {
            if read(&o.root, &f.path)? != f.after {
                return Err(format!(
                    "{} tiene cambios posteriores; no se ha revertido ningún archivo",
                    f.path
                ));
            }
        }
        let mut written: Vec<&Version> = Vec::new();
        for f in &o.files {
            if let Err(e) = write(&o.root, &f.path, &f.before) {
                for old in written.into_iter().rev() {
                    if read(&o.root, &old.path).ok() == Some(old.before.clone()) {
                        let _ = write(&o.root, &old.path, &old.after);
                    }
                }
                return Err(e);
            }
            written.push(f);
        }
        o.status = "reverted".into();
        self.save_operation(&o)?;
        Ok(o)
    }
    pub fn operation_diff(&self, project: &str, id: &str) -> Result<String, String> {
        let o = self
            .operations(project)?
            .into_iter()
            .find(|o| o.id == id)
            .ok_or("Operación no encontrada")?;
        let mut result = String::new();
        for f in o.files {
            if f.before == f.after {
                continue;
            }
            let decode = |s: Option<String>| {
                s.and_then(|s| STANDARD.decode(s).ok())
                    .map(|b| String::from_utf8_lossy(&b).into_owned())
                    .unwrap_or_default()
            };
            let before = decode(f.before);
            let after = decode(f.after);
            result.push_str(&format!("--- a/{}\n+++ b/{}\n", f.path, f.path));
            for l in before.lines() {
                result.push('-');
                result.push_str(l);
                result.push('\n');
            }
            for l in after.lines() {
                result.push('+');
                result.push_str(l);
                result.push('\n');
            }
        }
        Ok(result)
    }
}

impl Store {
    pub fn link_before_capture(
        &self,
        project: &str,
        id: &str,
        capture_id: &str,
    ) -> Result<(), String> {
        if !self.captures(project)?.iter().any(|c| c.id == capture_id) {
            return Err("Captura ajena al proyecto".into());
        }
        let mut operation = self
            .operations(project)?
            .into_iter()
            .find(|o| o.id == id)
            .ok_or("Operación no encontrada")?;
        operation.verification["before_capture_id"] = serde_json::json!(capture_id);
        self.save_operation(&operation)
    }
    pub fn record_visual(
        &self,
        project: &str,
        id: &str,
        capture_id: &str,
        elements: serde_json::Value,
    ) -> Result<Operation, String> {
        let mut operation = self
            .operations(project)?
            .into_iter()
            .find(|o| o.id == id)
            .ok_or("Operación no encontrada")?;
        if operation.status != "recorded" {
            return Err("La misión todavía no ha terminado".into());
        }
        let captures = self.captures(project)?;
        let after = captures
            .iter()
            .find(|c| c.id == capture_id)
            .ok_or("Captura posterior no encontrada")?;
        let before = captures
            .iter()
            .find(|c| Some(c.id.as_str()) == operation.verification["before_capture_id"].as_str());
        let comparison=before.map(|before|serde_json::json!({"comparable":crate::captures::comparable(&before.original,&after.original),"pixels_changed":match (&before.original.screenshot,&after.original.screenshot){(Some(a),Some(b))=>Some(a!=b),_=>None}})).unwrap_or(serde_json::json!({"comparable":false}));
        operation.verification["after_capture_id"] = serde_json::json!(capture_id);
        operation.verification["visual"] = serde_json::json!({"elements":elements,"comparison":comparison,"requires_operator_review":true});
        self.save_operation(&operation)?;
        Ok(operation)
    }
}
