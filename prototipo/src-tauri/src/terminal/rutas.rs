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

/// Carpeta neutra y privada para las terminales de inicio de sesión de una cuenta.
pub(super) fn carpeta_inicio_sesion(temporal: &Path) -> Result<PathBuf, String> {
    let carpeta = temporal.join("quimera-inicio-sesion");
    if std::fs::symlink_metadata(&carpeta).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("La carpeta de inicio de sesión no puede ser un enlace.".into());
    }
    #[cfg(unix)]
    { use std::os::unix::fs::DirBuilderExt; let _ = std::fs::DirBuilder::new().mode(0o700).create(&carpeta); }
    #[cfg(not(unix))]
    { let _ = std::fs::create_dir(&carpeta); }
    carpeta.canonicalize().map_err(|_| "No se pudo preparar la carpeta de inicio de sesión.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carpeta_de_inicio_de_sesion_es_privada_y_no_sigue_enlaces() {
        let dir = std::env::temp_dir().join(format!("terminal-inicio-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let carpeta = carpeta_inicio_sesion(&dir).unwrap();
        assert!(carpeta.is_dir());
        #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&carpeta).unwrap().permissions().mode() & 0o777, 0o700);
            let otro = dir.join("otro");
            std::fs::create_dir_all(&otro).unwrap();
            std::fs::remove_dir(&carpeta).unwrap();
            std::os::unix::fs::symlink(&otro, dir.join("quimera-inicio-sesion")).unwrap();
            assert!(carpeta_inicio_sesion(&dir).is_err());
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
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
