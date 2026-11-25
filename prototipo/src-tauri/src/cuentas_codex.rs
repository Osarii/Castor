use fiber_rs::{
    cuentas_codex::{AlmacenCuentas, PREDETERMINADA},
    objetivo_proveedores as proveedores,
};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tauri::Manager;

#[derive(Serialize)]
pub struct EstadoCuenta {
    sesion_iniciada: bool,
    detalle: String,
}

#[derive(Serialize)]
pub struct CuentaCodex {
    id: String,
    nombre: String,
    ruta: String,
    sesion_iniciada: bool,
    detalle: String,
    predeterminada: bool,
    elegida: bool,
}

fn almacen(app: &tauri::AppHandle) -> Result<AlmacenCuentas, String> {
    let data = std::env::var_os("ORCHESTOR_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or(
            app.path()
                .app_data_dir()
                .map_err(|e| e.to_string())?
                .join("fiber"),
        );
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("No se pudo resolver el directorio de usuario")?;
    Ok(AlmacenCuentas::nuevo(&data, Path::new(&home)))
}

fn estado(ruta: &Path) -> EstadoCuenta {
    let bin = proveedores::resolver_binario("codex", None);
    let categoria = proveedores::sesion_codex_en(bin.as_deref(), ruta);
    let detalle = match categoria {
        proveedores::SESION_ACTIVA => "Sesión iniciada",
        proveedores::SIN_SESION => "Sin sesión iniciada",
        proveedores::NO_INSTALADO => "Codex no está instalado",
        proveedores::ERROR_DE_EJECUCION => "No se pudo ejecutar Codex para comprobar la sesión",
        _ => "No se pudo comprobar la sesión de Codex",
    };
    EstadoCuenta {
        sesion_iniciada: categoria == proveedores::SESION_ACTIVA,
        detalle: detalle.into(),
    }
}

fn cuenta(
    store: &AlmacenCuentas,
    id: String,
    nombre: String,
    elegida: Option<&str>,
) -> Result<CuentaCodex, String> {
    let ruta = store.ruta(&id)?;
    let estado = estado(&ruta);
    Ok(CuentaCodex {
        predeterminada: id == PREDETERMINADA,
        elegida: elegida == Some(id.as_str()),
        id,
        nombre,
        ruta: ruta.to_string_lossy().into_owned(),
        sesion_iniciada: estado.sesion_iniciada,
        detalle: estado.detalle,
    })
}

#[tauri::command]
pub async fn cuentas_codex_listar(app: tauri::AppHandle) -> Result<Vec<CuentaCodex>, String> {
    let store = almacen(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let elegida = store.elegida()?;
        let mut cuentas = vec![cuenta(
            &store,
            PREDETERMINADA.into(),
            "Predeterminada".into(),
            elegida.as_deref(),
        )?];
        for c in store.listar()? {
            cuentas.push(cuenta(&store, c.id, c.nombre, elegida.as_deref())?);
        }
        Ok(cuentas)
    })
    .await
    .map_err(|_| "Fallo interno al listar las cuentas Codex")?
}

#[tauri::command]
pub async fn cuentas_codex_crear(
    app: tauri::AppHandle,
    nombre: String,
) -> Result<CuentaCodex, String> {
    let store = almacen(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let nueva = store.crear(&nombre)?;
        cuenta(&store, nueva.id, nueva.nombre, store.elegida()?.as_deref())
    })
    .await
    .map_err(|_| "Fallo interno al crear la cuenta Codex")?
}

#[tauri::command]
pub async fn cuentas_codex_estado(
    app: tauri::AppHandle,
    id: String,
) -> Result<EstadoCuenta, String> {
    let ruta = almacen(&app)?.ruta(&id)?;
    tauri::async_runtime::spawn_blocking(move || Ok(estado(&ruta)))
        .await
        .map_err(|_| "Fallo interno al comprobar la cuenta Codex")?
}

#[tauri::command]
pub fn cuentas_codex_elegir(app: tauri::AppHandle, id: String) -> Result<(), String> {
    almacen(&app)?.elegir(&id)
}

#[tauri::command]
pub fn cuentas_codex_eliminar(app: tauri::AppHandle, id: String) -> Result<(), String> {
    almacen(&app)?.eliminar(&id)
}

#[tauri::command]
pub fn cuentas_codex_iniciar_sesion(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let ruta = almacen(&app)?.ruta(&id)?;
    let bin = proveedores::resolver_binario("codex", None).ok_or("Codex no está instalado")?;
    let mut comando = comando_terminal(&bin, &ruta)?;
    comando
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut proceso = comando
        .spawn()
        .map_err(|_| "No se pudo abrir la Terminal para iniciar sesión en Codex")?;
    std::thread::spawn(move || {
        let _ = proceso.wait();
    });
    Ok(())
}

#[tauri::command]
pub fn agy_iniciar_sesion() -> Result<(), String> {
    let bin = proveedores::resolver_binario("agy", None).ok_or("Antigravity no está instalado")?;
    let mut comando = comando_terminal_agy(&bin)?;
    comando.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut proceso = comando.spawn().map_err(|_| "No se pudo abrir la Terminal para iniciar sesión en Antigravity")?;
    std::thread::spawn(move || { let _ = proceso.wait(); });
    Ok(())
}

