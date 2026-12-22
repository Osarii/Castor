//! Captura acotada que vacía ambas tuberías mientras el hijo está ejecutándose.
use std::io::{self, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub(crate) fn vivo(pid: u32) -> bool {
    #[cfg(unix)]
    {
        let Ok(pid) = libc::pid_t::try_from(pid) else { return true };
        if pid <= 0 { return true; }
        // Solo ESRCH demuestra que murió: EPERM también significa que existe.
        unsafe { libc::kill(pid, 0) == 0 || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH) }
    }
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, WAIT_OBJECT_0};
        use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
        if pid == 0 { return true; }
        // Solo un PID inexistente o un proceso ya terminado demuestran que murió; sin permiso, existe.
        unsafe {
            match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                Ok(proceso) => {
                    let termino = WaitForSingleObject(proceso, 0) == WAIT_OBJECT_0;
                    let _ = CloseHandle(proceso);
                    !termino
                }
                Err(e) => e.code() != ERROR_INVALID_PARAMETER.to_hresult(),
            }
        }
    }
    #[cfg(not(any(unix, windows)))]
    { let _ = pid; true }
}

pub(crate) struct Salida {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub truncada: bool,
}

struct Hijo(Child);

impl Drop for Hijo {
    fn drop(&mut self) {
        // El grupo incluye helpers que conservan las tuberías abiertas tras salir el padre.
        // shortcut: en Windows solo se termina el hijo directo; usar Job Object al cubrir su árbol.
        #[cfg(unix)]
        unsafe { libc::kill(-(self.0.id() as i32), libc::SIGKILL); }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(crate) fn ejecutar(cmd: &mut Command, limite: usize, timeout: Option<Duration>) -> io::Result<Salida> {
    ejecutar_con_entrada(cmd, limite, timeout, None)
}

pub(crate) fn ejecutar_con_entrada(cmd: &mut Command, limite: usize, timeout: Option<Duration>, entrada: Option<Vec<u8>>) -> io::Result<Salida> {
    ejecutar_observado(cmd, limite, timeout, entrada, || false, |_| {})
}

pub(crate) fn ocultar_ventana(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

pub(crate) fn ejecutar_observado(
    cmd: &mut Command, limite: usize, timeout: Option<Duration>, entrada: Option<Vec<u8>>,
    cancelado: impl Fn() -> bool, observar_error: impl Fn(&[u8]) + Send + 'static,
) -> io::Result<Salida> {
    if cancelado() { return Err(io::Error::new(io::ErrorKind::Interrupted, "Proceso cancelado")); }
    ocultar_ventana(cmd);
    cmd.stdin(if entrada.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(cmd, 0);
    let mut hijo = Hijo(cmd.spawn()?);
    let escritor = entrada.map(|bytes| {
        let mut stdin = hijo.0.stdin.take().unwrap();
        std::thread::spawn(move || stdin.write_all(&bytes))
    });
    let (tx, rx) = mpsc::channel();
    fn leer(i: usize, mut pipe: Box<dyn Read + Send>, tx: mpsc::Sender<(usize, io::Result<(Vec<u8>, bool)>)>,
        limite: usize, observar: impl Fn(&[u8]) + Send + 'static) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            let result = (|| {
                let mut bytes = Vec::new();
                let mut truncada = false;
                let mut chunk = [0u8; 8192];
                loop {
                    let n = match pipe.read(&mut chunk) {
                        Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                        result => result?,
                    };
                    if n == 0 { break; }
                    observar(&chunk[..n]);
                    let guardar = n.min(limite - bytes.len());
                    bytes.extend_from_slice(&chunk[..guardar]);
                    truncada |= guardar < n;
                }
                Ok::<_, io::Error>((bytes, truncada))
            })();
            let _ = tx.send((i, result));
        })
    }
    let stdout = leer(0, Box::new(hijo.0.stdout.take().unwrap()), tx.clone(), limite, |_| {});
    let stderr = leer(1, Box::new(hijo.0.stderr.take().unwrap()), tx, limite, observar_error);
    let inicio = Instant::now();
    let status = loop {
        if cancelado() { return Err(io::Error::new(io::ErrorKind::Interrupted, "Proceso cancelado")); }
        if let Some(status) = hijo.0.try_wait()? { break status; }
        if timeout.is_some_and(|t| inicio.elapsed() >= t) {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "Proceso excedió el tiempo límite"));
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    drop(hijo);
    let mut streams = [Vec::new(), Vec::new()];
    let mut truncada = false;
    for _ in 0..2 {
        let (i, result) = rx.recv_timeout(Duration::from_secs(2))
            .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "Proceso dejó una salida abierta"))?;
        let (bytes, exceso) = result?;
        streams[i] = bytes;
        truncada |= exceso;
    }
    let _ = stdout.join();
    let _ = stderr.join();
    if let Some(escritor) = escritor { escritor.join().map_err(|_| io::Error::other("Falló la entrada del proceso"))??; }
    let [stdout, stderr] = streams;
    Ok(Salida { status, stdout, stderr, truncada })
}

