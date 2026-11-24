//! Carpetas de proyecto sin Git: Castor las detecta y, con permiso del usuario,
//! crea el repositorio y un primer commit con lo que ya contienen.

use std::path::Path;

use serde_json::{json, Value};

use crate::safe_git::git_seguro;

/// Estado de la carpeta: `repositorio` (lista), `sin_git`, `vacia` o `no_existe`.
pub fn estado_carpeta(ruta: &Path) -> Value {
    let estado = if !ruta.is_dir() {
        "no_existe"
    } else if git_seguro(ruta, &["rev-parse", "--verify", "HEAD"]).is_ok() {
        "repositorio"
    } else if carpeta_vacia(ruta) {
        "vacia"
    } else {
        "sin_git"
    };
    json!({ "estado": estado })
}

fn carpeta_vacia(ruta: &Path) -> bool {
    std::fs::read_dir(ruta)
        .map(|mut it| it.all(|e| e.map(|e| e.file_name() == ".git" || e.file_name() == ".DS_Store").unwrap_or(false)))
        .unwrap_or(true)
}

/// Crea el repositorio (si falta) y un primer commit con todo lo que hay en la carpeta.
/// No toca una carpeta que ya tiene commits.
pub fn preparar_carpeta(ruta: &Path) -> Result<Value, String> {
    if !ruta.is_dir() {
        return Err(format!("La carpeta {} no existe.", ruta.display()));
    }
    if git_seguro(ruta, &["rev-parse", "--verify", "HEAD"]).is_ok() {
        return Ok(json!({ "estado": "repositorio", "creado": false }));
    }
    if carpeta_vacia(ruta) {
        return Err("La carpeta está vacía: agrega al menos un archivo antes de prepararla.".into());
    }
    if !ruta.join(".git").exists() {
        git_seguro(ruta, &["init", "-b", "main"])?;
    }
    git_seguro(ruta, &["add", "-A"])?;
    git_seguro(
        ruta,
        &["-c", "user.name=Castor", "-c", "user.email=castor@local.invalid", "commit", "-m", "Punto de partida de Castor"],
    )?;
    let sha = git_seguro(ruta, &["rev-parse", "HEAD"])?;
    Ok(json!({ "estado": "repositorio", "creado": true, "base_commit": sha }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepara_una_carpeta_sin_git_y_no_toca_un_repositorio() {
        let dir = std::env::temp_dir().join(format!("castor-carpeta-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(estado_carpeta(&dir)["estado"], "vacia");
        assert!(preparar_carpeta(&dir).unwrap_err().contains("vacía"));
        std::fs::write(dir.join("index.html"), "<h1>Hola</h1>").unwrap();
        assert_eq!(estado_carpeta(&dir)["estado"], "sin_git");
        let r = preparar_carpeta(&dir).unwrap();
        assert_eq!(r["creado"], true);
        assert_eq!(estado_carpeta(&dir)["estado"], "repositorio");
        assert_eq!(preparar_carpeta(&dir).unwrap()["creado"], false);
        assert_eq!(estado_carpeta(&dir.join("no")), json!({ "estado": "no_existe" }));
        let _ = std::fs::remove_dir_all(dir);
    }
}
