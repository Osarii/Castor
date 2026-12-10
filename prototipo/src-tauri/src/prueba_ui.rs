//! Aislamiento del escritorio de prueba. En release el modo siempre está desactivado.

pub(crate) fn activa() -> bool {
    #[cfg(debug_assertions)]
    {
        datos().is_some()
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

#[cfg(debug_assertions)]
use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};
#[cfg(debug_assertions)]
use tauri::{
    Manager, WebviewWindowBuilder,
    utils::config::{AppDirectoriesOverride, Config},
};

#[cfg(debug_assertions)]
static DATOS: OnceLock<PathBuf> = OnceLock::new();

#[cfg(debug_assertions)]
pub(crate) fn datos() -> Option<&'static Path> {
    DATOS.get().map(PathBuf::as_path)
}

#[cfg(debug_assertions)]
pub(crate) fn configurar(config: &mut Config) -> std::io::Result<()> {
    let bandera = env::var_os("CASTOR_PRUEBA_UI");
    if bandera.as_deref() != Some(OsStr::new("1")) {
        return Ok(());
    }
    // El modo se habilita para la distribución de escritorio con el directorio estándar.
    if config.app.app_directories_override.is_some() {
        return Err(std::io::Error::other(
            "El modo de prueba requiere la configuración estándar de directorios",
        ));
    }
    let real = dirs::data_dir().map(|base| base.join(&config.identifier));
    let copia = env::var_os("CASTOR_DATA_DIR");
    if let Some(datos) = seleccionar(
        true,
        bandera.as_deref(),
        copia.as_deref().map(Path::new),
        real.as_deref(),
    ) {
        #[cfg(target_os = "macos")]
        {
            let version = std::process::Command::new("/usr/bin/sw_vers")
                .arg("-productVersion")
                .output()?;
            let compatible = String::from_utf8_lossy(&version.stdout)
                .split('.')
                .next()
                .and_then(|mayor| mayor.trim().parse::<u32>().ok())
                .is_some_and(|mayor| mayor >= 14);
            if !compatible {
                return Err(std::io::Error::other(
                    "El perfil de prueba de WebKit requiere macOS 14 o posterior",
                ));
            }
        }
        let webview = datos.join("webview");
        match fs::create_dir(&webview) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
        if !fs::symlink_metadata(&webview)?.is_dir() {
            return Err(std::io::Error::other(
                "webview debe ser una carpeta dentro de la copia",
            ));
        }
        config.app.app_directories_override = Some(AppDirectoriesOverride::Root(datos.clone()));
        for ventana in &mut config.app.windows {
            ventana.create = false;
        }
        let _ = DATOS.set(datos);
        return Ok(());
    }
    Err(std::io::Error::other(
        "CASTOR_DATA_DIR debe ser una carpeta existente y separada de los datos de Quimera",
    ))
}

#[cfg(debug_assertions)]
pub(crate) fn perfil<'a, M: Manager<tauri::Wry>>(
    ventana: WebviewWindowBuilder<'a, tauri::Wry, M>,
) -> WebviewWindowBuilder<'a, tauri::Wry, M> {
    let Some(datos) = datos() else { return ventana };
    #[cfg(target_os = "macos")]
    {
        use sha2::{Digest, Sha256};
        // WebKit elige la ruta física del perfil. La ruta canónica distingue cada copia.
        let mut hash = Sha256::new();
        hash.update(b"cr.castor.fde/prueba-ui/webview/");
        hash.update(datos.as_os_str().as_encoded_bytes());
        let mut id = [0; 16];
        id.copy_from_slice(&hash.finalize()[..16]);
        ventana.incognito(false).data_store_identifier(id)
    }
    #[cfg(not(target_os = "macos"))]
    ventana
        .incognito(false)
        .data_directory(datos.join("webview"))
}

#[cfg(debug_assertions)]
fn usuario_prueba(activa: bool) -> Option<serde_json::Value> {
    activa.then(|| {
        serde_json::json!({
            "id": "quimera-prueba-ui",
            "correo": "prueba@quimera.local",
            "nombre": "Usuario de prueba",
            "esFde": false,
            "correoConfirmado": true
        })
    })
}

