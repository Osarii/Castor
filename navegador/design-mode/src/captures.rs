use crate::{inspection::Snapshot, store::Store};
use rusqlite::params;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Drawing {
    pub id: String,
    pub tool: String,
    pub points: Vec<Point>,
    pub text: String,
    pub color: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Capture {
    pub id: String,
    pub project_id: String,
    pub original: Snapshot,
    pub drawings: Vec<Drawing>,
    pub comment: String,
}
pub fn validate(drawings: &[Drawing]) -> Result<(), String> {
    if drawings.len() > 300 {
        return Err("Máximo 300 trazos por captura".into());
    }
    for d in drawings {
        if !["rect", "arrow", "line", "pencil", "text", "highlight"].contains(&d.tool.as_str())
            || d.points.len() > 4000
            || d.points.is_empty()
            || d.text.len() > 600
            || d.id.len() > 100
            || d.color.len() != 7
            || !d.color.starts_with('#')
            || !d.color[1..].bytes().all(|b| b.is_ascii_hexdigit())
            || d.points.iter().any(|p| {
                !p.x.is_finite() || !p.y.is_finite() || p.x.abs() > 100_000. || p.y.abs() > 100_000.
            })
        {
            return Err("Trazo inválido".into());
        }
    }
    Ok(())
}
pub fn comparable(a: &Snapshot, b: &Snapshot) -> bool {
    a.url == b.url
        && a.width == b.width
        && a.height == b.height
        && a.scroll_x == b.scroll_x
        && a.scroll_y == b.scroll_y
        && a.region == b.region
}
impl Store {
    pub fn captures(&self, project: &str) -> Result<Vec<Capture>, String> {
        self.0.execute_batch("CREATE TABLE IF NOT EXISTS design_captures(id TEXT PRIMARY KEY,project TEXT NOT NULL,data TEXT NOT NULL)").map_err(|e|e.to_string())?;
        let mut q = self
            .0
            .prepare("SELECT data FROM design_captures WHERE project=?1 ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        q.query_map([project], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .map(|r| {
                serde_json::from_str(&r.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
            })
            .collect()
    }
    /// Lee una sola captura: listar todas carga en memoria cada imagen del proyecto.
    pub fn capture(&self, project: &str, id: &str) -> Result<Option<Capture>, String> {
        self.0.execute_batch("CREATE TABLE IF NOT EXISTS design_captures(id TEXT PRIMARY KEY,project TEXT NOT NULL,data TEXT NOT NULL)").map_err(|e|e.to_string())?;
        let mut q = self
            .0
            .prepare("SELECT data FROM design_captures WHERE project=?1 AND id=?2")
            .map_err(|e| e.to_string())?;
        let mut filas = q
            .query_map(params![project, id], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        filas
            .next()
            .map(|r| serde_json::from_str(&r.map_err(|e| e.to_string())?).map_err(|e| e.to_string()))
            .transpose()
    }
    pub fn save_capture(
        &self,
        project: &str,
        original: Snapshot,
        drawings: Vec<Drawing>,
        comment: String,
    ) -> Result<Capture, String> {
        validate(&drawings)?;
        if comment.len() > 8000 {
            return Err("Comentario demasiado largo".into());
        }
        if serde_json::to_string(&original)
            .map_err(|e| e.to_string())?
            .len()
            > 16 * 1024 * 1024
        {
            return Err("Captura supera 16 MiB".into());
        }
        self.captures(project)?;
        let c = Capture {
            id: uuid::Uuid::new_v4().to_string(),
            project_id: project.into(),
            original,
            drawings,
            comment,
        };
        self.0
            .execute(
                "INSERT INTO design_captures VALUES(?1,?2,?3)",
                params![
                    c.id,
                    project,
                    serde_json::to_string(&c).map_err(|e| e.to_string())?
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(c)
    }
    pub fn delete_capture(&self, project: &str, id: &str) -> Result<(), String> {
        self.captures(project)?;
        self.0
            .execute(
                "DELETE FROM design_captures WHERE project=?1 AND id=?2",
                params![project, id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
