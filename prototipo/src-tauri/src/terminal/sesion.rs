//! PTY, búfer acotado y cierre de los procesos de una sesión.
use super::procesos;
use portable_pty::{CommandBuilder, MasterPty, PtySize};
#[cfg(not(unix))]
use std::path::PathBuf;
use std::{collections::VecDeque, io::{Read, Write}, sync::{Arc, Condvar, Mutex}, time::{Duration, Instant}};

pub(super) const MAX_SALIDA: usize = 65536;
pub(super) const MAX_LOTE: usize = 16384;
const ESPERA_LOTE: Duration = Duration::from_millis(12);
pub(super) type Emisor = Box<dyn FnMut(Vec<u8>, bool) -> bool + Send>;
#[derive(Default)]
pub(super) struct Buffer { pub(super) bytes: VecDeque<u8>, cerrado: bool, pub(super) fin: bool }
type Salida = Arc<(Mutex<Buffer>, Condvar)>;
pub(super) struct Sesion {
    pub(super) master: Box<dyn MasterPty + Send>,
    pub(super) writer: Arc<Mutex<Box<dyn Write + Send>>>,
    pub(super) child: Box<dyn portable_pty::Child + Send + Sync>,
    pub(super) salida: Salida,
}
impl Drop for Sesion {
    fn drop(&mut self) {
        if let Ok(mut b) = self.salida.0.lock() { b.cerrado = true; b.bytes.clear(); self.salida.1.notify_all(); }
        #[cfg(unix)]
        let grupo = self.master.process_group_leader();
        #[cfg(unix)]
        let tty = self.master.tty_name();
        #[cfg(not(unix))]
        let tty: Option<PathBuf> = None;
        if let Some(pid) = self.child.process_id() { procesos::terminar(pid, tty.as_deref()); }
        #[cfg(unix)]
        if let Some(grupo) = grupo { procesos::terminar_grupo(grupo); }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
pub(super) fn tamano(cols: u16, rows: u16) -> Result<PtySize, String> {
    if !(2..=400).contains(&cols) || !(1..=120).contains(&rows) { return Err("Tamaño de terminal fuera de límite".into()); }
    Ok(PtySize { cols, rows, pixel_width: 0, pixel_height: 0 })
}
#[cfg(test)]
pub(super) fn iniciar(cmd: CommandBuilder, cols: u16, rows: u16) -> Result<Sesion, String> {
    iniciar_con_emisor(cmd, cols, rows, None)
}
pub(super) fn iniciar_con_emisor(cmd: CommandBuilder, cols: u16, rows: u16, emisor: Option<Emisor>) -> Result<Sesion, String> {
    let par = portable_pty::native_pty_system().openpty(tamano(cols, rows)?).map_err(|e| e.to_string())?;
    let mut reader = par.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer = par.master.take_writer().map_err(|e| e.to_string())?;
    let child = par.slave.spawn_command(cmd).map_err(|e| format!("No se pudo iniciar la terminal: {e}"))?;
    drop(par.slave);
    let salida: Salida = Arc::default();
    let destino = salida.clone();
    std::thread::spawn(move || {
        let (mutex, aviso) = &*destino;
        let mut chunk = [0; 8192];
        loop {
            let n = match reader.read(&mut chunk) { Ok(0) | Err(_) => break, Ok(n) => n };
            let mut b = mutex.lock().unwrap_or_else(|e| e.into_inner());
            while !b.cerrado && b.bytes.len() + n > MAX_SALIDA { b = aviso.wait(b).unwrap_or_else(|e| e.into_inner()); }
            if b.cerrado { return; }
            b.bytes.extend(&chunk[..n]);
            aviso.notify_all();
        }
        if let Ok(mut b) = mutex.lock() { b.fin = true; aviso.notify_all(); }
    });
    if let Some(mut enviar) = emisor {
        let origen = salida.clone();
        std::thread::spawn(move || {
            let (mutex, aviso) = &*origen;
            loop {
                let (lote, fin) = {
                    let mut b = mutex.lock().unwrap_or_else(|e| e.into_inner());
                    while !b.cerrado && b.bytes.is_empty() && !b.fin { b = aviso.wait(b).unwrap_or_else(|e| e.into_inner()); }
                    if b.cerrado { return; }
                    if !b.fin && b.bytes.len() < MAX_LOTE {
                        let limite = Instant::now() + ESPERA_LOTE;
                        while !b.cerrado && !b.fin && b.bytes.len() < MAX_LOTE {
                            let restante = limite.saturating_duration_since(Instant::now());
                            if restante.is_zero() { break; }
                            let (guard, timeout) = aviso.wait_timeout(b, restante).unwrap_or_else(|e| e.into_inner());
                            b = guard;
                            if timeout.timed_out() { break; }
                        }
                    }
                    if b.cerrado { return; }
                    let cantidad = b.bytes.len().min(MAX_LOTE);
                    let lote: Vec<u8> = b.bytes.drain(..cantidad).collect();
                    let fin = b.fin && b.bytes.is_empty();
                    aviso.notify_all();
                    (lote, fin)
                };
                if !enviar(lote, fin) {
                    if let Ok(mut b) = mutex.lock() { b.cerrado = true; b.bytes.clear(); aviso.notify_all(); }
                    return;
                }
                if fin { return; }
            }
        });
    }
    Ok(Sesion { master: par.master, writer: Arc::new(Mutex::new(writer)), child, salida })
}

