use std::path::Path;

fn dentro_de_app(ruta: &Path) -> bool {
    ruta.ancestors().any(|parte| parte.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("app")))
}

pub fn fuera_de_paquete(ruta: &Path) -> Result<(), String> {
    let fisica = ruta.ancestors().find_map(|parte| parte.canonicalize().ok());
    if dentro_de_app(ruta) || fisica.as_deref().is_some_and(dentro_de_app) {
        return Err("Elige una carpeta fuera del paquete de una aplicación.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rechaza_paquetes_y_destinos_aun_sin_crear() {
        for ruta in ["/Applications/Quimera.app/Contents/nuevo.png", "/tmp/otra.APP/contenido/nuevo", "/tmp/demo.app"] {
            assert!(fuera_de_paquete(Path::new(ruta)).is_err());
        }
        assert!(fuera_de_paquete(Path::new("/tmp/proyecto/app.css")).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn rechaza_el_destino_fisico_de_un_enlace() {
        let dir = std::env::temp_dir().join(format!("quimera-rutas-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("App.app/Contents")).unwrap();
        std::os::unix::fs::symlink(dir.join("App.app/Contents"), dir.join("alias")).unwrap();
        assert!(fuera_de_paquete(&dir.join("alias/nuevo.png")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
