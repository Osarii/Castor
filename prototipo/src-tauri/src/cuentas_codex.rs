use fiber_rs::{
    cuentas_agente::{AlmacenCuentas, Proveedor, PREDETERMINADA},
    objetivo_proveedores as proveedores,
};
use serde::Serialize;
use std::{
    path::Path,
    process::{Command, Stdio},
};

#[derive(Serialize)]
pub struct EstadoCuenta {
    sesion_iniciada: bool,
    estado_sesion: &'static str,
    detalle: String,
    /// Correo de la cuenta conectada, si el CLI lo guarda en un archivo legible.
    correo: Option<String>,
}

#[derive(Serialize)]
pub struct CuentaAgente {
    id: String,
    nombre: String,
    ruta: String,
    sesion_iniciada: bool,
    estado_sesion: &'static str,
    detalle: String,
    correo: Option<String>,
    predeterminada: bool,
    elegida: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    duplicada_de: Option<String>,
}

pub(crate) fn almacen_agente(
    app: &tauri::AppHandle,
    proveedor: Proveedor,
) -> Result<AlmacenCuentas, String> {
    let data = crate::rutas_datos::directorio_datos(app)?;
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("No se pudo resolver el directorio de usuario")?;
    Ok(AlmacenCuentas::para(&data, Path::new(&home), proveedor))
}

fn bin_agente(proveedor: Proveedor) -> (&'static str, &'static str) {
    match proveedor {
        Proveedor::Claude => ("claude", "Claude Code"),
        Proveedor::Agy => ("agy", "Gravity"),
        Proveedor::Codex => ("codex", "Codex"),
    }
}

fn entorno_comprobacion(
    proveedor: Proveedor,
    ruta: &Path,
    predeterminada: bool,
) -> std::collections::HashMap<String, String> {
    // Igual que el motor y la terminal: fijar CLAUDE_CONFIG_DIR cambia la entrada del llavero.
    if proveedor == Proveedor::Claude && !predeterminada {
        std::collections::HashMap::from([(
            "CLAUDE_CONFIG_DIR".into(),
            ruta.to_string_lossy().into_owned(),
        )])
    } else {
        std::collections::HashMap::new()
    }
}

fn estado_agente_con_bin(
    proveedor: Proveedor,
    bin: Option<&Path>,
    ruta: &Path,
    predeterminada: bool,
) -> EstadoCuenta {
    let (id, nombre) = bin_agente(proveedor);
    let categoria = if bin.is_some() && crate::api_keys::usa_api(id) {
        proveedores::SESION_ACTIVA
    } else { match proveedor {
        Proveedor::Codex => proveedores::sesion_codex_en(bin, ruta),
        Proveedor::Claude => proveedores::sesion_con_entorno(
            id,
            bin,
            Some(&entorno_comprobacion(proveedor, ruta, predeterminada)),
        ),
        Proveedor::Agy => proveedores::sesion_agy(bin),
    }};
    let (sesion_iniciada, detalle) = match categoria {
        proveedores::SESION_ACTIVA => (true, "Sesión iniciada".into()),
        proveedores::SIN_SESION => (false, "Sin sesión iniciada".into()),
        proveedores::NO_INSTALADO => (false, format!("{nombre} no está instalado")),
        proveedores::ERROR_DE_EJECUCION => {
            (false, format!("No se pudo ejecutar {nombre} para comprobar la sesión"))
        }
        _ if proveedor == Proveedor::Agy => (
            false,
            "Pulsa «Comprobar» para consultar la sesión de Antigravity.".into(),
        ),
        _ => (false, format!("No se pudo comprobar la sesión de {nombre}")),
    };
    let correo = sesion_iniciada.then(|| crate::cuentas_correo::correo(proveedor, ruta, predeterminada)).flatten();
    EstadoCuenta {
        sesion_iniciada,
        estado_sesion: categoria,
        detalle,
        correo,
    }
}

fn estado_agente(proveedor: Proveedor, ruta: &Path, predeterminada: bool) -> EstadoCuenta {
    let (id, _) = bin_agente(proveedor);
    let bin = proveedores::resolver_binario(id, None);
    estado_agente_con_bin(proveedor, bin.as_deref(), ruta, predeterminada)
}

