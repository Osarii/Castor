use std::{path::Path, sync::OnceLock};
use tauri::Manager;

static HABILITADO: OnceLock<bool> = OnceLock::new();

pub(crate) fn configurar(app: &tauri::AppHandle) {
    let configurado = std::env::var_os("CASTOR_DATA_DIR");
    let datos_app = app.path().app_data_dir().ok();
    let _ = HABILITADO.set(permitido(
        cfg!(debug_assertions),
        configurado.as_deref().map(Path::new),
        datos_app.as_deref(),
    ));
}

fn permitido(debug: bool, configurado: Option<&Path>, datos_app: Option<&Path>) -> bool {
    if debug {
        return false;
    }
    let Some(configurado) = configurado else {
        return true;
    };
    let Some(datos_app) = datos_app else {
        return false;
    };
    configurado == datos_app
        || match (configurado.canonicalize(), datos_app.canonicalize()) {
            (Ok(configurado), Ok(datos_app)) => configurado == datos_app,
            _ => false,
        }
}

pub(crate) fn habilitado() -> bool {
    HABILITADO.get().copied().unwrap_or(false)
}

pub(crate) fn con_almacen<T>(habilitado: bool, aislado: T, operar: impl FnOnce() -> T) -> T {
    if habilitado { operar() } else { aislado }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn copia_con_otro_directorio_no_ejecuta_la_operacion_de_llavero() {
        let datos_app = Path::new("/datos/quimera");
        let copia = Path::new("/datos/medicion");
        assert_eq!(
            con_almacen(
                permitido(false, Some(copia), Some(datos_app)),
                None::<String>,
                || { panic!("La copia intentó acceder al llavero") }
            ),
            None
        );
        assert!(!permitido(true, None, Some(datos_app)));
        assert!(!permitido(false, Some(copia), None));
        assert!(permitido(false, Some(datos_app), Some(datos_app)));
        assert!(permitido(false, None, Some(datos_app)));
    }
}
