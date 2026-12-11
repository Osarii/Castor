use std::{fs, io::Write, path::Path, process::Stdio};

use serde::{Deserialize, Serialize};

use super::DiffArchivo;
use crate::safe_git::{git_seguro, head_sha};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotAuditoria {
    pub base: String,
    pub commit: String,
    pub arbol: String,
    pub rama: String,
    pub diff_sha256: String,
}

impl SnapshotAuditoria {
    pub fn capturar(repo: &Path, base: &str, alcance: &[String]) -> Result<(Self, Vec<DiffArchivo>), String> {
        let commit = head_sha(repo)?;
        let rama = git_seguro(repo, &["branch", "--show-current"])?;
        let fuera = crate::safe_git::archivos_modificados(repo)?.into_iter().find(|ruta| {
            !crate::contratos::es_reservado(ruta) && !crate::scope_audit::ruta_autorizada(ruta, alcance)
        });
        if let Some(ruta) = fuera {
            return Err(format!("Hay cambios fuera del alcance auditado: {ruta}"));
        }
        let diffs = super::diff_fase_autorizado(repo, base, alcance)?;
        let arbol = arbol_candidato(repo, base, &diffs)?;
        let diff_sha256 = crate::contracts::sha256_hex(
            &serde_json::to_string(&diffs).map_err(|e| e.to_string())?,
        );
        Ok((Self { base: base.into(), commit, arbol, rama, diff_sha256 }, diffs))
    }

    pub fn exigir(&self, repo: &Path, alcance: &[String]) -> Result<Vec<DiffArchivo>, String> {
        let (actual, diffs) = Self::capturar(repo, &self.base, alcance)?;
        if actual != *self {
            return Err("El worktree o la rama cambió desde la auditoría original. Restablece el candidato exacto antes de volver a auditar.".into());
        }
        Ok(diffs)
    }
}

fn arbol_candidato(repo: &Path, base: &str, diffs: &[DiffArchivo]) -> Result<String, String> {
    let temporal = super::GitDeEvidencia::nuevo(repo)?;
    temporal.git(repo, &["read-tree", base])?;
    let mut entradas = Vec::new();
    for d in diffs {
        let archivo = crate::scope_audit::ruta_segura(repo, &d.path)?;
        let (modo, hash) = match fs::metadata(archivo) {
            Ok(meta) if meta.is_file() => {
                #[cfg(unix)]
                let ejecutable = {
                    use std::os::unix::fs::PermissionsExt;
                    meta.permissions().mode() & 0o100 != 0
                };
                #[cfg(not(unix))]
                let ejecutable = false;
                let modo = if ejecutable { "100755" } else { "100644" };
                (modo, git_seguro(repo, &["hash-object", "--no-filters", "--", &d.path])?)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => ("0", "0".repeat(40)),
            _ => return Err(format!("No se pudo identificar el archivo del candidato: {}", d.path)),
        };
        write!(&mut entradas, "{modo} {hash}\t{}\0", d.path).map_err(|e| e.to_string())?;
    }
    let mut hijo = temporal.comando(repo, &["update-index", "--info-only", "-z", "--index-info"])
        .stdin(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    let escritura = hijo.stdin.take().ok_or("No se abrió el índice temporal")?.write_all(&entradas);
    let estado = hijo.wait().map_err(|e| e.to_string())?;
    escritura.map_err(|e| e.to_string())?;
    if !estado.success() { return Err("No se pudo registrar el árbol candidato".into()); }
    Ok(temporal.git(repo, &["write-tree", "--missing-ok"])?.trim().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_instalacion_el_lock_y_archivos_ajenos_siguen_fuera_del_alcance() {
        let repo = std::env::temp_dir().join(format!("fiber-snapshot-lock-{}", uuid::Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let repo = repo.canonicalize().unwrap();
        fs::write(repo.join("index.html"), "web").unwrap();
        fs::write(repo.join("bun.lock"), "lock manual").unwrap();
        let alcance = ["index.html".into()];
        assert!(SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap_err().contains("bun.lock"));
        fs::remove_file(repo.join("bun.lock")).unwrap();
        SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap();
        fs::write(repo.join("ajeno.txt"), "ajeno").unwrap();
        assert!(SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap_err().contains("ajeno.txt"));
        fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    fn snapshot_equivale_al_arbol_git_y_rechaza_cambios_de_archivo_y_rama() {
        let repo = std::env::temp_dir().join(format!("fiber-snapshot-test-{}", uuid::Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let ruta = repo.join("index.html");
        fs::write(&ruta, "<h1>Primera revisión</h1>").unwrap();
        let alcance = ["index.html".into()];
        let (snapshot, _) = SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap();
        assert_eq!(snapshot.commit, base);
        assert_eq!(snapshot.diff_sha256.len(), 64);
        let git = |args: &[&str]| git_seguro(&repo, args).unwrap();
        git(&["add", "index.html"]);
        assert_eq!(snapshot.arbol, git(&["write-tree"]));
        fs::write(&ruta, "<h1>Contenido cambiado</h1>").unwrap();
        assert!(snapshot.exigir(&repo, &alcance).is_err());
        fs::write(&ruta, "<h1>Primera revisión</h1>").unwrap();
        git(&["switch", "-c", "otra-rama"]);
        assert!(snapshot.exigir(&repo, &alcance).is_err());
        fs::remove_dir_all(repo).unwrap();
    }
}
