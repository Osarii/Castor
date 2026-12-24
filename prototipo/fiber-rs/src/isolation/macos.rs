//! Implementación de aislamiento en macOS mediante `sandbox-exec` (Seatbelt)
//! con lectura por lista positiva y sin acceso al llavero del usuario.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::agents::CLAUDE_OAUTH;
use crate::isolation::{Aislamiento, CanalSalida, SalidaAislada, SolicitudAislada};

pub struct AislamientoMacOs;

fn escapar_sb(ruta: &str) -> String {
    ruta.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Construye el perfil Seatbelt equivalente a `buildTestSandboxProfile` y `agy-provider.mjs`.
pub fn construir_perfil_seatbelt(solicitud: &SolicitudAislada) -> String {
    let mut lineas = vec![
        "(version 1)".to_string(),
        "(allow default)".to_string(),
        "(deny file-write*)".to_string(),
        "(allow file-write* (literal \"/dev/null\"))".to_string(),
        "(allow file-write* (literal \"/dev/tty\"))".to_string(),
        "(allow file-write* (regex #\"^/dev/fd/\"))".to_string(),
    ];
    lineas.extend(super::privado::escritura_herramientas_macos());

    for ruta in &solicitud.escritura_rw {
        let s = escapar_sb(&ruta.to_string_lossy());
        lineas.push(format!("(allow file-write* (subpath \"{s}\"))"));
    }

    if !solicitud.permitir_red || solicitud.modo == super::ModoAislamiento::Pruebas || solicitud.limpiar_descendientes {
        lineas.push("(deny network*)".to_string());
        if solicitud.modo == super::ModoAislamiento::Pruebas || solicitud.limpiar_descendientes {
            lineas.push(r#"(allow network-bind network-inbound (local ip "localhost:*"))"#.into());
            // Una ventana de Tauri (WebKit) no abre ni una página local sin el socket de nombres del sistema.
            // Las conexiones siguen limitadas a localhost; solo se permite consultar nombres.
            lineas.push(r#"(allow network-outbound (remote ip "localhost:*") (literal "/private/var/run/mDNSResponder"))"#.into());
        }
        // Seatbelt exige localhost para loopback; rechaza direcciones IP literales.
        if let super::ModoAislamiento::VistaLocal(puerto) = solicitud.modo {
            lineas.push(format!("(allow network-bind network-inbound (local ip \"localhost:{puerto}\"))"));
        }
        if let super::ModoAislamiento::RecorridoLocal(puertos) = solicitud.modo {
            for puerto in puertos.into_iter().filter(|&p| p != 0) {
                lineas.push(format!(r#"(allow network-bind network-inbound (local ip "localhost:{puerto}"))"#));
                lineas.push(format!(r#"(allow network-outbound (remote ip "localhost:{puerto}"))"#));
            }
        }
        // Sockets Unix dentro del TMPDIR del proceso (IPC local, p. ej. la instancia única de Chromium): no son red.
        let tmp = tmp_solicitud(solicitud);
        let t = escapar_sb(&tmp.to_string_lossy());
        lineas.push(format!("(allow network-bind network-inbound (local unix-socket (subpath \"{t}\")))"));
        lineas.push(format!("(allow network-outbound (remote unix-socket (subpath \"{t}\")))"));
    }

    if !solicitud.permitir_llavero_agy {
        lineas.push("(deny process-exec (literal \"/usr/bin/security\"))".to_string());
    }

    let comun = super::git_worktree::directorio_comun(&solicitud.cwd);
    lineas.push(super::privado::perfil(solicitud, comun.as_deref()));
    if let Some(comun) = comun {
        let comun = escapar_sb(&comun.to_string_lossy());
        lineas.push(format!("(deny file-write* (subpath \"{comun}\"))"));
        let enlace = solicitud.cwd.canonicalize().unwrap_or_else(|_| solicitud.cwd.clone()).join(".git");
        lineas.push(format!("(deny file-write* (literal \"{}\"))", escapar_sb(&enlace.to_string_lossy())));
    }
    for ruta in &solicitud.denegadas {
        lineas.push(format!("(deny file-read* file-write* (subpath \"{}\"))", escapar_sb(&ruta.to_string_lossy())));
    }
    if solicitud.env.iter().any(|(k, v)| k == "QUIMERA_DEPENDENCIAS_FIJAS" && v == "1") {
        let raiz = solicitud.cwd.canonicalize().unwrap_or_else(|_| solicitud.cwd.clone());
        lineas.push(super::privado::dependencias_solo_lectura(&raiz));
    }
    lineas.join("\n")
}

fn tmp_solicitud(solicitud: &SolicitudAislada) -> std::path::PathBuf {
    solicitud.env.iter().find(|(k, _)| k == "TMPDIR").map(|(_, v)| v.into()).unwrap_or_else(std::env::temp_dir)
}

fn preparar_entorno_git(sol: &mut SolicitudAislada) -> Result<crate::permisos_proceso::Temporal, String> {
    use std::os::unix::fs::DirBuilderExt;
    let tmp = std::env::temp_dir().canonicalize().map_err(|e| format!("Temporal de Git inválido: {e}"))?
        .join(format!("quimera-git-{}", uuid::Uuid::new_v4()));
    std::fs::DirBuilder::new().mode(0o700).create(&tmp).map_err(|e| format!("No se pudo crear el temporal de Git: {e}"))?;
    let temporal = crate::permisos_proceso::Temporal(tmp.clone());
    let config = tmp.join("git-config-vacio");
    std::fs::File::create(&config).map_err(|e| format!("No se pudo crear la configuración vacía de Git: {e}"))?;
    sol.escritura_rw.push(tmp.clone());
    sol.env.retain(|(k, _)| !k.starts_with("GIT_") && k != "TMPDIR");
    sol.env.extend([
        ("TMPDIR".into(), tmp.to_string_lossy().into_owned()),
        ("GIT_CONFIG_GLOBAL".into(), config.to_string_lossy().into_owned()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        // git status puede leer el índice sin intentar actualizarlo.
        ("GIT_OPTIONAL_LOCKS".into(), "0".into()),
        ("GIT_TERMINAL_PROMPT".into(), "0".into()),
        ("GIT_CONFIG_COUNT".into(), "3".into()),
        ("GIT_CONFIG_KEY_0".into(), "credential.helper".into()),
        ("GIT_CONFIG_VALUE_0".into(), String::new()),
        ("GIT_CONFIG_KEY_1".into(), "core.fsmonitor".into()),
        ("GIT_CONFIG_VALUE_1".into(), "false".into()),
        ("GIT_CONFIG_KEY_2".into(), "core.hooksPath".into()),
        ("GIT_CONFIG_VALUE_2".into(), "/dev/null".into()),
    ]);
    Ok(temporal)
}

const OUTPUT_LIMIT: usize = 8_000_000;
type OutputCallback = Arc<dyn Fn(CanalSalida, &str) + Send + Sync + 'static>;

fn validar_sesion(solicitud: &SolicitudAislada) -> Result<Option<&str>, String> {
    // Solo Gravity (agy) puede abrir el llavero, y únicamente con el opt-in por corrida.
    if solicitud.permitir_llavero_agy && solicitud.modo != crate::isolation::ModoAislamiento::TokenRestringidoAgy {
        return Err("KEYCHAIN_ISOLATION_UNSUPPORTED: el llavero está bloqueado en el proceso aislado".into());
    }
    let valor = |clave| solicitud.env.iter().rev().find(|(k, _)| k == clave).map(|(_, v)| v.as_str());
    let token = valor(CLAUDE_OAUTH).filter(|v| !v.trim().is_empty());
    if let Some(dir) = valor("CLAUDE_CONFIG_DIR") {
        if token.is_none() && valor("ANTHROPIC_API_KEY").is_none() && !std::path::Path::new(dir).join(".credentials.json").is_file() {
            return Err("CLAUDE_PRIVATE_SESSION_REQUIRED: genera un token con claude setup-token y guárdalo en la carpeta de la cuenta con scripts/guardar-token-claude.sh, o usa una sesión propia por archivo".into());
        }
    }
    Ok(token)
}

fn redactar<'a>(texto: std::borrow::Cow<'a, str>, token: Option<&str>) -> std::borrow::Cow<'a, str> {
    match token {
        Some(token) if texto.contains(token) => texto.replace(token, "[redactado]").into(),
        _ => texto,
    }
}

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

fn grupo_vivo(pgid: i32) -> bool {
    // EPERM también significa que todavía hay un miembro del grupo.
    unsafe { kill(-pgid, 0) == 0 || std::io::Error::last_os_error().raw_os_error() == Some(1) }
}

fn terminar_grupo(pgid: i32, child: &mut std::process::Child, timeout: bool) -> Result<(), String> {
    if timeout {
        unsafe { kill(-pgid, 15); }
        let inicio = std::time::Instant::now();
        while grupo_vivo(pgid) && inicio.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    if grupo_vivo(pgid) { unsafe { kill(-pgid, 9); } }
    child.wait().map_err(|e| format!("MACOS_SANDBOX_WAIT: {e}"))?;
    let inicio = std::time::Instant::now();
    while grupo_vivo(pgid) && inicio.elapsed() < Duration::from_secs(1) {
        std::thread::sleep(Duration::from_millis(20));
    }
    if grupo_vivo(pgid) {
        return Err("TERMINATION_UNCONFIRMED: quedan descendientes".into());
    }
    Ok(())
}

fn cerrar_descendientes(pgid: i32, child: &mut std::process::Child, limpiar: bool) -> Result<bool, String> {
    if !grupo_vivo(pgid) { return Ok(false); }
    terminar_grupo(pgid, child, false)?;
    if !limpiar {
        return Err("TERMINATION_LEAK: el hijo salió con descendientes activos".into());
    }
    Ok(true)
}

/// Tras salir (o cerrarse) el proceso principal, cuánto se espera el EOF de la tubería.
/// Un nieto que heredó stdout/stderr no puede retener la lectura más que esto.
const GRACIA_LECTURA: Duration = Duration::from_secs(2);
pub const AVISO_LECTURA_CORTADA: &str = "Quimera dejó de leer la salida: un proceso descendiente mantenía abierta la tubería";
pub const AVISO_DESCENDIENTES_SEPARADOS: &str = "Quimera cerró procesos descendientes que se habían separado del grupo";

/// Espera datos en `fd` en tramos cortos; `false` si hay que dejar de leer.
fn esperar_lectura(fd: i32, abandonar: &AtomicBool) -> bool {
    loop {
        if abandonar.load(Ordering::SeqCst) { return false; }
        let mut p = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        match unsafe { libc::poll(&mut p, 1, 100) } {
            0 => continue,
            n if n > 0 => return true,
            _ if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted => continue,
            _ => return false,
        }
    }
}

fn leer_salida(mut pipe: impl Read + std::os::fd::AsRawFd + Send + 'static, bytes: std::sync::Arc<std::sync::atomic::AtomicUsize>, excedido: std::sync::Arc<AtomicBool>, abandonar: Arc<AtomicBool>, canal: CanalSalida, callback: Option<OutputCallback>, token: Option<Arc<str>>) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut salida = Vec::new();
        let mut trozo = [0; 8192];
        let mut linea = Vec::new();
        let fd = pipe.as_raw_fd();
        while esperar_lectura(fd, &abandonar) {
            let n = match pipe.read(&mut trozo) {
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            };
            if n == 0 { break; }
            let previo = bytes.fetch_add(n, Ordering::SeqCst);
            if previo + n > OUTPUT_LIMIT { excedido.store(true, Ordering::SeqCst); }
            if salida.len() < OUTPUT_LIMIT {
                salida.extend_from_slice(&trozo[..n.min(OUTPUT_LIMIT - salida.len())]);
            }
            if let Some(callback) = &callback {
                for byte in &trozo[..n] {
                    if *byte == b'\n' {
                        callback(canal, &redactar(String::from_utf8_lossy(&linea), token.as_deref()));
                        linea.clear();
                    } else { linea.push(*byte); }
                }
            }
        }
        if !linea.is_empty() { if let Some(callback) = &callback { callback(canal, &redactar(String::from_utf8_lossy(&linea), token.as_deref())); } }
        redactar(String::from_utf8_lossy(&salida), token.as_deref()).into_owned()
    })
}

/// Al salir de la ejecución por cualquier camino, cierra a los descendientes que se
/// separaron del grupo y suelta a los lectores, para que nada retenga la tubería.
struct Cierre {
    arbol: super::descendientes::Arbol,
    abandonar: Arc<AtomicBool>,
}

impl Drop for Cierre {
    fn drop(&mut self) {
        self.arbol.terminar_escapados();
        self.abandonar.store(true, Ordering::SeqCst);
    }
}

/// Une a los lectores; si el EOF no llega en `GRACIA_LECTURA`, los suelta.
/// Devuelve también si hubo que cortar la lectura.
fn unir_lectores(stdout: std::thread::JoinHandle<String>, stderr: std::thread::JoinHandle<String>, abandonar: &AtomicBool) -> Result<(String, String, bool), String> {
    let inicio = std::time::Instant::now();
    while !(stdout.is_finished() && stderr.is_finished()) && inicio.elapsed() < GRACIA_LECTURA {
        std::thread::sleep(Duration::from_millis(10));
    }
    let cortada = !(stdout.is_finished() && stderr.is_finished());
    if cortada { abandonar.store(true, Ordering::SeqCst); }
    let stdout = stdout.join().map_err(|_| "MACOS_STDOUT_PANIC")?;
    let stderr = stderr.join().map_err(|_| "MACOS_STDERR_PANIC")?;
    Ok((stdout, stderr, cortada))
}

impl Aislamiento for AislamientoMacOs {
    fn nombre(&self) -> &'static str { "macos-sandbox-exec" }

    fn ejecutar(&self, solicitud: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.ejecutar_cancelable(solicitud, &AtomicBool::new(false))
    }

    fn ejecutar_cancelable(&self, solicitud: &SolicitudAislada, cancelado: &AtomicBool) -> Result<SalidaAislada, String> {
        self.ejecutar_cancelable_interno(solicitud, cancelado, None)
    }

    fn ejecutar_cancelable_con_lineas(&self, solicitud: &SolicitudAislada, cancelado: &AtomicBool, callback: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
        let (tx, rx) = std::sync::mpsc::channel::<(CanalSalida, String)>();
        std::thread::scope(|scope| {
            let lector = scope.spawn(|| for (canal, linea) in rx { callback(canal, &linea); });
            let salida = self.ejecutar_cancelable_interno(solicitud, cancelado, Some(Arc::new(move |canal, linea| { let _ = tx.send((canal, linea.to_owned())); })));
            lector.join().map_err(|_| "MACOS_CALLBACK_PANIC")?;
            salida
        })
    }
}

impl AislamientoMacOs {
    fn ejecutar_cancelable_interno(&self, solicitud: &SolicitudAislada, cancelado: &AtomicBool, callback: Option<OutputCallback>) -> Result<SalidaAislada, String> {
        if cancelado.load(Ordering::SeqCst) { return Err("CANCELLED".into()); }
        let mut protegida = solicitud.clone();
        let _temporal = if super::git_worktree::directorio_comun(&protegida.cwd).is_some() {
            Some(preparar_entorno_git(&mut protegida)?)
        } else { None };
        let solicitud = &protegida;
        let token = validar_sesion(solicitud)?.map(Arc::<str>::from);
        // También cubre el proceso padre del sandbox nativo; nunca se degrada sin Seatbelt.
        // shortcut: Codex puede rechazar Seatbelt anidado; habilitar compatibilidad solo con protección equivalente.
        let mut cmd = Command::new("/usr/bin/sandbox-exec");
        cmd.arg("-p").arg(construir_perfil_seatbelt(solicitud)).arg(&solicitud.programa);
        cmd.args(&solicitud.args).current_dir(&solicitud.cwd).stdin(Stdio::null())
            .stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0).env_clear();
        for clave in ["PATH", "HOME", "TMPDIR", "USER", "LOGNAME"] {
            if let Some(valor) = std::env::var_os(clave) { cmd.env(clave, valor); }
        }
        cmd.env("LANG", std::env::var_os("LANG").unwrap_or_else(|| "en_US.UTF-8".into()))
            .env("TERM", "dumb").env("NO_COLOR", "1");
        if let Some(nav) = super::navegador_permitido(solicitud) {
            for (k, v) in super::navegador::variables(nav) { cmd.env(k, v); }
            // Chromium en macOS ignora TMPDIR (usa la temporal del sistema); así queda en la carpeta permitida.
            if nav.chromium { cmd.env("MAC_CHROMIUM_TMPDIR", tmp_solicitud(solicitud)); }
        }
        for (k, v) in &solicitud.env { cmd.env(k, v); }
        let mut child = cmd.spawn().map_err(|e| format!("MACOS_SANDBOX_EXEC: no se pudo lanzar {}: {e}", solicitud.programa))?;
        let pgid = child.id() as i32;
        let mut huella = crate::huella_sistema::Grupo::nuevo(pgid);
        let abandonar = Arc::new(AtomicBool::new(false));
        let mut cierre = Cierre { arbol: super::descendientes::Arbol::nuevo(pgid), abandonar: abandonar.clone() };
        let bytes = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let excedido = std::sync::Arc::new(AtomicBool::new(false));
        let stdout = leer_salida(child.stdout.take().unwrap(), bytes.clone(), excedido.clone(), abandonar.clone(), CanalSalida::Stdout, callback.clone(), token.clone());
        let stderr = leer_salida(child.stderr.take().unwrap(), bytes.clone(), excedido.clone(), abandonar.clone(), CanalSalida::Stderr, callback.clone(), token);
        let inicio = std::time::Instant::now();
        let mut silencio = super::silencio::Vigilancia::nueva(solicitud.silence_timeout_ms);
        let procesos_cerrados;
        let estado = loop {
            if let Some(grupo) = &mut huella { grupo.observar(); }
            cierre.arbol.observar();
            let motivo = if cancelado.load(Ordering::SeqCst) { Some("CANCELLED".to_string()) }
                else if excedido.load(Ordering::SeqCst) { Some("OUTPUT_LIMIT".to_string()) }
                else if solicitud.timeout_ms.is_some_and(|ms| inicio.elapsed() >= Duration::from_millis(ms)) {
                    Some(format!("TIMEOUT: {} excedió {} ms", solicitud.programa, solicitud.timeout_ms.unwrap()))
                } else { silencio.comprobar(bytes.load(Ordering::SeqCst)) };
            if let Some(motivo) = motivo {
                terminar_grupo(pgid, &mut child, motivo.starts_with("TIMEOUT:") || motivo.starts_with("SILENCIO:"))
                    .map_err(|e| if motivo.starts_with("SILENCIO:") { format!("{motivo}; {e}") } else { e })?;
                cierre.arbol.terminar_escapados();
                unir_lectores(stdout, stderr, &abandonar)?;
                return Err(motivo);
            }
            match child.try_wait() {
                Ok(Some(estado)) => {
                    cierre.arbol.observar_ahora();
                    procesos_cerrados = cerrar_descendientes(pgid, &mut child, solicitud.limpiar_descendientes)?;
                    break estado;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(15)),
                Err(e) => { terminar_grupo(pgid, &mut child, false)?; return Err(format!("MACOS_SANDBOX_WAIT: {e}")); }
            }
        };
        let separados = cierre.arbol.terminar_escapados();
        let (stdout, mut stderr, cortada) = unir_lectores(stdout, stderr, &abandonar)?;
        for (aviso, ocurrio) in [(AVISO_DESCENDIENTES_SEPARADOS, separados), (AVISO_LECTURA_CORTADA, cortada)] {
            if ocurrio { stderr.push_str(&format!("\n{aviso}\n")); }
        }
        if procesos_cerrados {
            stderr.push_str(&format!("\n{}\n", super::AVISO_PROCESOS_PRUEBAS));
            if let Some(callback) = callback { callback(CanalSalida::Stderr, super::AVISO_PROCESOS_PRUEBAS); }
        }
        if excedido.load(Ordering::SeqCst) { return Err("OUTPUT_LIMIT".into()); }
        Ok(SalidaAislada { exit_code: estado.code().unwrap_or(-1), stdout, stderr })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::ModoAislamiento;
    use std::path::PathBuf;
    use std::sync::Mutex;

    fn solicitud(programa: &str, args: &[&str]) -> SolicitudAislada {
        SolicitudAislada {
            limpiar_descendientes: false,
            programa: programa.into(), args: args.iter().map(|s| (*s).into()).collect(),
            cwd: PathBuf::from("/tmp"), lectura_rx: vec![], escritura_rw: vec![],
            permitir_red: false, modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false, env: vec![], timeout_ms: None, silence_timeout_ms: None,
        }
    }

    #[test]
    fn limpieza_de_pruebas_preserva_salida_y_no_relaja_los_comandos_del_agente() {
        for (modo, codigo) in [(ModoAislamiento::Pruebas, 0), (ModoAislamiento::Pruebas, 7), (ModoAislamiento::ContenedorEstricto, 0)] {
            let mut child = Command::new("/bin/sh").args(["-c", &format!("sleep 60 >/dev/null 2>&1 & exit {codigo}")])
                .process_group(0).spawn().unwrap();
            let pgid = child.id() as i32;
            let estado = child.wait().unwrap();
            assert!(grupo_vivo(pgid));
            let limpieza = cerrar_descendientes(pgid, &mut child, modo == ModoAislamiento::Pruebas);
            assert!(!grupo_vivo(pgid));
            assert_eq!(estado.code(), Some(codigo));
            if modo == ModoAislamiento::Pruebas { assert_eq!(limpieza.unwrap(), true); }
            else { assert!(limpieza.unwrap_err().contains("TERMINATION_LEAK")); }
        }
    }

    #[test]
    fn pruebas_solo_agregan_loopback_al_perfil_estricto_del_agente() {
        let mut sol = solicitud("/usr/bin/true", &[]);
        let perfil = construir_perfil_seatbelt(&sol);
        sol.modo = ModoAislamiento::Pruebas;
        sol.limpiar_descendientes = true;
        let local = construir_perfil_seatbelt(&sol);
        assert!(local.contains("(deny network*)"));
        assert!(!perfil.contains("localhost:*"));
        assert_eq!(local.lines().filter(|l| !l.contains("localhost:*")).collect::<Vec<_>>().join("\n"), perfil.lines().collect::<Vec<_>>().join("\n"));
        assert!(local.contains("mDNSResponder"), "sin este socket las ventanas de Tauri quedan en blanco");
        assert!(!perfil.contains("mDNSResponder"), "el agente no gana la consulta de nombres");
        sol.modo = ModoAislamiento::ProyectoPrivado;
        assert!(construir_perfil_seatbelt(&sol).contains("localhost:*"));
        sol.permitir_red = true;
        assert!(construir_perfil_seatbelt(&sol).contains("(deny network*)"));
        sol.limpiar_descendientes = false;
        assert!(!construir_perfil_seatbelt(&sol).contains("localhost:*"));
    }

    #[test]
    fn perfiles_locales_solo_agregan_los_puertos_autorizados() {
        let mut sol = solicitud("/usr/bin/true", &[]);
        // Los modos locales también ajustan la lectura; aquí solo se compara la red.
        let reglas_red = |perfil: &str| perfil.lines().filter(|linea| linea.contains("network")).collect::<Vec<_>>().join("\n");
        let base = reglas_red(&construir_perfil_seatbelt(&sol));
        for (modo, reglas) in [
            (ModoAislamiento::VistaLocal(59777), vec![
                "(allow network-bind network-inbound (local ip \"localhost:59777\"))",
            ]),
            (ModoAislamiento::RecorridoLocal([59777, 59778, 0, 0]), vec![
                "(allow network-bind network-inbound (local ip \"localhost:59777\"))",
                "(allow network-outbound (remote ip \"localhost:59777\"))",
                "(allow network-bind network-inbound (local ip \"localhost:59778\"))",
                "(allow network-outbound (remote ip \"localhost:59778\"))",
            ]),
        ] {
            sol.modo = modo;
            let esperado = base.replace("(deny network*)", &format!("(deny network*)\n{}", reglas.join("\n")));
            assert_eq!(reglas_red(&construir_perfil_seatbelt(&sol)), esperado, "{modo:?}");
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn sandbox_exec_acepta_perfiles_locales_reales() {
        let dir = std::env::temp_dir().join(format!("seatbelt-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let _temporal = crate::permisos_proceso::Temporal(dir.clone());
        let perfil = dir.join("local.sb");
        let mut sol = solicitud("/usr/bin/true", &[]);
        for modo in [ModoAislamiento::VistaLocal(59777), ModoAislamiento::RecorridoLocal([59777, 0, 0, 0])] {
            sol.modo = modo;
            std::fs::write(&perfil, construir_perfil_seatbelt(&sol)).unwrap();
            let salida = Command::new("/usr/bin/sandbox-exec")
                .arg("-f").arg(&perfil).arg("/usr/bin/true").output().unwrap();
            assert_eq!(salida.status.code(), Some(0), "{modo:?}: {}", String::from_utf8_lossy(&salida.stderr));
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn vista_local_sirve_http_en_127_0_0_1() {
        use std::io::Write;
        use std::net::{TcpListener, TcpStream};

        const PUERTO: &str = "FIBER_TEST_VISTA_LOCAL_PUERTO";
        if let Ok(puerto) = std::env::var(PUERTO) {
            let servidor = TcpListener::bind(format!("127.0.0.1:{puerto}")).unwrap();
            let (mut conexion, _) = servidor.accept().unwrap();
            conexion.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut peticion = [0; 1024];
            assert!(conexion.read(&mut peticion).unwrap() > 0);
            conexion.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nOK").unwrap();
            return;
        }

        let reserva = TcpListener::bind("127.0.0.1:0").unwrap();
        let direccion = reserva.local_addr().unwrap();
        let ejecutable = std::env::current_exe().unwrap();
        let mut sol = solicitud(ejecutable.to_str().unwrap(), &["--exact", "isolation::macos::tests::vista_local_sirve_http_en_127_0_0_1"]);
        sol.lectura_rx.push(ejecutable.parent().unwrap().into());
        sol.modo = ModoAislamiento::VistaLocal(direccion.port());
        sol.env.push((PUERTO.into(), direccion.port().to_string()));
        sol.timeout_ms = Some(5000);
        drop(reserva);
        let servidor = std::thread::spawn(move || AislamientoMacOs.ejecutar(&sol));
        let inicio = std::time::Instant::now();
        let mut respuesta = String::new();
        while inicio.elapsed() < Duration::from_secs(5) {
            if let Ok(mut conexion) = TcpStream::connect_timeout(&direccion, Duration::from_millis(100)) {
                conexion.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                conexion.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
                conexion.read_to_string(&mut respuesta).unwrap();
                break;
            }
            if servidor.is_finished() { break; }
            std::thread::sleep(Duration::from_millis(10));
        }
        let salida = servidor.join().unwrap().unwrap();
        assert_eq!(salida.exit_code, 0, "{}", salida.stderr);
        assert!(respuesta.starts_with("HTTP/1.1 200 OK\r\n"), "{respuesta}");
        assert!(respuesta.ends_with("\r\n\r\nOK"));
    }

    #[test]
    fn silencio_termina_el_grupo_y_los_bytes_sin_salto_de_linea_lo_mantienen_vivo() {
        let mut sol = solicitud("/bin/sh", &["-c", "sleep 30"]);
        sol.silence_timeout_ms = Some(150);
        sol.timeout_ms = Some(10_000);
        let err = AislamientoMacOs.ejecutar(&sol).unwrap_err();
        assert!(err.starts_with("SILENCIO:"), "{err}");
        sol.args = vec!["-c".into(), "for i in 1 2 3 4 5; do printf x; sleep 0.1; done".into()];
        sol.silence_timeout_ms = Some(400);
        let salida = AislamientoMacOs.ejecutar(&sol).unwrap();
        assert_eq!(salida.exit_code, 0, "{}", salida.stderr);
        assert_eq!(salida.stdout, "xxxxx");
        sol.args = vec!["-c".into(), "for i in 1 2 3 4 5; do printf e >&2; sleep 0.1; done".into()];
        // sandbox-exec puede anteponer un aviso propio de /bin/sh; lo que importa es que stderr cuente como actividad.
        assert!(AislamientoMacOs.ejecutar(&sol).unwrap().stderr.ends_with("eeeee"));
    }

    #[test]
    fn claude_admite_token_sin_archivo_de_sesion_y_bloquea_llavero() {
        let mut sol = solicitud("/bin/sh", &[]);
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        sol.env.push(("CLAUDE_CONFIG_DIR".into(), dir.to_string_lossy().into_owned()));
        sol.env.push((CLAUDE_OAUTH.into(), "  ".into()));
        let error = validar_sesion(&sol).unwrap_err();
        assert!(error.contains("CLAUDE_PRIVATE_SESSION_REQUIRED") && error.contains("claude setup-token"));

        let token = "token-sintetico-seatbelt";
        sol.env.push((CLAUDE_OAUTH.into(), token.into()));
        assert!(validar_sesion(&sol).is_ok_and(|valor| valor == Some(token)));
        let perfil = construir_perfil_seatbelt(&sol);
        assert!(!perfil.contains(token));
        assert!(perfil.contains("/oauth-token"));
        assert!(perfil.contains("(deny process-exec (literal \"/usr/bin/security\"))"));
        sol.permitir_llavero_agy = true;
        let error = AislamientoMacOs.ejecutar(&sol).unwrap_err();
        assert!(error.contains("KEYCHAIN_ISOLATION_UNSUPPORTED"));
        assert!(!error.contains(token));

        sol.permitir_llavero_agy = false;
        sol.env.retain(|(k, _)| k != CLAUDE_OAUTH);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join(".credentials.json"), "{}").unwrap();
        let resultado = validar_sesion(&sol);
        std::fs::remove_dir_all(dir).unwrap();
        assert!(resultado.is_ok_and(|valor| valor.is_none()));
    }

    #[test]
    fn salida_y_lineas_redactan_el_token() {
        let token = "token-sintetico-salida";
        let entrada = format!("antes {token}\ndespués {token}");
        let lineas = Arc::new(std::sync::Mutex::new(Vec::new()));
        let copia = lineas.clone();
        let (lectura, mut escritura) = std::io::pipe().unwrap();
        std::io::Write::write_all(&mut escritura, entrada.as_bytes()).unwrap();
        drop(escritura);
        let salida = leer_salida(
            lectura,
            Arc::default(), Arc::default(), Arc::default(), CanalSalida::Stderr,
            Some(Arc::new(move |_, linea| copia.lock().unwrap().push(linea.to_owned()))),
            Some(Arc::from(token)),
        ).join().unwrap();
        assert_eq!(salida, "antes [redactado]\ndespués [redactado]");
        assert_eq!(*lineas.lock().unwrap(), ["antes [redactado]", "después [redactado]"]);
    }

    #[test]
    fn seatbelt_entrega_token_por_entorno_sin_abrir_el_archivo() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let token = "token-sintetico-del-hijo";
        std::fs::write(dir.join(crate::agents::claude_oauth::ARCHIVO), token).unwrap();
        std::fs::write(dir.join(".oauth-token.prueba"), token).unwrap();
        let mut sol = solicitud("/bin/sh", &["-c", r#"
            if (exec 3<"$CLAUDE_CONFIG_DIR/oauth-token") 2>/dev/null; then exit 41; fi
            if (exec 3<"$CLAUDE_CONFIG_DIR/.oauth-token.prueba") 2>/dev/null; then exit 43; fi
            test -n "$CLAUDE_CODE_OAUTH_TOKEN" || exit 42
            printf '%s' "$CLAUDE_CODE_OAUTH_TOKEN"
        "#]);
        sol.escritura_rw.push(dir.clone());
        sol.env.push(("CLAUDE_CONFIG_DIR".into(), dir.to_string_lossy().into_owned()));
        sol.env.push((CLAUDE_OAUTH.into(), token.into()));
        let salida = AislamientoMacOs.ejecutar(&sol);
        std::fs::remove_dir_all(dir).unwrap();
        let salida = salida.unwrap();
        assert_eq!(salida.exit_code, 0, "{}", salida.stderr);
        assert_eq!(salida.stdout, "[redactado]");
    }

    #[test]
    fn streaming_emite_lineas_antes_del_fin_y_conserva_stdout() {
        let dir = std::env::temp_dir().join(format!("quimera-stream-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let mut sol = solicitud(
            "/bin/sh",
            &[
                "-c",
                "printf 'uno\\n'; while [ ! -f \"$1/paso1\" ]; do sleep 0.01; done; printf 'dos\\n'; while [ ! -f \"$1/paso2\" ]; do sleep 0.01; done; printf 'tres\\n'",
                "stream-test",
                &dir.to_string_lossy(),
            ],
        );
        sol.lectura_rx.push(dir.clone());
        sol.timeout_ms = Some(5000);
        let vistos = std::sync::Mutex::new(Vec::new());
        let resultado = AislamientoMacOs.ejecutar_cancelable_con_lineas(&sol, &AtomicBool::new(false), &|canal, linea| {
            if canal == CanalSalida::Stdout {
                vistos.lock().unwrap().push(linea.to_owned());
                if linea == "uno" {
                    std::fs::write(dir.join("paso1"), b"1").unwrap();
                } else if linea == "dos" {
                    std::fs::write(dir.join("paso2"), b"1").unwrap();
                }
            }
        });
        let _ = std::fs::remove_dir_all(&dir);
        let salida = resultado.unwrap();
        let vistos = vistos.into_inner().unwrap();
        assert_eq!(vistos, ["uno", "dos", "tres"]);
        assert_eq!(salida.stdout, "uno\ndos\ntres\n");
    }

    #[test]
    fn llavero_falla_cerrado_incluso_con_opt_in() {
        let mut sol = solicitud("claude", &[]);
        let apagado = construir_perfil_seatbelt(&sol);
        assert!(apagado.contains("(deny process-exec (literal \"/usr/bin/security\"))"));
        sol.permitir_llavero_agy = true;
        assert!(construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));
        assert!(AislamientoMacOs.ejecutar(&sol).unwrap_err().contains("KEYCHAIN_ISOLATION_UNSUPPORTED"));
    }

    #[test]
    fn timeout_mata_grupo_sin_huerfanos() {
        let mut sol = solicitud("/bin/sh", &["-c", "sleep 30 & echo $!; wait"]);
        sol.timeout_ms = Some(1000);
        let inicio = std::time::Instant::now();
        let err = AislamientoMacOs.ejecutar(&sol).unwrap_err();
        assert!(err.contains("TIMEOUT"), "{err}");
        assert!(inicio.elapsed() < Duration::from_secs(8));
    }

    #[test]
    fn entorno_no_hereda_secretos() {
        // Variable de prueba única: evita interferir con el entorno normal del usuario.
        let clave = format!("FIBER_SECRET_TEST_{}", std::process::id());
        std::env::set_var(&clave, "secreto");
        let salida = AislamientoMacOs.ejecutar(&solicitud("/usr/bin/env", &[])).unwrap();
        std::env::remove_var(&clave);
        assert!(!salida.stdout.contains(&clave));
        assert!(salida.stdout.contains("NO_COLOR=1"));
    }

    #[test]
    fn modo_nativo_conserva_seatbelt_entorno_limpio_y_timeout() {
        let clave = format!("FIBER_SECRET_NATIVE_{}", std::process::id());
        std::env::set_var(&clave, "secreto");
        let mut sol = solicitud("/bin/sh", &["-c", "printf '%s|' \"$0\"; /usr/bin/env", "marcador"]);
        sol.modo = ModoAislamiento::NativoDelAgente;
        let salida = AislamientoMacOs.ejecutar(&sol).unwrap();
        std::env::remove_var(&clave);
        assert!(salida.stdout.starts_with("marcador|"), "{}", salida.stdout);
        assert!(!salida.stdout.contains(&clave));
        sol.args = vec!["-c".into(), "sleep 30".into()];
        sol.timeout_ms = Some(100);
        assert!(AislamientoMacOs.ejecutar(&sol).unwrap_err().contains("TIMEOUT"));
    }

    #[test]
    fn limita_salida_total() {
        let mut sol = solicitud("/usr/bin/yes", &[]);
        sol.timeout_ms = Some(5000);
        assert_eq!(AislamientoMacOs.ejecutar(&sol).unwrap_err(), "OUTPUT_LIMIT");
    }

    #[test]
    fn perfil_seatbelt_niega_escritura_global_y_permite_worktree() {
        let sol = SolicitudAislada {
            limpiar_descendientes: false,
            programa: "/bin/echo".into(),
            args: vec!["hola".into()],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![PathBuf::from("/tmp/worktree-1")],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None, silence_timeout_ms: None,
        };
        let perfil = construir_perfil_seatbelt(&sol);
        assert!(perfil.contains("(deny file-write*)"));
        for dispositivo in ["(literal \"/dev/null\")", "(literal \"/dev/tty\")", "(regex #\"^/dev/fd/\")"] {
            assert!(perfil.contains(&format!("(allow file-write* {dispositivo})")));
        }
        assert!(perfil.contains("(allow file-write* (subpath \"/tmp/worktree-1\"))"));
        assert!(perfil.contains("(deny network*)"));
    }

    #[test]
    fn perfil_agy_bloquea_security_en_ambos_casos() {
        let mut sol = SolicitudAislada {
            limpiar_descendientes: false,
            programa: "/bin/true".into(),
            args: vec![],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![],
            permitir_red: true,
            modo: ModoAislamiento::TokenRestringidoAgy,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None, silence_timeout_ms: None,
        };
        assert!(construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));

        sol.permitir_llavero_agy = true;
        assert!(construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));
    }

    #[test]
    fn ejecuta_comando_benigno_bajo_sandbox_exec() {
        let sol = SolicitudAislada {
            limpiar_descendientes: false,
            programa: "/bin/echo".into(),
            args: vec!["fiber-macos-ok".into()],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None, silence_timeout_ms: None,
        };
        let res = AislamientoMacOs.ejecutar(&sol).expect("debe ejecutar echo");
        assert_eq!(res.exit_code, 0);
        assert_eq!(res.stdout.trim(), "fiber-macos-ok");
    }

    #[test]
    fn cancelar_mata_proceso_sleep_rapido_sin_esperar() {
        use std::sync::Arc;
        use std::time::Instant;

        let sol = SolicitudAislada {
            limpiar_descendientes: false,
            programa: "/bin/sleep".into(),
            args: vec!["30".into()],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None, silence_timeout_ms: None,
        };
        let cancelado = Arc::new(AtomicBool::new(false));
        let c_hilo = cancelado.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            c_hilo.store(true, Ordering::SeqCst);
        });

        let inicio = Instant::now();
        let err = AislamientoMacOs.ejecutar_cancelable(&sol, &cancelado).unwrap_err();
        assert_eq!(err, "CANCELLED");
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn stdin_abierto_del_padre_no_bloquea_al_agente() {
        use std::time::Instant;

        if std::env::var_os("FIBER_TEST_STDIN_ABIERTO").is_some() {
            let sol = SolicitudAislada {
                limpiar_descendientes: false,
                programa: "/bin/cat".into(),
                args: vec![],
                cwd: PathBuf::from("/tmp"),
                lectura_rx: vec![],
                escritura_rw: vec![],
                permitir_red: false,
                modo: ModoAislamiento::ContenedorEstricto,
                denegadas: vec![], permitir_llavero_agy: false,
                env: vec![],
            timeout_ms: None, silence_timeout_ms: None,
            };
            for resultado in [
                AislamientoMacOs.ejecutar(&sol),
                AislamientoMacOs.ejecutar_cancelable(&sol, &AtomicBool::new(false)),
            ] {
                let salida = resultado.expect("cat debe terminar al leer EOF");
                assert_eq!(salida.exit_code, 0);
                assert!(salida.stdout.is_empty());
            }
            return;
        }

        let mut hijo = Command::new(std::env::current_exe().unwrap())
            .arg("stdin_abierto_del_padre_no_bloquea_al_agente")
            .env("FIBER_TEST_STDIN_ABIERTO", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let inicio = Instant::now();
        loop {
            if let Some(estado) = hijo.try_wait().unwrap() {
                assert!(estado.success());
                break;
            }
            if inicio.elapsed() > Duration::from_secs(3) {
                hijo.kill().unwrap();
                hijo.wait().unwrap();
                panic!("el agente quedó bloqueado por stdin abierto");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Nieto que se va a otra sesión (como `spawn(..., { detached: true })`) y hereda stdout/stderr.
    const NIETO_SEPARADO: &str = "perl -e 'use POSIX qw(setsid); setsid(); $|=1; print \"nieto=$$\\n\"; exec \"sleep\", \"60\"' &";

    fn pid_nieto(texto: &str) -> i32 {
        texto.lines().find_map(|l| l.strip_prefix("nieto=")).and_then(|p| p.trim().parse().ok())
            .unwrap_or_else(|| panic!("sin pid del nieto en: {texto}"))
    }

    fn vivo(pid: i32) -> bool {
        unsafe { kill(pid, 0) == 0 }
    }

    fn espera_muerte(pid: i32) -> bool {
        let inicio = std::time::Instant::now();
        while vivo(pid) && inicio.elapsed() < Duration::from_secs(3) { std::thread::sleep(Duration::from_millis(20)); }
        !vivo(pid)
    }

    #[test]
    fn nieto_separado_con_tuberia_abierta_no_cuelga_y_muere() {
        // El lanzador vive un rato (como `bun run quimera:dev`) y sale dejando al nieto.
        let sol = solicitud("/bin/sh", &["-c", &format!("{NIETO_SEPARADO} sleep 0.6; echo fin")]);
        let lineas = Mutex::new(Vec::new());
        let inicio = std::time::Instant::now();
        let salida = AislamientoMacOs.ejecutar_cancelable_con_lineas(&sol, &AtomicBool::new(false), &|_, l| lineas.lock().unwrap().push(l.to_owned())).unwrap();
        assert!(inicio.elapsed() < Duration::from_secs(8), "tardó {:?}", inicio.elapsed());
        assert_eq!(salida.exit_code, 0);
        assert!(salida.stdout.contains("fin"));
        let nieto = pid_nieto(&salida.stdout);
        assert!(espera_muerte(nieto), "el nieto {nieto} sigue vivo");
        assert!(salida.stderr.contains(AVISO_DESCENDIENTES_SEPARADOS), "{}", salida.stderr);
        assert!(lineas.lock().unwrap().iter().any(|l| l == "fin"));
    }

    #[test]
    fn cancelar_cierra_al_nieto_separado_y_vuelve_a_tiempo() {
        // Lo que hace `con_proceso` al terminar de usar la app: activa `detener`.
        let sol = solicitud("/bin/sh", &["-c", &format!("{NIETO_SEPARADO} sleep 60")]);
        let detener = AtomicBool::new(false);
        let lineas = Mutex::new(Vec::new());
        let inicio = std::time::Instant::now();
        let error = std::thread::scope(|s| {
            s.spawn(|| {
                while !lineas.lock().unwrap().iter().any(|l: &String| l.starts_with("nieto=")) && inicio.elapsed() < Duration::from_secs(5) {
                    std::thread::sleep(Duration::from_millis(20));
                }
                std::thread::sleep(Duration::from_millis(300));
                detener.store(true, Ordering::SeqCst);
            });
            AislamientoMacOs.ejecutar_cancelable_con_lineas(&sol, &detener, &|_, l| lineas.lock().unwrap().push(l.to_owned())).unwrap_err()
        });
        assert_eq!(error, "CANCELLED");
        assert!(inicio.elapsed() < Duration::from_secs(10), "tardó {:?}", inicio.elapsed());
        let nieto = pid_nieto(&lineas.lock().unwrap().join("\n"));
        assert!(espera_muerte(nieto), "el nieto {nieto} sigue vivo");
    }

    #[test]
    fn lectura_no_espera_el_eof_de_un_nieto_que_no_se_alcanzo_a_ver() {
        // Un nieto que quedó huérfano antes de observarlo conserva el escritor abierto.
        let abrir = |abandonar: &Arc<AtomicBool>| {
            let (lectura, mut escritura) = std::io::pipe().unwrap();
            std::io::Write::write_all(&mut escritura, b"fin\n").unwrap();
            let lector = leer_salida(lectura, Arc::default(), Arc::default(), abandonar.clone(), CanalSalida::Stdout, None, None);
            (escritura, lector)
        };
        let abandonar = Arc::new(AtomicBool::new(false));
        let (_nieto, stdout) = abrir(&abandonar);
        let (_nieto2, stderr) = abrir(&abandonar);
        let inicio = std::time::Instant::now();
        let (salida, _, cortada) = unir_lectores(stdout, stderr, &abandonar).unwrap();
        assert!(inicio.elapsed() < GRACIA_LECTURA + Duration::from_secs(2), "tardó {:?}", inicio.elapsed());
        assert!(cortada);
        assert_eq!(salida, "fin\n");
        // Con EOF a tiempo no se corta nada.
        let abandonar = Arc::new(AtomicBool::new(false));
        let (escritura, stdout) = abrir(&abandonar);
        let (escritura2, stderr) = abrir(&abandonar);
        drop((escritura, escritura2));
        let (_, _, cortada) = unir_lectores(stdout, stderr, &abandonar).unwrap();
        assert!(!cortada);
    }
}
