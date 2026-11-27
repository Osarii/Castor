//! Trabajo persistente (objetivo_reversion): reversión de candidatos verificados.
//! Con un candidato verificado exactamente en HEAD, proyecto limpio y candidato con un único padre
//! igual a la base verificada, crea un commit hijo con el árbol anterior y lo guarda en
//! `refs/castor/reversiones/<id-de-mision>` sin mover HEAD ni tocar archivos abiertos.

use std::path::Path;
use uuid::Uuid;

use crate::objetivos::CandidatoReversion;
use crate::safe_git::{
    archivos_modificados, comprobar_repo_limpio_y_head, commit_tree, es_sha_git, git_seguro,
    head_sha, update_ref,
};

/// Prepara la reversión de un candidato verificado.
///
/// Condiciones requeridas:
/// 1. El repositorio debe estar limpio y en el commit candidato (`HEAD == candidato`).
/// 2. El candidato debe tener exactamente un padre y ese padre debe ser igual a `base`.
/// 3. La misión debe identificarse con un UUID válido.
///
/// Si la referencia `refs/castor/reversiones/<id-de-mision>` ya existe, verifica que su árbol
/// coincida con la base y su padre sea el candidato, devolviéndola de forma idempotente.
/// Si no existe, crea un nuevo commit hijo con el árbol de la base y guarda la referencia
/// en `refs/castor/reversiones/<id-de-mision>` sin mover HEAD ni tocar archivos de trabajo.
pub fn preparar(
    repo: &Path,
    base: &str,
    candidato: &str,
    mision_id: &str,
) -> Result<CandidatoReversion, String> {
    preparar_reversion(repo, base, candidato, mision_id)
}

