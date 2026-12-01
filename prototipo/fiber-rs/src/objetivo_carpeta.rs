//! Carpetas de proyecto sin Git: Quimera las detecta y, con permiso del usuario,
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

/// Vacía si no tiene ningún archivo (Git no guarda carpetas vacías); se ignoran `.git` y `.DS_Store`.
fn carpeta_vacia(ruta: &Path) -> bool {
    fn tiene_archivos(dir: &Path, profundidad: u32) -> bool {
        let Ok(it) = std::fs::read_dir(dir) else { return false };
        it.flatten().any(|e| {
            let nombre = e.file_name();
            if nombre == ".git" || nombre == ".DS_Store" { return false; }
            match e.file_type() {
                Ok(t) if t.is_dir() => profundidad == 0 || tiene_archivos(&e.path(), profundidad - 1),
                Ok(_) => true,
                Err(_) => false,
            }
        })
    }
    !tiene_archivos(ruta, 8)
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
        // Git necesita al menos un archivo: en una carpeta vacía se crea un README de partida.
        let readme = ruta.join("README.md");
        if !readme.exists() {
            let nombre = ruta.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Proyecto".into());
            std::fs::write(&readme, format!("# {nombre}\n\nProyecto creado con Quimera.\n"))
                .map_err(|e| format!("No se pudo crear README.md en la carpeta: {e}"))?;
        }
    }
    if !ruta.join(".git").exists() {
        git_seguro(ruta, &["init", "-b", "main"])?;
    }
    git_seguro(ruta, &["add", "-A", "--", ".", ":(exclude,icase).quimera", ":(exclude,icase).quimera/**"])?;
    let preparados = git_seguro(ruta, &["diff", "--cached", "--name-only", "-z"])?;
    if preparados.split_terminator('\0').any(crate::contratos::es_reservado) {
        return Err("MODULOS_RESERVADO: .quimera/ nunca se confirma".into());
    }
    if git_seguro(ruta, &["status", "--porcelain"])?.is_empty() {
        return Err("No hay archivos que guardar: la carpeta solo tiene carpetas vacías. Agrega al menos un archivo.".into());
    }
    git_seguro(
        ruta,
        &["-c", "user.name=Quimera", "-c", "user.email=quimera@local.invalid", "commit", "-m", "Punto de partida de Quimera"],
    )?;
    let sha = git_seguro(ruta, &["rev-parse", "HEAD"])?;
    Ok(json!({ "estado": "repositorio", "creado": true, "base_commit": sha }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepara_una_carpeta_sin_git_y_no_toca_un_repositorio() {
        let dir = std::env::temp_dir().join(format!("quimera-carpeta-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(estado_carpeta(&dir)["estado"], "vacia");
        std::fs::create_dir_all(dir.join("sub/otra")).unwrap();
        assert_eq!(estado_carpeta(&dir)["estado"], "vacia");
        let vacia = dir.join("sub");
        assert_eq!(preparar_carpeta(&vacia).unwrap()["creado"], true);
        assert!(std::fs::read_to_string(vacia.join("README.md")).unwrap().starts_with("# sub"));
        std::fs::remove_dir_all(&vacia).unwrap();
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