#[tauri::command]
pub fn agy_estado_sesion() -> EstadoCuenta {
    let categoria = proveedores::sesion_agy(proveedores::resolver_binario("agy", None).as_deref());
    let detalle = match categoria {
        proveedores::NO_INSTALADO => "Antigravity no está instalado",
        _ => "No se puede comprobar la sesión de Antigravity sin iniciar una interacción",
    };
    EstadoCuenta { sesion_iniciada: false, detalle: detalle.into() }
}

#[cfg(target_os = "macos")]
fn comando_terminal_agy(bin: &Path) -> Result<Command, String> {
    let shell = citar_shell(&bin.to_string_lossy());
    let script = format!("tell application \"Terminal\"\nactivate\ndo script {}\nend tell", citar_applescript(&shell));
    let mut comando = Command::new("/usr/bin/osascript");
    comando.args(["-e", &script]);
    Ok(comando)
}

#[cfg(windows)]
fn comando_terminal_agy(bin: &Path) -> Result<Command, String> {
    use std::os::windows::process::CommandExt;
    let mut comando = Command::new("cmd");
    comando.raw_arg(argumentos_terminal_windows(bin)?);
    Ok(comando)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn comando_terminal_agy(_: &Path) -> Result<Command, String> {
    Err("Inicio de sesión en Terminal disponible solo en macOS y Windows".into())
}

#[cfg(target_os = "macos")]
fn comando_terminal(bin: &Path, ruta: &Path) -> Result<Command, String> {
    let shell = format!(
        "env CODEX_HOME={} {} login",
        citar_shell(&ruta.to_string_lossy()),
        citar_shell(&bin.to_string_lossy())
    );
    let script = format!(
        "tell application \"Terminal\"\nactivate\ndo script {}\nend tell",
        citar_applescript(&shell)
    );
    let mut comando = Command::new("/usr/bin/osascript");
    comando.args(["-e", &script]);
    Ok(comando)
}

#[cfg(any(target_os = "macos", test))]
fn citar_shell(texto: &str) -> String {
    format!("'{}'", texto.replace('\'', "'\\''"))
}

#[cfg(any(target_os = "macos", test))]
fn citar_applescript(texto: &str) -> String {
    format!(
        "\"{}\"",
        texto
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    )
}

#[cfg(windows)]
fn comando_terminal(bin: &Path, ruta: &Path) -> Result<Command, String> {
    use std::os::windows::process::CommandExt;
    let mut comando = Command::new("cmd");
    comando
        .env("CODEX_HOME", ruta)
        .raw_arg(argumentos_terminal_windows(bin)?);
    Ok(comando)
}

#[cfg(any(windows, test))]
fn argumentos_terminal_windows(bin: &Path) -> Result<String, String> {
    let bin = bin.to_str().ok_or("Ruta de Codex inválida")?;
    // cmd expande estos caracteres incluso entre comillas; fallar antes de abrir la shell.
    if bin
        .chars()
        .any(|c| c.is_control() || "\"%!&|<>^()".contains(c))
    {
        return Err(
            "La ruta del ejecutable Codex contiene caracteres incompatibles con cmd".into(),
        );
    }
    Ok(format!(
        r#"/D /V:OFF /C start "" cmd /D /V:OFF /K ""{bin}" login""#
    ))
}

#[cfg(not(any(target_os = "macos", windows)))]
fn comando_terminal(_: &Path, _: &Path) -> Result<Command, String> {
    Err("Inicio de sesión en Terminal disponible solo en macOS y Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapa_shell_y_applescript_sin_interpolar_rutas() {
        assert_eq!(
            citar_shell("a'b $HOME;$(comando)"),
            "'a'\\''b $HOME;$(comando)'"
        );
        assert_eq!(citar_applescript("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
    }

    #[test]
    fn windows_cita_binario_y_rechaza_expansion_de_shell() {
        assert!(
            argumentos_terminal_windows(Path::new(r"C:\Program Files\Codex\codex.exe"))
                .unwrap()
                .contains(r#""C:\Program Files\Codex\codex.exe" login"#)
        );
        for ruta in [
            "codex%PATH%.exe",
            "codex!VAR!.exe",
            "codex\".exe",
            "codex&otro.exe",
            "codex\n.exe",
        ] {
            assert!(argumentos_terminal_windows(Path::new(ruta)).is_err());
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn login_construye_comando_sin_abrir_terminal() {
        let cmd = comando_terminal(
            Path::new("/tmp/codex raro'"),
            Path::new("/tmp/cuenta \"; $(false)"),
        )
        .unwrap();
        assert_eq!(cmd.get_program(), "/usr/bin/osascript");
        let args: Vec<_> = cmd.get_args().collect();
        assert_eq!(args[0], "-e");
        assert!(args[1].to_string_lossy().contains("CODEX_HOME="));
        assert!(args[1].to_string_lossy().contains(" login"));
    }
}
