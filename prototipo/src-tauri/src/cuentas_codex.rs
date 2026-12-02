use fiber_rs::{
    cuentas_codex::{AlmacenCuentas, PREDETERMINADA},
    cuentas_agente::{AlmacenCuentas as AlmacenAgente, Proveedor},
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
    estado_sesion: &'static str,
    detalle: String,
}

#[derive(Serialize)]
pub struct CuentaCodex {
    id: String,
    nombre: String,
    ruta: String,
    sesion_iniciada: bool,
    estado_sesion: &'static str,
    detalle: String,
    predeterminada: bool,
    elegida: bool,
}

#[derive(Serialize)]
pub struct CuentaAgente {
    id: String, nombre: String, ruta: String, sesion_iniciada: bool, detalle: String,
    estado_sesion: &'static str,
    predeterminada: bool, elegida: bool,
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

pub(crate) fn almacen_agente(app: &tauri::AppHandle, proveedor: Proveedor) -> Result<AlmacenAgente, String> {
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").map(PathBuf::from).or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from)).unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber"));
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("No se pudo resolver el directorio de usuario")?;
    Ok(AlmacenAgente::para(&data, Path::new(&home), proveedor))
}

fn bin_agente(proveedor: Proveedor) -> (&'static str, &'static str) { match proveedor { Proveedor::Claude => ("claude", "Claude Code"), Proveedor::Agy => ("agy", "Gravity"), Proveedor::Codex => ("codex", "Codex") } }

fn entorno_comprobacion(proveedor: Proveedor, ruta: &Path, predeterminada: bool) -> std::collections::HashMap<String, String> {
    // Igual que el motor y la terminal: fijar CLAUDE_CONFIG_DIR cambia la entrada del llavero.
    if proveedor == Proveedor::Claude && !predeterminada {
        std::collections::HashMap::from([("CLAUDE_CONFIG_DIR".into(), ruta.to_string_lossy().into_owned())])
    } else { std::collections::HashMap::new() }
}

fn estado_agente_con_bin(proveedor: Proveedor, bin: Option<&Path>, ruta: &Path, predeterminada: bool) -> EstadoCuenta {
    let (id, nombre) = bin_agente(proveedor);
    let categoria = match proveedor {
        Proveedor::Codex => proveedores::sesion_codex_en(bin, ruta),
        Proveedor::Claude => proveedores::sesion_con_entorno(id, bin, Some(&entorno_comprobacion(proveedor, ruta, predeterminada))),
        Proveedor::Agy => proveedores::sesion_agy(bin),
    };
    let (sesion_iniciada, detalle) = match categoria {
        proveedores::SESION_ACTIVA => (true, "Sesión iniciada".into()),
        proveedores::SIN_SESION => (false, "Sin sesión iniciada".into()),
        proveedores::NO_INSTALADO => (false, format!("{nombre} no está instalado")),
        _ if proveedor == Proveedor::Agy => (false, "Gravity no permite comprobar la sesión desde Quimera. Puedes usar tu sesión habitual.".into()),
        _ => (false, format!("No se pudo comprobar la sesión de {nombre}")),
    };
    EstadoCuenta { sesion_iniciada, estado_sesion: categoria, detalle }
}

fn estado_agente(proveedor: Proveedor, ruta: &Path, predeterminada: bool) -> EstadoCuenta {
    let (id, _) = bin_agente(proveedor);
    let bin = proveedores::resolver_binario(id, None);
    estado_agente_con_bin(proveedor, bin.as_deref(), ruta, predeterminada)
}

fn cuenta_agente(store: &AlmacenAgente, proveedor: Proveedor, id: String, nombre: String, elegida: Option<&str>) -> Result<CuentaAgente, String> {
    let ruta = store.ruta(&id)?; let estado = estado_agente(proveedor, &ruta, id == PREDETERMINADA);
    Ok(CuentaAgente { predeterminada: id == PREDETERMINADA, elegida: elegida == Some(id.as_str()), id, nombre, ruta: ruta.to_string_lossy().into_owned(), sesion_iniciada: estado.sesion_iniciada, estado_sesion: estado.estado_sesion, detalle: estado.detalle })
}

