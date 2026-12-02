//! Gestión de proyectos desechables locales (port de `server/live-projects.mjs`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::safe_git::inicializar_repo_desechable;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProyectoLive {
    pub id: String,
    pub label: String,
    pub status: String,
    pub repo_root: String,
    pub head: String,
}

pub struct LiveProjects {
    base_dir: PathBuf,
    proyectos: Vec<ProyectoLive>,
}

impl LiveProjects {
    pub fn nuevo(data_dir: PathBuf) -> Self {
        Self {
            base_dir: data_dir.join("live-projects"),
            proyectos: Vec::new(),
        }
    }

    pub fn listar(&self) -> &[ProyectoLive] {
        &self.proyectos
    }

    pub(crate) fn para_creacion(&self) -> Self {
        Self { base_dir: self.base_dir.clone(), proyectos: Vec::new() }
    }

    pub(crate) fn registrar(&mut self, proyecto: ProyectoLive) {
        self.proyectos.push(proyecto);
    }

    pub fn crear(&mut self, nombre: &str) -> Result<ProyectoLive, String> {
        let limpio = nombre.trim();
        if limpio.is_empty() || limpio.chars().count() > 64 {
            return Err("PROJECT_NAME_INVALID: el nombre debe tener entre 1 y 64 caracteres".into());
        }
        let id = format!("project-{}", Uuid::new_v4());
        let repo_path = self.base_dir.join(&id).join("repo");
        let head = inicializar_repo_desechable(&repo_path)?;
        let proyecto = ProyectoLive {
            id,
            label: limpio.to_string(),
            status: "READY".into(),
            repo_root: repo_path.to_string_lossy().to_string(),
            head,
        };
        self.proyectos.push(proyecto.clone());
        Ok(proyecto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crea_y_lista_proyecto_desechable_con_commit_inicial() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-lp-{}", Uuid::new_v4()));
        let mut lp = LiveProjects::nuevo(dir.clone());
        let p = lp.crear("quimera-demo").expect("debe crear proyecto");
        assert!(p.id.starts_with("project-"));
        assert_eq!(p.head.len(), 40);
        assert_eq!(lp.listar().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
