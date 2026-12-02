use crate::inspection::Element;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Annotation {
    pub id: String,
    pub project_id: String,
    pub session_id: String,
    pub page_url: String,
    pub element: Element,
    pub comment: String,
    pub status: String,
    pub created_at: u64,
    pub updated_at: u64,
}
pub struct Store(pub(crate) Connection);
impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        #[cfg(unix)]
        {
            use std::{fs, os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}};
            if let Some(padre) = path.parent().filter(|p| !p.as_os_str().is_empty() && !p.exists()) {
                fs::DirBuilder::new().recursive(true).mode(0o700).create(padre).map_err(|e| e.to_string())?;
            }
            let archivo = fs::OpenOptions::new().write(true).create(true).truncate(false).mode(0o600)
                .open(path).map_err(|e| e.to_string())?;
            archivo.set_permissions(fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
            for sufijo in ["-wal", "-shm"] {
                let mut auxiliar = path.as_os_str().to_os_string();
                auxiliar.push(sufijo);
                match fs::set_permissions(Path::new(&auxiliar), fs::Permissions::from_mode(0o600)) {
                    Ok(()) => {},
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
                    Err(e) => return Err(e.to_string()),
                }
            }
        }
        let c = Connection::open(path).map_err(|e| e.to_string())?;
        c.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS design_annotations(id TEXT PRIMARY KEY, project TEXT NOT NULL, data TEXT NOT NULL);").map_err(|e|e.to_string())?;
        Ok(Self(c))
    }
    pub fn create(
        &self,
        project: &str,
        session: &str,
        url: &str,
        element: Element,
        comment: &str,
    ) -> Result<Annotation, String> {
        if project.trim().is_empty()
            || project.len() > 200
            || comment.trim().is_empty()
            || comment.len() > 8000
        {
            return Err("Proyecto o comentario inválido".into());
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs();
        let a = Annotation {
            id: uuid::Uuid::new_v4().to_string(),
            project_id: project.into(),
            session_id: session.into(),
            page_url: url.into(),
            element,
            comment: comment.trim().into(),
            status: "pending".into(),
            created_at: now,
            updated_at: now,
        };
        self.save(&a)?;
        Ok(a)
    }
    fn save(&self, a: &Annotation) -> Result<(), String> {
        self.0.execute("INSERT INTO design_annotations(id,project,data) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET data=excluded.data",params![a.id,a.project_id,serde_json::to_string(a).map_err(|e|e.to_string())?]).map_err(|e|e.to_string())?;
        Ok(())
    }
    pub fn list(&self, project: &str) -> Result<Vec<Annotation>, String> {
        let mut q = self
            .0
            .prepare("SELECT data FROM design_annotations WHERE project=?1 ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([project], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.map(|r| {
            serde_json::from_str(&r.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
        })
        .collect()
    }
    pub fn update(&self, project: &str, id: &str, comment: &str) -> Result<Annotation, String> {
        if comment.trim().is_empty() || comment.len() > 8000 {
            return Err("Comentario inválido".into());
        }
        let mut a = self
            .list(project)?
            .into_iter()
            .find(|a| a.id == id)
            .ok_or("Anotación no encontrada en este proyecto")?;
        a.comment = comment.trim().into();
        a.updated_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs();
        self.save(&a)?;
        Ok(a)
    }
    pub fn delete(&self, project: &str, id: &str) -> Result<(), String> {
        self.0
            .execute(
                "DELETE FROM design_annotations WHERE id=?1 AND project=?2",
                params![id, project],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

impl Store {
    pub fn set_status(&self, project: &str, ids: &[String], status: &str) -> Result<(), String> {
        if !["pending", "running", "completed", "failed", "cancelled"].contains(&status) {
            return Err("Estado de anotación inválido".into());
        }
        let mut annotations = self.list(project)?;
        if ids
            .iter()
            .any(|id| !annotations.iter().any(|a| &a.id == id))
        {
            return Err("Anotación ajena al proyecto".into());
        }
        let transaction = self.0.unchecked_transaction().map_err(|e| e.to_string())?;
        for a in annotations.iter_mut().filter(|a| ids.contains(&a.id)) {
            a.status = status.into();
            self.save(a)?;
        }
        transaction.commit().map_err(|e| e.to_string())?;
        Ok(())
    }
}
