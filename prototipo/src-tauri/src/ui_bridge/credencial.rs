use std::{fs, io::{self, Write}, path::{Path, PathBuf}};

pub(super) fn guardar(dir: &Path, contenido: &str) -> io::Result<PathBuf> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)?;
    let meta = fs::symlink_metadata(dir)?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(io::Error::other("El directorio del puente debe ser privado y sin enlaces"));
    }
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    let temporal = dir.join(format!(".ui-bridge-{}", uuid::Uuid::new_v4()));
    let mut opciones = fs::OpenOptions::new();
    opciones.write(true).create_new(true); // create_new rechaza enlaces, incluso colgantes.
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        opciones.mode(0o600);
    }
    let destino = dir.join("ui-bridge.json");
    let resultado = (|| {
        let mut archivo = opciones.open(&temporal)?;
        archivo.write_all(contenido.as_bytes())?;
        drop(archivo);
        // Reemplaza la entrada de directorio sin seguir un posible enlace previo.
        fs::rename(&temporal, &destino)?;
        Ok(destino)
    })();
    if resultado.is_err() { let _ = fs::remove_file(temporal); }
    resultado
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};
    #[test]
    fn token_privado_sin_seguir_enlaces() {
        let base = std::env::temp_dir().join(format!("bridge-{}", uuid::Uuid::new_v4()));
        let dir = base.join("privado");
        let destino = guardar(&dir, "token").unwrap();
        assert_eq!(fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(fs::metadata(&destino).unwrap().permissions().mode() & 0o777, 0o600);
        let ajeno = base.join("ajeno");
        fs::write(&ajeno, "original").unwrap();
        fs::remove_file(&destino).unwrap();
        symlink(&ajeno, &destino).unwrap();
        guardar(&dir, "nuevo").unwrap();
        assert_eq!(fs::read_to_string(&ajeno).unwrap(), "original");
        symlink(&dir, base.join("enlace")).unwrap();
        assert!(guardar(&base.join("enlace"), "no").is_err());
        fs::remove_dir_all(base).unwrap();
    }
}
