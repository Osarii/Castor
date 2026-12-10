#[cfg(any(windows, all(unix, not(target_os = "macos"))))]
use std::process::Command;
#[cfg(windows)]
use std::process::Stdio;
use std::path::Path;

#[cfg(unix)]
const SIGKILL: i32 = 9;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
const SIGSTOP: i32 = 17;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))))]
const SIGSTOP: i32 = 19;

#[cfg(target_os = "macos")]
fn lista_macos(tipo: u32, dato: u32) -> Vec<u32> {
    #[link(name = "proc")]
    unsafe extern "C" { fn proc_listpids(tipo: u32, dato: u32, buffer: *mut std::ffi::c_void, size: i32) -> i32; }
    let bytes = unsafe { proc_listpids(tipo, dato, std::ptr::null_mut(), 0) };
    if bytes <= 0 { return vec![]; }
    let mut pids = vec![0u32; (bytes as usize / 4 + 32).min(65536)];
    let leidos = unsafe { proc_listpids(tipo, dato, pids.as_mut_ptr().cast(), (pids.len() * 4) as i32) };
    pids.truncate((leidos.max(0) as usize / 4).min(pids.len()));
    pids.retain(|pid| *pid > 0);
    pids
}

#[cfg(unix)]
fn senal(pid: i32, sig: i32) {
    // Nunca enviar señales a 0 (grupo actual) ni a -1 (todos los procesos).
    if pid == 0 || pid == -1 { return; }
    unsafe extern "C" { fn kill(pid: i32, sig: i32) -> i32; }
    unsafe { kill(pid, sig); }
}

#[cfg(unix)]
pub fn terminar_grupo(pid: i32) { if pid > 1 { senal(-pid, SIGKILL); } }

pub fn terminar(pid: u32, tty: Option<&Path>) {
    // shortcut: un daemon adoptado que abandona el PTY requiere contención del SO si se debe impedir esa evasión.
    #[cfg(unix)]
    if let Ok(pid_i32) = i32::try_from(pid) && pid_i32 > 1 {
        // Los trabajos interactivos crean otros grupos: matar solo -pid deja hijos vivos.
        senal(pid_i32, SIGSTOP);
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::{MetadataExt, FileTypeExt};
            unsafe extern "C" { fn getsid(pid: i32) -> i32; }
            // libproc evita ejecutar ps y también encuentra trabajos huérfanos ligados a este PTY.
            let mut hijos = vec![pid];
            if let Some(dev) = tty.and_then(|t| std::fs::metadata(t).ok()).filter(|m| m.file_type().is_char_device() && m.rdev() != 0).map(|m| m.rdev()) {
                for p in lista_macos(3, dev as u32) {
                    if let Ok(p_i32) = i32::try_from(p) && p_i32 > 1 && unsafe { getsid(p_i32) } == pid_i32 && !hijos.contains(&p) {
                        senal(p_i32, SIGSTOP);
                        hijos.push(p);
                    }
                }
            }
            let mut i = 0;
            while i < hijos.len() {
                for hijo in lista_macos(6, hijos[i]) {
                    if let Ok(h_i32) = i32::try_from(hijo) && h_i32 > 1 && !hijos.contains(&hijo) {
                        senal(h_i32, SIGSTOP);
                        hijos.push(hijo);
                    }
                }
                i += 1;
            }
            for hijo in hijos.into_iter().rev() {
                if let Ok(h_i32) = i32::try_from(hijo) && h_i32 > 1 {
                    senal(-h_i32, SIGKILL);
                    senal(h_i32, SIGKILL);
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        if let Ok(salida) = Command::new("/bin/ps").args(["-axo", "pid=,ppid=,sid="]).output() {
            let filas: Vec<(u32, u32, u32)> = String::from_utf8_lossy(&salida.stdout).lines().filter_map(|l| { let mut p = l.split_whitespace(); Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?)) }).collect();
            let mut hijos = vec![pid];
            for &(hijo, _, sesion) in &filas { if sesion == pid && !hijos.contains(&hijo) { hijos.push(hijo); } }
            let mut i = 0;
            while i < hijos.len() {
                for &(hijo, padre, _) in &filas {
                    if padre == hijos[i] && !hijos.contains(&hijo) {
                        if let Ok(h_i32) = i32::try_from(hijo) && h_i32 > 1 { senal(h_i32, SIGSTOP); }
                        hijos.push(hijo);
                    }
                }
                i += 1;
            }
            for hijo in hijos.into_iter().rev() {
                if let Ok(h_i32) = i32::try_from(hijo) && h_i32 > 1 {
                    senal(-h_i32, SIGKILL);
                    senal(h_i32, SIGKILL);
                }
            }
        }
        senal(-pid_i32, SIGKILL);
        senal(pid_i32, SIGKILL);
    }
    let _ = tty;
    #[cfg(windows)]
    {
        let mut cmd = Command::new("taskkill");
        crate::asistente_proceso::ocultar_ventana(&mut cmd);
        let _ = cmd.args(["/PID", &pid.to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}
