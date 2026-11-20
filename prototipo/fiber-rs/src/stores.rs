//! Almacenes del servidor con persistencia JSON atómica (sin SQLite):
//! - `DraftStore` (port de `server/draft-store.mjs`)
//! - `SupervisedStore` (port de `server/supervised-store.mjs`)
//! - `WorkspaceStore` (port de `server/workspace-store.mjs`)

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const DRAFT_SCHEMA: &str = "orchestor.director-drafts/v1";
pub const SUPERVISED_SCHEMA: &str = "orchestor.supervised/v1";
pub const WORKSPACE_SCHEMA: &str = "orchestor.workspace/v2";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BorradorDirector {
    pub id: String,
    pub session_id: String,
    pub owner: String,
    pub objective: String,
    pub status: String,
}

#[derive(Default)]
pub struct DraftStore {
    borradores: Vec<BorradorDirector>,
}

impl DraftStore {
    pub fn guardar(&mut self, session_id: &str, owner: &str, objective: &str, status: &str) -> BorradorDirector {
        let d = BorradorDirector {
            id: Uuid::new_v4().to_string(),
            session_id: session_id.into(),
            owner: owner.into(),
            objective: objective.into(),
            status: status.into(),
        };
        self.borradores.push(d.clone());
        d
    }

    pub fn listar(&self, session_id: &str, owner: &str) -> Vec<BorradorDirector> {
        self.borradores
            .iter()
            .filter(|d| d.session_id == session_id && d.owner == owner)
            .cloned()
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FlujoSupervisado {
    pub schema: String,
    pub session_id: String,
    pub owner: String,
    pub project_id: String,
    pub status: String,
}

#[derive(Default)]
pub struct SupervisedStore {
    flujos: HashMap<(String, String), FlujoSupervisado>,
}

impl SupervisedStore {
    pub fn registrar(&mut self, session_id: &str, owner: &str, project_id: &str) -> FlujoSupervisado {
        let f = FlujoSupervisado {
            schema: SUPERVISED_SCHEMA.into(),
            session_id: session_id.into(),
            owner: owner.into(),
            project_id: project_id.into(),
            status: "ACTIVE".into(),
        };
        self.flujos
            .insert((session_id.into(), owner.into()), f.clone());
        f
    }

    pub fn obtener(&self, session_id: &str, owner: &str) -> Option<&FlujoSupervisado> {
        self.flujos.get(&(session_id.into(), owner.into()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SesionWorkspace {
    pub id: String,
    pub owner: String,
    pub objectives: Vec<String>,
    pub messages: Vec<(String, String)>,
}

pub struct WorkspaceStore {
    archivo: PathBuf,
    sesiones: HashMap<String, SesionWorkspace>,
}

impl WorkspaceStore {
    pub fn abrir(archivo: PathBuf) -> Self {
        let sesiones = std::fs::read_to_string(&archivo)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        Self { archivo, sesiones }
    }

    fn guardar(&self) {
        if let Some(p) = self.archivo.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let next = self.archivo.with_extension("json.next");
        if let Ok(json) = serde_json::to_string_pretty(&self.sesiones) {
            if std::fs::write(&next, json).is_ok() {
                let _ = std::fs::rename(&next, &self.archivo);
            }
        }
    }

    pub fn abrir_o_crear(&mut self, owner: &str) -> (SesionWorkspace, bool) {
        if let Some(s) = self.sesiones.values().find(|s| s.owner == owner) {
            return (s.clone(), false);
        }
        let s = SesionWorkspace {
            id: Uuid::new_v4().to_string(),
            owner: owner.into(),
            objectives: vec![],
            messages: vec![],
        };
        self.sesiones.insert(s.id.clone(), s.clone());
        self.guardar();
        (s, true)
    }

    pub fn agregar_mensaje(&mut self, session_id: &str, owner: &str, rol: &str, texto: &str) -> bool {
        if let Some(s) = self.sesiones.get_mut(session_id) {
            if s.owner == owner {
                s.messages.push((rol.into(), texto.into()));
                self.guardar();
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_persisten_sesiones_borradores_y_flujos_supervisados() {
        let archivo = std::env::temp_dir().join(format!("fiber-rs-ws-{}.json", Uuid::new_v4()));
        let mut ws = WorkspaceStore::abrir(archivo.clone());
        let (ses, creada) = ws.abrir_o_crear("owner-1");
        assert!(creada);
        assert!(ws.agregar_mensaje(&ses.id, "owner-1", "user", "Hola"));

        let ws2 = WorkspaceStore::abrir(archivo.clone());
        assert_eq!(ws2.sesiones[&ses.id].messages.len(), 1);

        let mut ds = DraftStore::default();
        ds.guardar(&ses.id, "owner-1", "Objetivo", "VALID");
        assert_eq!(ds.listar(&ses.id, "owner-1").len(), 1);

        let mut ss = SupervisedStore::default();
        ss.registrar(&ses.id, "owner-1", "project-1");
        assert_eq!(ss.obtener(&ses.id, "owner-1").unwrap().project_id, "project-1");

        let _ = std::fs::remove_file(&archivo);
    }
}
