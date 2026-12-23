//! Rama y worktree aislados por fase: `castor/fase/<run_id>` creada desde el `base_commit`.
//!
//! Cada fase concurrente trabaja en su propio worktree bajo `<data>/fases-worktrees/<run_id>`.
//! Un archivo `<data>/fases-meta/<run_id>.json` guarda lo necesario para limpiarlo o
//! reconciliarlo tras un reinicio. Solo se borra el worktree (y la rama) de la fase indicada.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::safe_git::{es_sha_git, git_seguro, head_sha};

const IDENTIDAD: [&str; 4] = ["-c", "user.name=Quimera Fiber", "-c", "user.email=fiber@local.invalid"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FaseWorktree {
    pub run_id: String,
    pub repo: String,
    pub ruta: String,
    pub rama: String,
    pub base_commit: String,
    #[serde(default)]
    pub pid: Option<u32>,
}

pub fn nombre_rama(run_id: &str) -> String {
    format!("castor/fase/{run_id}")
}

fn dir_worktrees(data: &Path) -> PathBuf { data.join("fases-worktrees") }
fn dir_meta(data: &Path) -> PathBuf { data.join("fases-meta") }

fn ruta_meta(data: &Path, run_id: &str) -> Result<PathBuf, String> {
    Uuid::parse_str(run_id).map_err(|e| format!("FASE_RUN_ID_INVALIDO: {e}"))?;
    Ok(dir_meta(data).join(format!("{run_id}.json")))
}

impl FaseWorktree {
    /// Crea la rama y el worktree de la fase a partir de `base_commit` y registra su metadato.
    pub fn crear(data: &Path, repo: &Path, run_id: &str, base_commit: &str) -> Result<Self, String> {
        if !es_sha_git(base_commit) {
            return Err("FASE_BASE_INVALIDA: el base_commit no es un SHA de Git".into());
        }
        crate::live_projects::importacion::comprobar_rama(repo)?;
        let meta = ruta_meta(data, run_id)?;
        let ruta = dir_worktrees(data).join(run_id);
        if ruta.exists() {
            return Err("FASE_WORKTREE_EXISTE: el worktree de esta fase ya existe".into());
        }
        fs::create_dir_all(dir_worktrees(data)).map_err(|e| format!("FASE_MKDIR: {e}"))?;
        fs::create_dir_all(dir_meta(data)).map_err(|e| format!("FASE_MKDIR: {e}"))?;
        let rama = nombre_rama(run_id);
        let ruta_txt = ruta.to_string_lossy().into_owned();
        let fase = Self {
            run_id: run_id.into(),
            repo: repo.to_string_lossy().into_owned(),
            ruta: ruta_txt,
            rama,
            base_commit: base_commit.into(),
            pid: Some(std::process::id()),
        };
        // El registro va primero: si hay un corte, el arranque sabe qué carpeta y qué rama limpiar.
        fase.registrar(&meta)?;
        if let Err(e) = git_seguro(repo, &["worktree", "add", "-b", &fase.rama, &fase.ruta, base_commit]) {
            fase.olvidar(data);
            return Err(e);
        }
        Ok(fase)
    }

    fn registrar(&self, meta: &Path) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| format!("FASE_META: {e}"))?;
        crate::objetivos_store::JsonObjetivosStore::escribir_atomico(meta, &bytes)
            .map_err(|e| format!("FASE_META_ESCRITURA: {e}"))
    }

    pub fn ruta(&self) -> &Path { Path::new(&self.ruta) }

    /// Registra en la rama de la fase lo que dejó el agente y devuelve el SHA del commit.
    pub fn confirmar(&self, mensaje: &str) -> Result<String, String> {
        self.confirmar_fase(mensaje, None, &["**".into()])
    }

    #[cfg(test)]
    pub(crate) fn confirmar_auditada(&self, mensaje: &str, arbol: &str) -> Result<String, String> {
        self.confirmar_fase(mensaje, Some(arbol), &["**".into()])
    }

    /// Deja fuera del commit lo que generó una herramienta sin estar en el `alcance` de la fase.
    pub(crate) fn confirmar_fase(&self, mensaje: &str, auditado: Option<&str>, alcance: &[String]) -> Result<String, String> {
        let wt = self.ruta();
        // La exclusión exacta en la raíz usa [n] para que Git no intente agregar la carpeta ignorada.
        let mut args = vec!["add", "-A", "--", ".", ":(exclude,icase).quimera", ":(exclude,icase).quimera/**", ":(top,glob,exclude)[n]ode_modules", ":(glob,exclude)**/node_modules/**"];
        let caches: Vec<_> = crate::dependencias_stack::CACHES_PRUEBAS.iter().flat_map(|p| [format!(":(top,glob,exclude)[{}]{}", &p[..1], &p[1..]), format!(":(glob,exclude)**/{p}/**")]).collect();
        args.extend(caches.iter().map(String::as_str));
        git_seguro(wt, &args)?;
        let preparados = git_seguro(wt, &["diff", "--cached", "--name-only", "--no-renames", "-z"])?;
        let generados: Vec<_> = preparados.split_terminator('\0')
            .filter(|ruta| crate::generados::omitible(wt, ruta, alcance)).collect();
        for bloque in generados.chunks(200) {
            let mut args = vec!["--literal-pathspecs", "reset", "-q", "HEAD", "--"];
            args.extend(bloque);
            git_seguro(wt, &args)?;
        }
        let reservados = git_seguro(wt, &["diff", "--cached", "--name-only", "-z"])?;
        if reservados.split_terminator('\0').any(crate::contratos::es_reservado) {
            return Err("MODULOS_RESERVADO: .quimera/ nunca se confirma".into());
        }
        if let Some(arbol) = auditado {
            if git_seguro(wt, &["write-tree"])? != arbol {
                return Err("El árbol preparado para guardar difiere del árbol auditado".into());
            }
        }
        let mut args: Vec<&str> = IDENTIDAD.to_vec();
        args.extend(["commit", "--allow-empty", "-m", mensaje]);
        git_seguro(wt, &args)?;
        head_sha(wt)
    }

    /// Un apagón durante `git add` deja un `index.lock` que nadie suelta. Se quita solo el de esta copia,
    /// privada de Quimera, y solo si ya no puede ser de un Git en marcha.
    pub(crate) fn quitar_candado_viejo(&self) {
        let Ok(git) = git_seguro(self.ruta(), &["rev-parse", "--absolute-git-dir"]) else { return };
        let git = Path::new(&git);
        let candado = git.join("index.lock");
        let viejo = fs::metadata(&candado).and_then(|m| m.modified()).ok()
            .and_then(|t| t.elapsed().ok()).is_some_and(|t| t.as_secs() >= 60);
        if viejo && git.parent().is_some_and(|p| p.ends_with("worktrees")) { let _ = fs::remove_file(candado); }
    }

    /// Quita únicamente el worktree de esta fase; la rama (con el resultado) se conserva.
    pub fn quitar_worktree(&self) {
        let repo = Path::new(&self.repo);
        let _ = git_seguro(repo, &["worktree", "remove", "--force", &self.ruta]);
        let _ = fs::remove_dir_all(&self.ruta);
        let _ = git_seguro(repo, &["worktree", "prune"]);
    }

    /// Quita worktree y rama de esta fase y su metadato (cancelación, fallo o descarte).
    pub fn eliminar_todo(&self, data: &Path) {
        self.quitar_worktree();
        let _ = git_seguro(Path::new(&self.repo), &["branch", "-D", &self.rama]);
        self.olvidar(data);
    }

    pub fn olvidar(&self, data: &Path) {
        if let Ok(meta) = ruta_meta(data, &self.run_id) {
            let _ = fs::remove_file(meta);
        }
    }
}

