//! PNG persistence shared by the desktop command and platform-independent tests.
use std::{fs::OpenOptions, io::Write, path::Path};

pub const MAX_PNG_BYTES: usize = 36 * 1024 * 1024;

pub fn write_png(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > MAX_PNG_BYTES || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Captura PNG inválida o mayor de 36 MiB".into());
    }
    crate::paquete_app::fuera_de_paquete(path)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(error.to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const PNG: &[u8] = include_bytes!("../icons/32x32.png");

    #[test]
    fn export_preserves_png_and_refuses_overwrite() {
        let path = std::env::temp_dir().join(format!(
            "quimera-export-{}-{}.png",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        write_png(&path, PNG).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), PNG);
        assert!(write_png(&path, PNG).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), PNG);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn invalid_capture_does_not_create_file() {
        let path = std::env::temp_dir().join(format!("quimera-invalid-{}.png", std::process::id()));
        assert!(write_png(&path, b"not a PNG").is_err());
        assert!(!path.exists());
    }
}
