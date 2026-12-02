//! La terminal ejecuta órdenes con los permisos del usuario: el cwd no es un sandbox.
use std::path::{Path, PathBuf};

pub(super) fn validar(repo: Option<&str>, home: &Path, datos: &[PathBuf]) -> Result<PathBuf, String> {
    let repo = repo.filter(|r| !r.trim().is_empty()).ok_or("Selecciona una carpeta de proyecto para abrir la terminal.")?;
    let carpeta = crate::inspector::rutas::raiz(repo)?;
    let home = home.canonicalize().map_err(|_| "Carpeta de usuario no disponible")?;
    if home.starts_with(&carpeta)
        || carpeta.components().any(|c| c.as_os_str().to_string_lossy().eq_ignore_ascii_case("Keychains"))
        || datos.iter().any(|d| {
            let d = d.canonicalize().unwrap_or_else(|_| d.clone());
            carpeta.starts_with(&d) || d.starts_with(&carpeta)
        }) {
        return Err("La terminal no permite abrir ubicaciones protegidas.".into());
    }
    // shortcut: falta un registro nativo de proyectos; localStorage no acredita autorización.
    Ok(carpeta)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rechaza_sensibles_y_no_asume_el_home() {
        let dir = std::env::temp_dir().join(format!("terminal-rutas-{}", uuid::Uuid::new_v4()));
        let home = dir.join("usuario");
        for nombre in ["proyecto", ".ssh", ".aws", ".gnupg", "Library/Keychains", "datos"] {
            std::fs::create_dir_all(home.join(nombre)).unwrap();
        }
        let datos = [home.join("datos")];
        assert!(validar(None, &home, &datos).is_err());
        assert!(validar(home.to_str(), &home, &datos).is_err());
        assert!(validar(dir.to_str(), &home, &datos).is_err());
        for nombre in [".ssh", ".aws", ".gnupg", "Library/Keychains", "datos"] {
            assert!(validar(home.join(nombre).to_str(), &home, &datos).is_err());
        }
        assert!(validar(home.join("proyecto").to_str(), &home, &datos).is_ok());
        #[cfg(unix)] {
            std::os::unix::fs::symlink(home.join(".ssh"), home.join("enlace")).unwrap();
            assert!(validar(home.join("enlace").to_str(), &home, &datos).is_err());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