/// Fases registradas en disco (con o sin worktree vivo).
pub fn listar_fases(data: &Path) -> Vec<FaseWorktree> {
    let Ok(entradas) = fs::read_dir(dir_meta(data)) else { return Vec::new() };
    let mut fases: Vec<FaseWorktree> = entradas
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| fs::read(e.path()).ok())
        .filter_map(|b| serde_json::from_slice(&b).ok())
        .collect();
    fases.sort_by(|a, b| a.run_id.cmp(&b.run_id));
    fases
}

/// Rehace los registros ilegibles (un apagón puede dejarlos vacíos) con lo que sabe el objetivo dueño.
/// Sin esto la fase deja de verse y su trabajo queda en disco sin que nadie lo recupere.
pub(crate) fn reparar_registros(data: &Path, objetivos: &[crate::objetivos::Objetivo]) {
    for tarea in objetivos.iter().flat_map(|o| &o.tareas) {
        let Some(run) = tarea.mision.as_deref() else { continue };
        let Ok(meta) = ruta_meta(data, run) else { continue };
        let ruta = dir_worktrees(data).join(run);
        let ilegible = fs::read(&meta).is_ok_and(|b| serde_json::from_slice::<FaseWorktree>(&b).is_err());
        if !ilegible || !ruta.is_dir() { continue; }
        let Some(proyecto) = tarea.entrada.variantes.get(tarea.variante).and_then(|v| v.manifiesto.get("project")) else { continue };
        let (Some(repo), Some(base)) = (proyecto["repo"].as_str(), proyecto["base_commit"].as_str()) else { continue };
        let fase = FaseWorktree {
            run_id: run.into(), repo: repo.into(), ruta: ruta.to_string_lossy().into_owned(),
            rama: nombre_rama(run), base_commit: base.into(), pid: None,
        };
        if let Err(e) = fase.registrar(&meta) { eprintln!("No se pudo rehacer el registro de la fase {run}: {e}"); }
    }
}