/// Función idéntica a `preparar` con nombre explícito.
pub fn preparar_reversion(
    repo: &Path,
    base: &str,
    candidato: &str,
    mision_id: &str,
) -> Result<CandidatoReversion, String> {
    if !es_sha_git(base) || !es_sha_git(candidato) {
        return Err("Identidad de la base o del candidato inválida (se requieren SHAs válidos)".into());
    }
    if Uuid::parse_str(mision_id).is_err() {
        return Err(format!(
            "Identidad de la misión inválida (se requiere UUID válido): '{mision_id}'"
        ));
    }

    // 1. Verificar repo limpio y que HEAD coincide con candidato
    comprobar_repo_limpio_y_head(repo, candidato).map_err(|e| {
        format!("La reversión requiere un proyecto limpio con el candidato en HEAD: {e}")
    })?;

    // 2. Comprobar que candidato tiene un único padre igual a base
    let padres_salida = git_seguro(repo, &["log", "-1", "--format=%P", candidato, "--"])
        .map_err(|e| format!("No se pudieron consultar los padres del candidato: {e}"))?;
    let padres: Vec<&str> = padres_salida.split_whitespace().collect();
    if padres.len() != 1 || padres[0] != base {
        return Err(
            "La reversión requiere un candidato con un único padre igual a la base verificada".into(),
        );
    }

    // 3. Obtener el árbol de la base verificada
    let arbol = git_seguro(repo, &["rev-parse", &format!("{base}^{{tree}}")])
        .map_err(|e| format!("El árbol de la base verificada no está disponible: {e}"))?;
    if !es_sha_git(&arbol) {
        return Err("El árbol de la base verificada no es un SHA válido".into());
    }

    // 4. Referencia de reversión en Quimera
    let referencia = format!("refs/castor/reversiones/{mision_id}");

    // 5. Crear o reutilizar la referencia de reversión
    let commit = match git_seguro(repo, &["rev-parse", "--verify", &referencia]) {
        Ok(commit_existente) if es_sha_git(&commit_existente) => commit_existente,
        _ => {
            let nuevo_commit = commit_tree(
                repo,
                &arbol,
                candidato,
                "Quimera: revertir candidato verificado",
            )?;
            let zeros = "0".repeat(40);
            update_ref(repo, &referencia, &nuevo_commit, Some(&zeros))?;
            nuevo_commit
        }
    };

    // 6. Verificaciones de integridad
    if !es_sha_git(&commit) {
        return Err("Git no devolvió un commit de reversión válido".into());
    }

    let padre_commit = git_seguro(repo, &["log", "-1", "--format=%P", &commit, "--"])?;
    if padre_commit.trim() != candidato {
        return Err("El commit de reversión no tiene al candidato como padre único".into());
    }

    let arbol_commit = git_seguro(repo, &["rev-parse", &format!("{commit}^{{tree}}")])?;
    if arbol_commit.trim() != arbol {
        return Err("El commit de reversión no coincide con el árbol de la base esperada".into());
    }

    // 7. Asegurar que HEAD no se movió y ningún archivo fue tocado
    let head_actual = head_sha(repo)?;
    if head_actual != candidato {
        return Err("HEAD fue alterado inesperadamente durante la preparación de la reversión".into());
    }
    let modifs = archivos_modificados(repo)?;
    if !modifs.is_empty() {
        return Err("El árbol de trabajo fue alterado inesperadamente durante la preparación de la reversión".into());
    }

    Ok(CandidatoReversion { commit, referencia })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safe_git::inicializar_repo_desechable;

    #[test]
    fn reversion_exitosa_crea_commit_con_arbol_anterior_sin_mover_head() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-rev-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).expect("debe inicializar repo");
        let arbol_base = git_seguro(&dir, &["rev-parse", &format!("{base}^{{tree}}")]).unwrap();

        // Modificamos un archivo y hacemos commit candidato
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let ruta_archivo = dir.join("src/codigo.rs");
        std::fs::write(&ruta_archivo, "fn nuevo() {}").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "Commit candidato verificado"]).unwrap();
        let candidato = head_sha(&dir).unwrap();

        let mision_id = Uuid::new_v4().to_string();

        // Ejecutar preparar reversión
        let res = preparar(&dir, &base, &candidato, &mision_id).expect("debe preparar reversión");
        assert_eq!(res.referencia, format!("refs/castor/reversiones/{mision_id}"));
        assert!(es_sha_git(&res.commit));

        // 1. HEAD sigue siendo exactamente el candidato
        assert_eq!(head_sha(&dir).unwrap(), candidato);

        // 2. El árbol de trabajo no fue tocado (el archivo sigue existiendo intacto)
        assert_eq!(std::fs::read_to_string(&ruta_archivo).unwrap(), "fn nuevo() {}");
        assert!(archivos_modificados(&dir).unwrap().is_empty());

        // 3. El commit de reversión tiene como padre al candidato
        let padre_rev = git_seguro(&dir, &["log", "-1", "--format=%P", &res.commit, "--"]).unwrap();
        assert_eq!(padre_rev.trim(), candidato);

        // 4. El commit de reversión tiene como árbol exactamente el árbol de la base
        let arbol_rev = git_seguro(&dir, &["rev-parse", &format!("{}^{{tree}}", res.commit)]).unwrap();
        assert_eq!(arbol_rev, arbol_base);

        // 5. Idempotencia: invocar de nuevo para la misma misión devuelve el mismo commit
        let res_idempotente = preparar(&dir, &base, &candidato, &mision_id).expect("idempotente");
        assert_eq!(res_idempotente, res);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_reversion_si_head_no_coincide_con_candidato() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-rev-head-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).unwrap();

        std::fs::write(dir.join("a.txt"), "a").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "A"]).unwrap();
        let c1 = head_sha(&dir).unwrap();

        std::fs::write(dir.join("b.txt"), "b").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "B"]).unwrap();

        let mision_id = Uuid::new_v4().to_string();
        // Intentamos revertir c1 pero HEAD está en c2
        let err = preparar(&dir, &base, &c1, &mision_id).unwrap_err();
        assert!(err.contains("candidato en HEAD") || err.contains("HEAD actual"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_reversion_si_repo_tiene_modificaciones() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-rev-dirty-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).unwrap();

        std::fs::write(dir.join("a.txt"), "a").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "A"]).unwrap();
        let candidato = head_sha(&dir).unwrap();

        // Ensuciamos el directorio de trabajo
        std::fs::write(dir.join("sucio.txt"), "no confirmado").unwrap();

        let mision_id = Uuid::new_v4().to_string();
        let err = preparar(&dir, &base, &candidato, &mision_id).unwrap_err();
        assert!(err.contains("proyecto limpio") || err.contains("modificados"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_reversion_si_padre_no_es_la_base() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-rev-padre-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).unwrap();

        std::fs::write(dir.join("a.txt"), "a").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "A"]).unwrap();

        std::fs::write(dir.join("b.txt"), "b").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "B"]).unwrap();
        let c2 = head_sha(&dir).unwrap();

        let mision_id = Uuid::new_v4().to_string();
        // c2 tiene padre c1, pero pasamos base como padre esperado
        let err = preparar(&dir, &base, &c2, &mision_id).unwrap_err();
        assert!(err.contains("único padre igual a la base verificada"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_si_mision_o_sha_son_invalidos() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-rev-val-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).unwrap();

        let sha_invalido = "corto";
        let mision_ok = Uuid::new_v4().to_string();
        assert!(preparar(&dir, sha_invalido, &base, &mision_ok).is_err());
        assert!(preparar(&dir, &base, sha_invalido, &mision_ok).is_err());
        assert!(preparar(&dir, &base, &base, "no-es-uuid").is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