fn cuenta_agente(
    store: &AlmacenCuentas,
    proveedor: Proveedor,
    id: String,
    nombre: String,
    elegida: Option<&str>,
) -> Result<CuentaAgente, String> {
    let ruta = store.ruta(&id)?;
    let estado = estado_agente(proveedor, &ruta, id == PREDETERMINADA);
    Ok(CuentaAgente {
        predeterminada: id == PREDETERMINADA,
        elegida: elegida == Some(id.as_str()),
        id,
        nombre,
        ruta: ruta.to_string_lossy().into_owned(),
        sesion_iniciada: estado.sesion_iniciada,
        estado_sesion: estado.estado_sesion,
        detalle: estado.detalle,
        correo: estado.correo,
        duplicada_de: None,
    })
}

#[tauri::command]
pub async fn cuentas_agente_listar(
    app: tauri::AppHandle,
    proveedor: String,
) -> Result<Vec<CuentaAgente>, String> {
    let proveedor = proveedor.parse::<Proveedor>()?;
    let store = almacen_agente(&app, proveedor)?;
    tauri::async_runtime::spawn_blocking(move || {
        let elegida = store.elegida()?;
        let bin = proveedores::resolver_binario(bin_agente(proveedor).0, None);
        let mut entradas = vec![(
            PREDETERMINADA.to_string(),
            "Predeterminada".to_string(),
            store.ruta(PREDETERMINADA)?,
            None,
        )];
        for c in store.listar()? {
            let ruta = store.ruta(&c.id)?;
            entradas.push((c.id, c.nombre, ruta, c.duplicada_de));
        }
        let bin_ref = bin.as_deref();
        let elegida_ref = elegida.as_deref();
        std::thread::scope(|s| {
            let handles: Vec<_> = entradas
                .into_iter()
                .map(|(id, nombre, ruta, duplicada_de)| {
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
                            correo: estado.correo,
                            duplicada_de,
                        }
                    })
                })
                .collect();
            let mut filas = Vec::with_capacity(handles.len());
            for h in handles {
                filas.push(
                    h.join()
                        .map_err(|_| "Fallo interno al comprobar cuentas del agente".to_string())?,
                );
            }
            Ok(filas)
        })
    })
    .await
    .map_err(|_| "Fallo interno al listar cuentas del agente")?
}

#[tauri::command]
pub async fn cuentas_agente_crear(
    app: tauri::AppHandle,
    proveedor: String,
    nombre: String,
) -> Result<CuentaAgente, String> {
    let proveedor = proveedor.parse::<Proveedor>()?;
    let store = almacen_agente(&app, proveedor)?;
    tauri::async_runtime::spawn_blocking(move || {
        let c = store.crear(&nombre)?;
        cuenta_agente(&store, proveedor, c.id, c.nombre, store.elegida()?.as_deref())
    })
    .await
    .map_err(|_| "Fallo interno al crear cuenta del agente")?
}

#[tauri::command]
pub async fn cuentas_agente_estado(
    app: tauri::AppHandle,
    proveedor: String,
    id: String,
) -> Result<EstadoCuenta, String> {
    let proveedor = proveedor.parse::<Proveedor>()?;
    let ruta = almacen_agente(&app, proveedor)?.ruta(&id)?;
    if proveedor == Proveedor::Agy {
        let data = crate::rutas_datos::directorio_datos(&app)?;
        return tauri::async_runtime::spawn_blocking(move || {
            // `agy usage` con el HOME del perfil confirma la sesión de ese perfil
            // sin abrir el aislamiento ni el llavero.
            if let Some(bin) = proveedores::resolver_binario("agy", None) {
                match crate::cuotas::gravity::consultar(&bin, &ruta, std::time::Duration::from_secs(20)) {
                    Ok(_) => return EstadoCuenta { sesion_iniciada: true, estado_sesion: proveedores::SESION_ACTIVA, detalle: "Sesión iniciada".into(), correo: None },
                    Err(motivo) if motivo == crate::cuotas::gravity::SIN_SESION => {
                        return EstadoCuenta { sesion_iniciada: false, estado_sesion: proveedores::SIN_SESION, detalle: motivo, correo: None };
                    }
                    Err(_) => {}
                }
            }
            let mut env = fiber_rs::despacho_real::entorno_base(&data, false);
            fiber_rs::despacho_real::aplicar_cuentas(&mut env, [None, None, Some(&id)]);
            let (estado_sesion, detalle) = fiber_rs::agents::agy::comprobar_sesion(&env);
            EstadoCuenta { sesion_iniciada: estado_sesion == proveedores::SESION_ACTIVA, estado_sesion, detalle, correo: None }
        }).await.map_err(|_| "Fallo interno al comprobar la cuenta de Antigravity".into());
    }
    tauri::async_runtime::spawn_blocking(move || Ok(estado_agente(proveedor, &ruta, id == PREDETERMINADA)))
        .await
        .map_err(|_| "Fallo interno al comprobar la cuenta")?
}

