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
        Self::capturar_ignorando(repo, base, alcance, &[])
    }

    fn capturar_ignorando(repo: &Path, base: &str, alcance: &[String], ignorados: &[String]) -> Result<(Self, Vec<DiffArchivo>), String> {
        let commit = head_sha(repo)?;
        let rama = git_seguro(repo, &["branch", "--show-current"])?;
        let fuera = crate::generados::modificados(repo, alcance)?.into_iter().find(|ruta| {
            !ignorados.contains(ruta) && !super::es_basura_del_sistema(ruta)
                && !(crate::dependencias_stack::es_dependencia(ruta) && !crate::dependencias_stack::instalacion_en_fase())
                && !crate::scope_audit::ruta_autorizada(ruta, alcance)
        });
        if let Some(ruta) = fuera {
            return Err(format!("Hay cambios fuera del alcance auditado: {ruta}"));
        }
        let diffs = super::diff_fase_ignorando(repo, base, Some(alcance), ignorados)?;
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

    /// Solo omite archivos sin seguimiento que aparecieron durante el corredor autorizado.
    pub(crate) fn exigir_tras_pruebas(&self, repo: &Path, alcance: &[String], rutas_antes: &[String]) -> Result<(), String> {
        let nuevos = git_seguro(repo, &["ls-files", "--others", "--exclude-standard", "-z"])?;
        let ignorados: Vec<_> = nuevos.split_terminator('\0')
            .filter(|ruta| !rutas_antes.iter().any(|antes| antes == ruta))
            .map(str::to_string).collect();
        let (actual, _) = Self::capturar_ignorando(repo, &self.base, alcance, &ignorados)?;
        if actual != *self {
            return Err("El candidato cambió durante las pruebas".into());
        }
        Ok(())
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
    fn tras_pruebas_omite_solo_nuevos_sin_seguimiento_y_conserva_la_auditoria_previa() {
        let repo = std::env::temp_dir().join(format!("fiber-snapshot-pruebas-{}", uuid::Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        fs::write(repo.join("app.txt"), "agente").unwrap();
        let alcance = ["**".into()];
        let rutas = ["app.txt".into()];
        let (snapshot, _) = SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap();
        fs::create_dir(repo.join("coverage")).unwrap();
        fs::write(repo.join("coverage/x"), "caché de pruebas").unwrap();
        snapshot.exigir_tras_pruebas(&repo, &alcance, &rutas).unwrap();
        snapshot.exigir(&repo, &alcance).unwrap();
        git_seguro(&repo, &["add", "coverage/x"]).unwrap();
        snapshot.exigir_tras_pruebas(&repo, &alcance, &rutas).unwrap();
        git_seguro(&repo, &["reset", "--", "coverage/x"]).unwrap();
        fs::write(repo.join("app.txt"), "alterado").unwrap();
        assert!(snapshot.exigir_tras_pruebas(&repo, &alcance, &rutas).is_err());
        fs::write(repo.join("app.txt"), "agente").unwrap();
        SnapshotAuditoria::capturar(&repo, &base, &["app.txt".into()]).unwrap();
        fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    fn sin_instalacion_el_lock_y_archivos_ajenos_siguen_fuera_del_alcance() {
        let repo = std::env::temp_dir().join(format!("fiber-snapshot-lock-{}", uuid::Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let repo = repo.canonicalize().unwrap();
        fs::write(repo.join("index.html"), "web").unwrap();
        fs::write(repo.join("bun.lock"), "lock manual").unwrap();
        let alcance = ["index.html".into()];
        if crate::dependencias_stack::instalacion_en_fase() {
            assert!(SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap_err().contains("bun.lock"));
        } else { SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap(); }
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
