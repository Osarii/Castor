use std::process::{Command, Stdio};
use std::path::Path;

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
fn senal(pid: &str, tipo: &str) {
    let _ = Command::new("/bin/kill").args([tipo, pid]).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[cfg(unix)]
pub fn terminar_grupo(pid: i32) { if pid > 0 { senal(&format!("-{pid}"), "-KILL"); } }

pub fn terminar(pid: u32, tty: Option<&Path>) {
    // shortcut: un daemon adoptado que abandona el PTY requiere contención del SO si se debe impedir esa evasión.
    #[cfg(unix)]
    {
        // Los trabajos interactivos crean otros grupos: matar solo -pid deja hijos vivos.
        senal(&pid.to_string(), "-STOP");
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::{MetadataExt, FileTypeExt};
            unsafe extern "C" { fn getsid(pid: i32) -> i32; }
            // libproc evita ejecutar ps y también encuentra trabajos huérfanos ligados a este PTY.
            let mut hijos = vec![pid];
            if let Some(dev) = tty.and_then(|t| std::fs::metadata(t).ok()).filter(|m| m.file_type().is_char_device() && m.rdev() != 0).map(|m| m.rdev()) {
                for p in lista_macos(3, dev as u32) { if unsafe { getsid(p as i32) } == pid as i32 && !hijos.contains(&p) { senal(&p.to_string(), "-STOP"); hijos.push(p); } }
            }
            let mut i = 0;
            while i < hijos.len() {
                for hijo in lista_macos(6, hijos[i]) { if !hijos.contains(&hijo) { senal(&hijo.to_string(), "-STOP"); hijos.push(hijo); } }
                i += 1;
            }
            for hijo in hijos.into_iter().rev() { senal(&format!("-{hijo}"), "-KILL"); senal(&hijo.to_string(), "-KILL"); }
        }
        #[cfg(not(target_os = "macos"))]
        if let Ok(salida) = Command::new("/bin/ps").args(["-axo", "pid=,ppid=,sid="]).output() {
            let filas: Vec<(u32, u32, u32)> = String::from_utf8_lossy(&salida.stdout).lines().filter_map(|l| { let mut p = l.split_whitespace(); Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?)) }).collect();
            let mut hijos = vec![pid];
            for &(hijo, _, sesion) in &filas { if sesion == pid && !hijos.contains(&hijo) { hijos.push(hijo); } }
            let mut i = 0;
            while i < hijos.len() {
                for &(hijo, padre, _) in &filas { if padre == hijos[i] && !hijos.contains(&hijo) { senal(&hijo.to_string(), "-STOP"); hijos.push(hijo); } }
                i += 1;
            }
            for hijo in hijos.into_iter().rev() { senal(&format!("-{hijo}"), "-KILL"); senal(&hijo.to_string(), "-KILL"); }
        }
        senal(&format!("-{pid}"), "-KILL");
        senal(&pid.to_string(), "-KILL");
    }
    let _ = tty;
    #[cfg(windows)]
    { let _ = Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
}