#[tauri::command]
pub async fn cuentas_agente_elegir(
    app: tauri::AppHandle,
    proveedor: String,
    id: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        almacen_agente(&app, proveedor.parse::<Proveedor>()?)?.elegir(&id)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn cuentas_agente_eliminar(
    app: tauri::AppHandle,
    proveedor: String,
    id: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        almacen_agente(&app, proveedor.parse::<Proveedor>()?)?.eliminar(&id)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn cuentas_agente_iniciar_sesion(
    app: tauri::AppHandle,
    proveedor: String,
    id: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let proveedor = proveedor.parse::<Proveedor>()?;
        let ruta = almacen_agente(&app, proveedor)?.ruta(&id)?;
        let bin = proveedores::resolver_binario(bin_agente(proveedor).0, None)
            .ok_or("El CLI del agente no está instalado")?;
        let mut comando = comando_terminal_agente(proveedor, &bin, &ruta, id == PREDETERMINADA)?;
        comando
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = comando
            .spawn()
            .map_err(|_| "No se pudo abrir Terminal para el inicio de sesión")?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Guarda el token de `claude setup-token` en la carpeta de un perfil propio de Claude.
#[tauri::command]
pub async fn cuentas_agente_guardar_token(
    app: tauri::AppHandle,
    proveedor: String,
    id: String,
    token: String,
) -> Result<EstadoCuenta, String> {
    let tipo = proveedor.parse::<Proveedor>()?;
    if tipo != Proveedor::Claude {
        return Err("Solo las cuentas de Claude usan un token guardado.".into());
    }
    if id == PREDETERMINADA {
        return Err("La cuenta predeterminada de Claude usa su inicio de sesión habitual.".into());
    }
    let ruta = almacen_agente(&app, tipo)?.ruta(&id)?;
    tauri::async_runtime::spawn_blocking(move || {
        guardar_token_en(&ruta, &token)?;
        Ok(estado_agente(tipo, &ruta, false))
    })
    .await
    .map_err(|_| "Fallo interno al guardar el token".to_string())?
}

#[cfg(unix)]
fn guardar_token_en(ruta: &Path, token: &str) -> Result<(), String> {
    fiber_rs::agents::guardar_token_claude(ruta, token)
}

#[cfg(not(unix))]
fn guardar_token_en(_ruta: &Path, _token: &str) -> Result<(), String> {
    Err("Guardar el token de Claude solo está disponible en macOS y Linux.".into())
}

#[tauri::command]
pub async fn gemini_iniciar_sesion() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut comando = comando_gemini()?;
        let mut proceso = comando.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
            .spawn().map_err(|_| "No se pudo abrir la terminal de Gemini CLI.")?;
        std::thread::spawn(move || { let _ = proceso.wait(); });
        Ok(())
    }).await.map_err(|e| e.to_string())?
}