/// Carpetas de `fases-worktrees/` que no tienen metadato (restos de un fallo a medias).
pub fn carpetas_sin_meta(data: &Path) -> Vec<PathBuf> {
    let Ok(entradas) = fs::read_dir(dir_worktrees(data)) else { return Vec::new() };
    entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str())
                .is_some_and(|n| ruta_meta(data, n).map(|m| !m.exists()).unwrap_or(true))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirmar_excluye_node_modules_raiz_como_archivo_enlace_o_carpeta_ignorada() {
        let tmp = std::env::temp_dir().join(format!("fiber-fase-node-modules-{}", Uuid::new_v4()));
        let repo = tmp.join("repo");
        let data = tmp.join("data");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let fase = FaseWorktree::crear(&data, &repo, &Uuid::new_v4().to_string(), &base).unwrap();
        let nodo = fase.ruta().join("node_modules");
        fs::write(&nodo, "archivo").unwrap();
        for variante in 0..3 {
            if variante == 1 {
                fs::remove_file(&nodo).unwrap();
                #[cfg(unix)]
                std::os::unix::fs::symlink("destino-ausente", &nodo).unwrap();
            } else if variante == 2 {
                #[cfg(unix)]
                fs::remove_file(&nodo).unwrap();
                fs::create_dir(&nodo).unwrap();
                fs::write(nodo.join("dep"), "dependencia").unwrap();
                fs::write(repo.join(".git/info/exclude"), "node_modules/\n").unwrap();
            }
            fs::write(fase.ruta().join("app.txt"), variante.to_string()).unwrap();
            fase.confirmar("Fase sin artefactos").unwrap();
            let archivos = git_seguro(fase.ruta(), &["ls-tree", "-r", "--name-only", "HEAD"]).unwrap();
            assert!(archivos.lines().any(|ruta| ruta == "app.txt"));
            assert!(!archivos.lines().any(|ruta| ruta == "node_modules" || ruta.starts_with("node_modules/")));
        }
        fase.eliminar_todo(&data);
        fs::remove_dir_all(tmp).unwrap();
    }
}