#[tauri::command]
pub async fn cuentas_agente_listar(app: tauri::AppHandle, proveedor: String) -> Result<Vec<CuentaAgente>, String> {
    let proveedor = proveedor_agente(&proveedor)?; let store = almacen_agente(&app, proveedor)?;
    tauri::async_runtime::spawn_blocking(move || {
        let elegida = store.elegida()?;
        let bin = proveedores::resolver_binario(bin_agente(proveedor).0, None);
        let mut entradas = vec![(PREDETERMINADA.to_string(), "Predeterminada".to_string(), store.ruta(PREDETERMINADA)?)];
        for c in store.listar()? {
            let ruta = store.ruta(&c.id)?;
            entradas.push((c.id, c.nombre, ruta));
        }
        let bin_ref = bin.as_deref();
        let elegida_ref = elegida.as_deref();
        std::thread::scope(|s| {
            let handles: Vec<_> = entradas
                .into_iter()
                .map(|(id, nombre, ruta)| {
                    s.spawn(move || {
                        let predeterminada = id == PREDETERMINADA;
                        let estado = estado_agente_con_bin(proveedor, bin_ref, &ruta, predeterminada);
                        CuentaAgente {
                            predeterminada,
                            elegida: elegida_ref == Some(id.as_str()),
                            id,
                            nombre,
                            ruta: ruta.to_string_lossy().into_owned(),
                            sesion_iniciada: estado.sesion_iniciada,
                            estado_sesion: estado.estado_sesion,
                            detalle: estado.detalle,
                        }
                    })
                })
                .collect();
            let mut filas = Vec::with_capacity(handles.len());
            for h in handles {
                filas.push(h.join().map_err(|_| "Fallo interno al comprobar cuentas del agente".to_string())?);
            }
            Ok(filas)
        })
    }).await.map_err(|_| "Fallo interno al listar cuentas del agente")?
}
#[tauri::command]
pub async fn cuentas_agente_crear(app: tauri::AppHandle, proveedor: String, nombre: String) -> Result<CuentaAgente, String> {
    let proveedor = proveedor_agente(&proveedor)?; let store = almacen_agente(&app, proveedor)?;
    tauri::async_runtime::spawn_blocking(move || { let c = store.crear(&nombre)?; cuenta_agente(&store, proveedor, c.id, c.nombre, store.elegida()?.as_deref()) }).await.map_err(|_| "Fallo interno al crear cuenta del agente")?
}
#[tauri::command]
pub async fn cuentas_agente_estado(app: tauri::AppHandle, proveedor: String, id: String) -> Result<EstadoCuenta, String> {
    let proveedor = proveedor_agente(&proveedor)?; let ruta = almacen_agente(&app, proveedor)?.ruta(&id)?;
    tauri::async_runtime::spawn_blocking(move || Ok(estado_agente(proveedor, &ruta, id == PREDETERMINADA))).await.map_err(|_| "Fallo interno al comprobar la cuenta")?
}
#[tauri::command]
pub async fn cuentas_agente_elegir(app: tauri::AppHandle, proveedor: String, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || almacen_agente(&app, proveedor_agente(&proveedor)?)?.elegir(&id)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn cuentas_agente_eliminar(app: tauri::AppHandle, proveedor: String, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || almacen_agente(&app, proveedor_agente(&proveedor)?)?.eliminar(&id)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn cuentas_agente_iniciar_sesion(app: tauri::AppHandle, proveedor: String, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let proveedor = proveedor_agente(&proveedor)?; let ruta = almacen_agente(&app, proveedor)?.ruta(&id)?;
        let bin = proveedores::resolver_binario(bin_agente(proveedor).0, None).ok_or("El CLI del agente no está instalado")?;
        let mut comando = comando_terminal_agente(proveedor, &bin, &ruta, id == PREDETERMINADA)?; comando.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let mut child = comando.spawn().map_err(|_| "No se pudo abrir Terminal para el inicio de sesión")?; std::thread::spawn(move || { let _ = child.wait(); }); Ok(())
    }).await.map_err(|e| e.to_string())?
}

