use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn inspeccionar(ruta: &str, home: &Path) -> Value {
    let expandida = if ruta == "~" {
        home.to_path_buf()
    } else if let Some(resto) = ruta.strip_prefix("~/") {
        home.join(resto)
    } else {
        PathBuf::from(ruta)
    };
    let Ok(canonica) = expandida.canonicalize() else {
        return json!({"ruta": ruta, "canonica": null, "esApp": false});
    };
    let apps = home.join("Quimera/Apps");
    let apps = apps.canonicalize().unwrap_or(apps);
    let es_app = (canonica != apps && canonica.starts_with(&apps))
        || canonica.join("quimera-app.json").is_file();
    json!({"ruta": ruta, "canonica": canonica, "esApp": es_app})
}

pub(super) fn consultar(datos: Value) -> Result<Value, String> {
    let rutas: Vec<String> = serde_json::from_value(datos["rutas"].clone())
        .map_err(|_| "Indica las carpetas de los proyectos.".to_string())?;
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("No se pudo encontrar la carpeta de usuario.")?;
    Ok(Value::Array(
        rutas.iter().map(|ruta| inspeccionar(ruta, &home)).collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_apps_y_resuelve_rutas_equivalentes_sin_escribir_en_el_home_real() {
        let home = std::env::temp_dir().join(format!("quimera-rutas-{}", uuid::Uuid::new_v4()));
        let app = home.join("Quimera/Apps/mini-tickets");
        std::fs::create_dir_all(&app).unwrap();
        let a = inspeccionar("~/Quimera/Apps/mini-tickets", &home);
        let b = inspeccionar(app.join(".").to_str().unwrap(), &home);
        assert_eq!(a["canonica"], b["canonica"]);
        assert_eq!(a["esApp"], true);
        assert_eq!(
            inspeccionar(home.join("Quimera/Apps").to_str().unwrap(), &home)["esApp"],
            false
        );
        let fuera = home.join("otro");
        std::fs::create_dir_all(&fuera).unwrap();
        assert_eq!(inspeccionar(fuera.to_str().unwrap(), &home)["esApp"], false);
        std::fs::write(fuera.join("quimera-app.json"), "{}").unwrap();
        assert_eq!(inspeccionar(fuera.to_str().unwrap(), &home)["esApp"], true);
        #[cfg(unix)]
        {
            let enlace = home.join("enlace");
            std::os::unix::fs::symlink(&app, &enlace).unwrap();
            assert_eq!(
                inspeccionar(enlace.to_str().unwrap(), &home)["canonica"],
                a["canonica"]
            );
        }
        std::fs::remove_dir_all(home).unwrap();
    }
}
