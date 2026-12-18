//! Captura acotada sin lecturas bloqueantes; el Job contiene también a los descendientes.
use std::{ffi::c_void, mem::size_of, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};
use windows::{core::{Error, HRESULT, PCWSTR, Result}, Win32::{Foundation::*, Storage::FileSystem::ReadFile,
    System::{JobObjects::*, Pipes::PeekNamedPipe, Threading::*}}};

struct Recurso(HANDLE);
impl Drop for Recurso {
    fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } }
}

struct Proceso(HANDLE);
impl Drop for Proceso {
    fn drop(&mut self) {
        unsafe {
            let _ = TerminateProcess(self.0, 1);
            WaitForSingleObject(self.0, 5000);
            let _ = CloseHandle(self.0);
        }
    }
}

fn fallo(mensaje: &str) -> Error {
    Error::new(HRESULT(0x80004004u32 as i32), mensaje)
}

pub unsafe fn capturar(pi: PROCESS_INFORMATION, lee: HANDLE, timeout_ms: Option<u64>, silence_timeout_ms: Option<u64>, cancelado: Option<&AtomicBool>, al_linea: Option<&dyn Fn(&str)>) -> Result<(u32, Vec<u8>)> {
    let proceso = Proceso(pi.hProcess);
    let hilo = Recurso(pi.hThread);
    let lee = Recurso(lee);
    // El proceso llega suspendido: no puede ejecutar ni crear hijos antes de entrar al Job.
    let preparar = (|| {
        let job = Recurso(CreateJobObjectW(None, PCWSTR::null())?);
        let mut limites = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limites.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(job.0, JobObjectExtendedLimitInformation,
            &limites as *const _ as *const c_void, size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32)?;
        AssignProcessToJobObject(job.0, proceso.0)?;
        Ok::<_, Error>(job)
    })();
    let job = match preparar {
        Ok(job) => job,
        Err(e) => { let _ = TerminateProcess(proceso.0, 1); return Err(e); }
    };
    if ResumeThread(hilo.0) == u32::MAX { return Err(Error::from_win32()); }
    let inicio = Instant::now();
    let mut silencio = crate::isolation::silencio::Vigilancia::nueva(silence_timeout_ms);
    let mut salida = Vec::new();
    let mut trozo = [0u8; 4096];
    let mut inicio_linea = 0;
    let mut terminado = false;
    loop {
        if cancelado.is_some_and(|c| c.load(Ordering::SeqCst)) { return Err(fallo("CANCELLED")); }
        if let Some(motivo) = silencio.comprobar(salida.len()) { return Err(fallo(&motivo)); }
        if timeout_ms.is_some_and(|ms| inicio.elapsed() >= Duration::from_millis(ms)) { return Err(fallo("TIMEOUT")); }
        let mut disponibles = 0;
        match PeekNamedPipe(lee.0, None, 0, None, Some(&mut disponibles), None) {
            Ok(()) => {},
            Err(e) if e.code() == HRESULT::from_win32(ERROR_BROKEN_PIPE.0) => break,
            Err(e) => return Err(e),
        }
        if disponibles > 0 {
            let cantidad = (disponibles as usize).min(trozo.len());
            let mut n = 0;
            ReadFile(lee.0, Some(&mut trozo[..cantidad]), Some(&mut n), None)?;
            if salida.len() + n as usize > 8 * 1024 * 1024 { return Err(fallo("OUTPUT_LIMIT: salida superior a 8 MiB")); }
            let inicio_trozo = salida.len();
            let bytes = &trozo[..n as usize];
            salida.extend_from_slice(bytes);
            if let Some(al_linea) = al_linea {
                for (i, _) in bytes.iter().enumerate().filter(|(_, b)| **b == b'\n') {
                    let fin = inicio_trozo + i;
                    let linea = &salida[inicio_linea..fin];
                    al_linea(&String::from_utf8_lossy(linea.strip_suffix(b"\r").unwrap_or(linea)));
                    inicio_linea = fin + 1;
                }
            }
        } else if terminado { break; }
        if !terminado {
            match WaitForSingleObject(proceso.0, if disponibles > 0 { 0 } else { 10 }) {
                WAIT_OBJECT_0 => {
                    // Cierra escritores heredados por descendientes antes de drenar lo que queda.
                    TerminateJobObject(job.0, 1)?;
                    terminado = true;
                },
                WAIT_TIMEOUT => {},
                _ => return Err(Error::from_win32()),
            }
        }
    }
    // Un hijo puede cerrar stdout y seguir ejecutándose: seguimos vigilando su plazo.
    while !terminado {
        if cancelado.is_some_and(|c| c.load(Ordering::SeqCst)) { return Err(fallo("CANCELLED")); }
        if let Some(motivo) = silencio.comprobar(salida.len()) { return Err(fallo(&motivo)); }
        if timeout_ms.is_some_and(|ms| inicio.elapsed() >= Duration::from_millis(ms)) { return Err(fallo("TIMEOUT")); }
        match WaitForSingleObject(proceso.0, 10) {
            WAIT_OBJECT_0 => terminado = true,
            WAIT_TIMEOUT => {},
            _ => return Err(Error::from_win32()),
        }
    }
    if let Some(al_linea) = al_linea.filter(|_| inicio_linea < salida.len()) {
        al_linea(&String::from_utf8_lossy(&salida[inicio_linea..]));
    }
    let mut codigo = 0;
    GetExitCodeProcess(proceso.0, &mut codigo)?;
    Ok((codigo, salida))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::PWSTR;
    use windows::Win32::{Security::SECURITY_ATTRIBUTES, System::Pipes::CreatePipe};

    unsafe fn ejecutar(comando: &str, timeout: Option<u64>, cancelado: Option<&AtomicBool>) -> Result<(u32, Vec<u8>)> {
        let sa = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            bInheritHandle: true.into(), ..Default::default() };
        let (mut lee, mut escribe) = (HANDLE::default(), HANDLE::default());
        CreatePipe(&mut lee, &mut escribe, Some(&sa), 0)?;
        SetHandleInformation(lee, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0))?;
        let mut si = STARTUPINFOW::default();
        si.cb = size_of::<STARTUPINFOW>() as u32;
        si.dwFlags = STARTF_USESTDHANDLES;
        si.hStdOutput = escribe;
        si.hStdError = escribe;
        let mut pi = PROCESS_INFORMATION::default();
        let mut cmd: Vec<u16> = comando.encode_utf16().chain(Some(0)).collect();
        let entorno = [0u16, 0];
        CreateProcessW(PCWSTR::null(), PWSTR(cmd.as_mut_ptr()), None, None, true,
            CREATE_NO_WINDOW | CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT,
            Some(entorno.as_ptr() as *const c_void), PCWSTR::null(), &si, &mut pi)?;
        CloseHandle(escribe)?;
        capturar(pi, lee, timeout, None, cancelado, None)
    }

    #[test]
    fn captura_y_respeta_timeout_cancelacion_y_tope() {
        unsafe {
            let (codigo, salida) = ejecutar("cmd.exe /D /C echo hola", Some(5000), None).unwrap();
            assert_eq!(codigo, 0);
            assert!(String::from_utf8_lossy(&salida).contains("hola"));
            let bucle = "cmd.exe /D /C for /L %i in (1,1,2147483647) do @rem";
            assert!(ejecutar(bucle, Some(20), None).unwrap_err().to_string().contains("TIMEOUT"));
            let flag = AtomicBool::new(false);
            std::thread::scope(|s| {
                s.spawn(|| { std::thread::sleep(Duration::from_millis(20)); flag.store(true, Ordering::SeqCst); });
                assert!(ejecutar(bucle, Some(5000), Some(&flag)).unwrap_err().to_string().contains("CANCELLED"));
            });
            let salida_infinita = "cmd.exe /D /C for /L %i in (1,1,2147483647) do @echo 0123456789012345678901234567890123456789";
            assert!(ejecutar(salida_infinita, Some(30000), None).unwrap_err().to_string().contains("OUTPUT_LIMIT"));
        }
    }
}