fn proveedor_agente(nombre: &str) -> Result<Proveedor, String> { match nombre { "codex" => Ok(Proveedor::Codex), "claude" => Ok(Proveedor::Claude), "agy" => Ok(Proveedor::Agy), _ => Err("Proveedor de agente inválido".into()) } }

fn estado_con_bin(bin: Option<&Path>, ruta: &Path) -> EstadoCuenta {
    let categoria = proveedores::sesion_codex_en(bin, ruta);
    let detalle = match categoria {
        proveedores::SESION_ACTIVA => "Sesión iniciada",
        proveedores::SIN_SESION => "Sin sesión iniciada",
        proveedores::NO_INSTALADO => "Codex no está instalado",
        proveedores::ERROR_DE_EJECUCION => "No se pudo ejecutar Codex para comprobar la sesión",
        _ => "No se pudo comprobar la sesión de Codex",
    };
    EstadoCuenta {
        sesion_iniciada: categoria == proveedores::SESION_ACTIVA,
        estado_sesion: categoria,
        detalle: detalle.into(),
    }
}

fn estado(ruta: &Path) -> EstadoCuenta {
    let bin = proveedores::resolver_binario("codex", None);
    estado_con_bin(bin.as_deref(), ruta)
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
        estado_sesion: estado.estado_sesion,
        detalle: estado.detalle,
    })
}