#[cfg(debug_assertions)]
pub(crate) fn crear_ventanas(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let Some(usuario) = usuario_prueba(activa()) else {
        return Ok(());
    };
    let ruta = datos().unwrap().join("webview/localstorage.json");
    let mut almacen: std::collections::BTreeMap<String, String> = match fs::read(ruta) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Default::default(),
        Err(e) => return Err(e.into()),
    };
    almacen.retain(|clave, _| {
        matches!(
            clave.as_str(),
            "castor:tareas-ui:v1"
                | "castor:recorrido-visto"
                | "castor:chats:v1"
                | "castor:chats:indice:v2"
                | "castor:chats-contexto:v1"
        ) || clave.starts_with("castor:chats:v2:")
    });
    let almacen = serde_json::to_string(&almacen)?;
    let desarrollo = serde_json::to_string(&app.config().build.dev_url)?;
    let estres = env::var_os("CASTOR_ESTRES_PINTADO").as_deref() == Some(OsStr::new("1"));
    let inicio = format!(
        r#"
        (() => {{
            const local = ['tauri://localhost', 'http://tauri.localhost', 'https://tauri.localhost'];
            if (!local.includes(location.protocol + '//' + location.host) &&
                !({desarrollo} && new URL({desarrollo}).origin === location.origin)) return;
            Object.defineProperty(window, '__QUIMERA_USUARIO_PRUEBA__', {{ value: {usuario} }});
            if ({estres}) Object.defineProperty(window, '__QUIMERA_ESTRES_PINTADO__', {{ value: true }});
            const datos = {almacen};
            const marca = 'castor:prueba-ui:semilla-v1';
            if (!Object.keys(datos).length || localStorage.getItem(marca)) return;
            for (const [clave, valor] of Object.entries(datos)) {{
                if (localStorage.getItem(clave) === null) localStorage.setItem(clave, valor);
            }}
            localStorage.setItem(marca, '1');
        }})();
    "#
    );
    for config in &app.config().app.windows {
        let ventana = perfil(WebviewWindowBuilder::from_config(app, config)?);
        let ventana = if config.label == "main" {
            ventana.initialization_script(&inicio)
        } else {
            ventana
        };
        ventana.build()?;
    }
    Ok(())
}

#[cfg(debug_assertions)]
fn seleccionar(
    debug: bool,
    bandera: Option<&OsStr>,
    copia: Option<&Path>,
    real: Option<&Path>,
) -> Option<PathBuf> {
    if !debug || bandera != Some(OsStr::new("1")) {
        return None;
    }
    let copia = copia?.canonicalize().ok()?;
    let real = real?;
    let real = match real.canonicalize() {
        Ok(real) => real,
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound && fs::symlink_metadata(real).is_err() =>
        {
            real.parent()?.canonicalize().ok()?.join(real.file_name()?)
        }
        Err(_) => return None,
    };
    if !copia.is_dir() || copia.starts_with(&real) || real.starts_with(&copia) {
        return None;
    }
    Some(copia)
}

#[cfg(all(test, debug_assertions))]
mod pruebas {
    use super::*;

    #[test]
    fn sin_modo_no_hay_usuario_de_prueba() {
        assert!(!activa());
        assert_eq!(usuario_prueba(activa()), None);
        assert_eq!(
            usuario_prueba(true).unwrap()["correo"],
            "prueba@quimera.local"
        );
    }

    #[test]
    fn exige_debug_bandera_y_una_carpeta_separada_y_existente() {
        let base = env::temp_dir().join(format!("quimera-ui-{}", uuid::Uuid::new_v4()));
        let real = base.join("real");
        let copia = base.join("copia");
        fs::create_dir_all(real.join("subcarpeta")).unwrap();
        fs::create_dir(&copia).unwrap();
        fs::write(base.join("archivo"), "").unwrap();
        let si = Some(OsStr::new("1"));
        for (debug, bandera, ruta, original) in [
            (false, si, Some(copia.as_path()), Some(real.as_path())),
            (true, None, Some(copia.as_path()), Some(real.as_path())),
            (
                true,
                Some(OsStr::new("0")),
                Some(copia.as_path()),
                Some(real.as_path()),
            ),
            (
                true,
                Some(OsStr::new("true")),
                Some(copia.as_path()),
                Some(real.as_path()),
            ),
            (true, si, None, Some(real.as_path())),
            (true, si, Some(copia.as_path()), None),
        ] {
            assert_eq!(seleccionar(debug, bandera, ruta, original), None);
        }
        for ruta in [
            real.clone(),
            real.join("subcarpeta"),
            base.clone(),
            base.join("ausente"),
            base.join("archivo"),
        ] {
            assert_eq!(
                seleccionar(true, si, Some(&ruta), Some(&real)),
                None,
                "{ruta:?}"
            );
        }
        #[cfg(unix)]
        {
            let alias = base.join("alias");
            std::os::unix::fs::symlink(&real, &alias).unwrap();
            assert_eq!(seleccionar(true, si, Some(&alias), Some(&real)), None);
        }
        assert_eq!(
            seleccionar(true, si, Some(&copia), Some(&real)),
            Some(copia.canonicalize().unwrap())
        );
        assert_eq!(
            seleccionar(true, si, Some(&copia), Some(&base.join("sin-instalar"))),
            Some(copia.canonicalize().unwrap())
        );
        fs::remove_dir_all(base).unwrap();
    }
}