#[cfg(any(target_os = "macos", windows))]
fn comando_gemini() -> Result<Command, String> {
    let bin = proveedores::resolver_binario("gemini", None).ok_or("Gemini CLI no está instalado.")?;
    #[cfg(target_os = "macos")]
    return Ok(terminal_macos(&citar_shell(&bin.to_string_lossy())));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new("cmd");
        crate::asistente_proceso::ocultar_ventana(&mut cmd);
        cmd.raw_arg(argumentos_terminal_windows(&bin, "")?);
        Ok(cmd)
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
fn comando_gemini() -> Result<Command, String> {
    Err("Abre una terminal y ejecuta gemini para iniciar sesión.".into())
}

#[cfg(target_os = "macos")]
fn comando_terminal_agente(
    proveedor: Proveedor,
    bin: &Path,
    ruta: &Path,
    predeterminada: bool,
) -> Result<Command, String> {
    let (clave, extra) = match proveedor {
        Proveedor::Claude => ("CLAUDE_CONFIG_DIR", " auth login"),
        Proveedor::Agy => ("HOME", ""),
        Proveedor::Codex => ("CODEX_HOME", " login"),
    };
    let shell = if proveedor == Proveedor::Claude && predeterminada {
        format!(
            "env -u CLAUDE_CONFIG_DIR {}{extra}",
            citar_shell(&bin.to_string_lossy())
        )
    } else {
        format!(
            "env {clave}={} {}{extra}",
            citar_shell(&ruta.to_string_lossy()),
            citar_shell(&bin.to_string_lossy())
        )
    };
    Ok(terminal_macos(&shell))
}

#[cfg(target_os = "macos")]
fn terminal_macos(shell: &str) -> Command {
    let script = format!(
        "tell application \"Terminal\"\nactivate\ndo script {}\nend tell",
        citar_applescript(shell)
    );
    let mut cmd = Command::new("/usr/bin/osascript");
    cmd.args(["-e", &script]);
    cmd
}

#[cfg(windows)]
fn comando_terminal_agente(
    proveedor: Proveedor,
    bin: &Path,
    ruta: &Path,
    predeterminada: bool,
) -> Result<Command, String> {
    use std::os::windows::process::CommandExt;
    let clave = match proveedor {
        Proveedor::Claude => "CLAUDE_CONFIG_DIR",
        Proveedor::Agy => "HOME",
        Proveedor::Codex => "CODEX_HOME",
    };
    let subcomando = match proveedor {
        Proveedor::Claude => " auth login",
        Proveedor::Codex => " login",
        Proveedor::Agy => "",
    };
    let mut cmd = Command::new("cmd");
    crate::asistente_proceso::ocultar_ventana(&mut cmd);
    if proveedor == Proveedor::Claude && predeterminada {
        cmd.env_remove(clave);
    } else {
        cmd.env(clave, ruta);
    }
    cmd.raw_arg(argumentos_terminal_windows(bin, subcomando)?);
    Ok(cmd)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn comando_terminal_agente(_: Proveedor, _: &Path, _: &Path, _: bool) -> Result<Command, String> {
    Err("Inicio de sesión en Terminal disponible solo en macOS y Windows".into())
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

#[cfg(any(windows, test))]
fn argumentos_terminal_windows(bin: &Path, subcomando: &str) -> Result<String, String> {
    let bin = bin.to_str().ok_or("Ruta de ejecutable inválida")?;
    // cmd expande estos caracteres incluso entre comillas; fallar antes de abrir la shell.
    if bin
        .chars()
        .any(|c| c.is_control() || "\"%!&|<>^()".contains(c))
    {
        return Err(
            "La ruta del ejecutable contiene caracteres incompatibles con cmd".into(),
        );
    }
    Ok(format!(
        r#"/D /V:OFF /C start "" cmd /D /V:OFF /K ""{bin}"{subcomando}""#
    ))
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
        let cmd = comando_terminal_agente(
            Proveedor::Codex,
            Path::new("/tmp/codex raro'"),
            Path::new("/tmp/cuenta \"; $(false)"),
            false,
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
        let cmd = comando_terminal_agente(
            Proveedor::Claude,
            Path::new("/usr/bin/claude"),
            Path::new("/tmp/claude-cuenta"),
            false,
        )
        .unwrap();
        let args: Vec<_> = cmd.get_args().collect();
        let script = args[1].to_string_lossy();
        assert!(script.contains("CLAUDE_CONFIG_DIR='/tmp/claude-cuenta'"));
        assert!(script.contains("/usr/bin/claude' auth login"));
        let cmd = comando_terminal_agente(
            Proveedor::Claude,
            Path::new("/usr/bin/claude"),
            Path::new("/tmp/home/.claude"),
            true,
        )
        .unwrap();
        let script = cmd.get_args().nth(1).unwrap().to_string_lossy();
        assert!(script.contains("env -u CLAUDE_CONFIG_DIR"));
        assert!(!script.contains("/tmp/home/.claude"));
    }

    #[test]
    fn comprobar_claude_conserva_la_sesion_predeterminada_y_separa_las_otras() {
        let ruta = Path::new("/tmp/claude-cuenta");
        assert!(entorno_comprobacion(Proveedor::Claude, ruta, true).is_empty());
        assert_eq!(
            entorno_comprobacion(Proveedor::Claude, ruta, false)
                .get("CLAUDE_CONFIG_DIR")
                .map(String::as_str),
            Some("/tmp/claude-cuenta")
        );
    }
}