#[tauri::command]
pub async fn cuentas_codex_listar(app: tauri::AppHandle) -> Result<Vec<CuentaCodex>, String> {
    let store = almacen(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let elegida = store.elegida()?;
        let bin = proveedores::resolver_binario("codex", None);
        let mut entradas = vec![(PREDETERMINADA.to_string(), "Predeterminada".to_string(), store.ruta(PREDETERMINADA)?)];
        for c in store.listar()? {
            let ruta = store.ruta(&c.id)?;
            entradas.push((c.id, c.nombre, ruta));
        }
        let bin_ref = bin.as_deref();
        let elegida_ref = elegida.as_deref();
        std::thread::scope(|s| {
            let handles: Vec<_> = entradas
                .into_iter()
                .map(|(id, nombre, ruta)| {
                    s.spawn(move || {
                        let estado = estado_con_bin(bin_ref, &ruta);
                        CuentaCodex {
                            predeterminada: id == PREDETERMINADA,
                            elegida: elegida_ref == Some(id.as_str()),
                            id,
                            nombre,
                            ruta: ruta.to_string_lossy().into_owned(),
                            sesion_iniciada: estado.sesion_iniciada,
                            estado_sesion: estado.estado_sesion,
                            detalle: estado.detalle,
                        }
                    })
                })
                .collect();
            let mut cuentas = Vec::with_capacity(handles.len());
            for h in handles {
                cuentas.push(h.join().map_err(|_| "Fallo interno al comprobar las cuentas Codex".to_string())?);
            }
            Ok(cuentas)
        })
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
pub async fn cuentas_codex_elegir(app: tauri::AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || almacen(&app)?.elegir(&id)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn cuentas_codex_eliminar(app: tauri::AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || almacen(&app)?.eliminar(&id)).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn cuentas_codex_iniciar_sesion(app: tauri::AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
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
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn agy_iniciar_sesion() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let bin = proveedores::resolver_binario("agy", None).ok_or("Antigravity no está instalado")?;
        let mut comando = comando_terminal_agy(&bin)?;
        comando.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let mut proceso = comando.spawn().map_err(|_| "No se pudo abrir la Terminal para iniciar sesión en Antigravity")?;
        std::thread::spawn(move || { let _ = proceso.wait(); });
        Ok(())
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn agy_estado_sesion() -> EstadoCuenta {
    let categoria = proveedores::sesion_agy(proveedores::resolver_binario("agy", None).as_deref());
    let detalle = match categoria {
        proveedores::NO_INSTALADO => "Antigravity no está instalado",
        _ => "No se puede comprobar la sesión de Antigravity sin iniciar una interacción",
    };
    EstadoCuenta { sesion_iniciada: false, estado_sesion: categoria, detalle: detalle.into() }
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
    comando.raw_arg(argumentos_terminal_windows(bin, "")?);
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

#[cfg(target_os = "macos")]
fn comando_terminal_agente(proveedor: Proveedor, bin: &Path, ruta: &Path, predeterminada: bool) -> Result<Command, String> {
    let (clave, extra) = match proveedor {
        Proveedor::Claude => ("CLAUDE_CONFIG_DIR", " auth login"),
        Proveedor::Agy => ("HOME", ""),
        Proveedor::Codex => ("CODEX_HOME", " login"),
    };
    let shell = if proveedor == Proveedor::Claude && predeterminada {
        format!("env -u CLAUDE_CONFIG_DIR {}{extra}", citar_shell(&bin.to_string_lossy()))
    } else { format!("env {clave}={} {}{extra}", citar_shell(&ruta.to_string_lossy()), citar_shell(&bin.to_string_lossy())) };
    let script = format!("tell application \"Terminal\"\nactivate\ndo script {}\nend tell", citar_applescript(&shell));
    let mut cmd = Command::new("/usr/bin/osascript"); cmd.args(["-e", &script]); Ok(cmd)
}

#[cfg(windows)]
fn comando_terminal_agente(proveedor: Proveedor, bin: &Path, ruta: &Path, predeterminada: bool) -> Result<Command, String> {
    use std::os::windows::process::CommandExt;
    let clave = match proveedor { Proveedor::Claude => "CLAUDE_CONFIG_DIR", Proveedor::Agy => "HOME", Proveedor::Codex => "CODEX_HOME" };
    let subcomando = match proveedor { Proveedor::Claude => " auth login", Proveedor::Codex => " login", Proveedor::Agy => "" };
    let mut cmd = Command::new("cmd");
    if proveedor == Proveedor::Claude && predeterminada { cmd.env_remove(clave); } else { cmd.env(clave, ruta); }
    cmd.raw_arg(argumentos_terminal_windows(bin, subcomando)?); Ok(cmd)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn comando_terminal_agente(_: Proveedor, _: &Path, _: &Path, _: bool) -> Result<Command, String> { Err("Inicio de sesión en Terminal disponible solo en macOS y Windows".into()) }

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
        .raw_arg(argumentos_terminal_windows(bin, " login")?);
    Ok(comando)
}

#[cfg(any(windows, test))]
fn argumentos_terminal_windows(bin: &Path, subcomando: &str) -> Result<String, String> {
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
        r#"/D /V:OFF /C start "" cmd /D /V:OFF /K ""{bin}"{subcomando}""#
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
            argumentos_terminal_windows(Path::new(r"C:\Program Files\Codex\codex.exe"), " login")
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
            assert!(argumentos_terminal_windows(Path::new(ruta), " login").is_err());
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

    #[cfg(target_os = "macos")]
    #[test]
    fn login_claude_usa_auth_login_y_su_directorio() {
        let cmd = comando_terminal_agente(Proveedor::Claude, Path::new("/usr/bin/claude"), Path::new("/tmp/claude-cuenta"), false).unwrap();
        let args: Vec<_> = cmd.get_args().collect();
        let script = args[1].to_string_lossy();
        assert!(script.contains("CLAUDE_CONFIG_DIR='/tmp/claude-cuenta'"));
        assert!(script.contains("/usr/bin/claude' auth login"));
        let cmd = comando_terminal_agente(Proveedor::Claude, Path::new("/usr/bin/claude"), Path::new("/tmp/home/.claude"), true).unwrap();
        let script = cmd.get_args().nth(1).unwrap().to_string_lossy();
        assert!(script.contains("env -u CLAUDE_CONFIG_DIR"));
        assert!(!script.contains("/tmp/home/.claude"));
    }

    #[test]
    fn comprobar_claude_conserva_la_sesion_predeterminada_y_separa_las_otras() {
        let ruta = Path::new("/tmp/claude-cuenta");
        assert!(entorno_comprobacion(Proveedor::Claude, ruta, true).is_empty());
        assert_eq!(entorno_comprobacion(Proveedor::Claude, ruta, false).get("CLAUDE_CONFIG_DIR").map(String::as_str), Some("/tmp/claude-cuenta"));
    }
}
