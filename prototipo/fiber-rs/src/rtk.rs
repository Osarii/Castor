use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

static BINARIO: OnceLock<PathBuf> = OnceLock::new();
const AJUSTE: &str = "limpiar_salidas_rtk.json";

pub fn configurar_binario(ruta: PathBuf) {
    let _ = BINARIO.set(ruta);
}

pub fn disponible() -> bool {
    cfg!(target_os = "macos")
        && Path::new("/usr/bin/sandbox-exec").is_file()
        && Path::new("/usr/bin/perl").is_file()
        && BINARIO
            .get()
            .is_some_and(|ruta| crate::objetivo_proveedores::es_archivo_ejecutable(ruta))
}

pub fn activo(datos: &Path) -> bool {
    disponible() && fs::read(datos.join(AJUSTE)).ok().as_deref() == Some(b"true")
}

pub fn guardar(datos: &Path, activo: bool) -> Result<(), String> {
    use std::io::Write;

    if activo && !disponible() {
        return Err("RTK requiere el binario empaquetado y el aislamiento de macOS.".into());
    }
    let temporal = datos.join(format!(".rtk-{}.tmp", uuid::Uuid::new_v4()));
    let resultado = (|| {
        fs::create_dir_all(datos)?;
        let mut archivo = crate::datos_locales::opciones_archivo()
            .write(true)
            .create_new(true)
            .open(&temporal)?;
        archivo.write_all(if activo { b"true" } else { b"false" })?;
        fs::rename(&temporal, datos.join(AJUSTE))
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(temporal);
    }
    resultado.map_err(|e| format!("No se pudo guardar el ajuste de RTK: {e}"))
}

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub(crate) use macos::IntentoRtk;
