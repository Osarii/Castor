use std::{path::Path, sync::OnceLock};
use tauri::Manager;

static HABILITADO: OnceLock<bool> = OnceLock::new();

pub(crate) fn configurar(app: &tauri::AppHandle) {
    let configurado = std::env::var_os("CASTOR_DATA_DIR");
    let datos_app = app.path().app_data_dir().ok();
    let real_en_debug = std::env::var("QUIMERA_LLAVERO_REAL").as_deref() == Ok("1")
        && !crate::prueba_ui::activa();
    let _ = HABILITADO.set(permitido(
        cfg!(debug_assertions),
        real_en_debug,
        configurado.as_deref().map(Path::new),
        datos_app.as_deref(),
    ));
}

/// En debug el llavero real queda apagado, salvo que se pida con `QUIMERA_LLAVERO_REAL=1`
/// fuera del modo de prueba (por ejemplo, para manejar la app real con el puente de UI).
/// Una carpeta de datos copiada nunca toca el llavero, sea debug o release.
fn permitido(debug: bool, real_en_debug: bool, configurado: Option<&Path>, datos_app: Option<&Path>) -> bool {
    if debug && !real_en_debug {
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
                permitido(false, false, Some(copia), Some(datos_app)),
                None::<String>,
                || { panic!("La copia intentó acceder al llavero") }
            ),
            None
        );
        assert!(!permitido(true, false, None, Some(datos_app)));
        assert!(!permitido(false, false, Some(copia), None));
        assert!(permitido(false, false, Some(datos_app), Some(datos_app)));
        assert!(permitido(false, false, None, Some(datos_app)));
    }

    #[test]
    fn debug_usa_el_llavero_real_solo_si_se_pide_y_nunca_con_una_copia() {
        let datos_app = Path::new("/datos/quimera");
        let copia = Path::new("/datos/medicion");
        assert!(!permitido(true, false, None, Some(datos_app)));
        assert!(permitido(true, true, None, Some(datos_app)));
        assert!(permitido(true, true, Some(datos_app), Some(datos_app)));
        assert!(!permitido(true, true, Some(copia), Some(datos_app)));
        assert!(!permitido(true, true, Some(copia), None));
    }
}
