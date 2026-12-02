//! Permisos de los almacenes locales, sin cambiar el umask del proceso.
use std::{fs, io, path::Path};

pub fn crear_directorio(ruta: &Path) -> io::Result<()> {
    let mut opciones = fs::DirBuilder::new();
    opciones.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        opciones.mode(0o700);
    }
    opciones.create(ruta)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(ruta, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub fn opciones_archivo() -> fs::OpenOptions {
    let mut opciones = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opciones.mode(0o600);
    }
    opciones
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    #[test]
    fn permisos_privados() {
        let ruta = std::env::temp_dir().join(format!("datos-{}", uuid::Uuid::new_v4()));
        crear_directorio(&ruta).unwrap();
        let archivo = opciones_archivo().write(true).create_new(true).open(ruta.join("dato")).unwrap();
        assert_eq!(fs::metadata(&ruta).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(archivo.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        fs::remove_dir_all(ruta).unwrap();
    }
}