#[cfg(test)]
mod tests_vivo {
    use super::vivo;

    #[test]
    fn distingue_un_proceso_vivo_de_uno_terminado() {
        assert!(vivo(std::process::id()));
        assert!(vivo(0));
        // El mismo ejecutable de pruebas sirve de hijo en cualquier sistema.
        let mut hijo = std::process::Command::new(std::env::current_exe().unwrap()).arg("--list")
            .stdout(std::process::Stdio::null()).spawn().unwrap();
        let pid = hijo.id();
        hijo.wait().unwrap();
        assert!(!vivo(pid), "terminado, aunque su manejador siga abierto");
        drop(hijo);
        assert!(!vivo(pid), "terminado y ya olvidado por el sistema");
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn entrada_por_tuberia_vacia_ambas_direcciones_sin_bloquear() {
        let bytes = vec![b'x'; 128 * 1024];
        let salida = ejecutar_con_entrada(&mut Command::new("/bin/cat"), bytes.len(),
            Some(Duration::from_secs(2)), Some(bytes.clone())).unwrap();
        assert!(salida.status.success()); assert!(!salida.truncada); assert_eq!(salida.stdout, bytes);
        let salida = ejecutar_con_entrada(&mut Command::new("/bin/cat"), 1024,
            Some(Duration::from_secs(2)), Some(bytes)).unwrap();
        assert!(salida.status.success()); assert!(salida.truncada); assert_eq!(salida.stdout.len(), 1024);
    }

    #[test]
    fn pid_vivo_y_pid_invalido_no_permiten_robar_candado() {
        assert!(vivo(std::process::id()));
        assert!(vivo(0));
        assert!(vivo(u32::MAX));
        let mut hijo = Command::new("/bin/sh").args(["-c", "exit 0"]).spawn().unwrap();
        hijo.wait().unwrap();
        assert!(!vivo(hijo.id()));
    }

    #[test]
    fn vacia_ambas_tuberias_sin_retener_salida_ilimitada() {
        let salida = ejecutar(Command::new("/bin/sh").args(["-c",
            "i=0; while [ $i -lt 10000 ]; do printf 0123456789; printf abcdefghij >&2; i=$((i+1)); done"]),
            1024, Some(Duration::from_secs(10))).unwrap();
        assert!(salida.status.success());
        assert_eq!(salida.stdout.len(), 1024);
        assert_eq!(salida.stderr.len(), 1024);
        assert!(salida.truncada);
    }

    #[test]
    fn timeout_espera_al_hijo_y_cierra_tuberias_de_descendientes() {
        let inicio = Instant::now();
        let error = ejecutar(Command::new("/bin/sh").args(["-c", "sleep 30 & wait"]),
            1024, Some(Duration::from_millis(50))).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(inicio.elapsed() < Duration::from_secs(2));
        let salida = ejecutar(Command::new("/bin/sh").args(["-c", "sleep 30 & printf listo"]),
            1024, Some(Duration::from_secs(1))).unwrap();
        assert_eq!(salida.stdout, b"listo");
    }

    #[test]
    fn cancelar_proceso_observado_cierra_hijo_y_descendientes() {
        use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

        let cancelado = Arc::new(AtomicBool::new(false));
        let desde_salida = cancelado.clone();
        let mut cmd = Command::new("/bin/sh");
        cmd.args(["-c", "printf iniciado >&2; sleep 30 & wait"]);
        let inicio = Instant::now();
        let error = ejecutar_observado(&mut cmd, 1024, Some(Duration::from_secs(3)), None,
            || cancelado.load(Ordering::Acquire),
            move |_| desde_salida.store(true, Ordering::Release)).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
        assert!(inicio.elapsed() < Duration::from_secs(2));
    }
}
