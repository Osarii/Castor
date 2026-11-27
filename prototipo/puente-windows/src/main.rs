//! Lanza un comando dentro de un AppContainer temporal.
//!
//! Uso:
//!   puente-windows [--rx CARPETA]... [--rw CARPETA]... [--red] [--cwd CARPETA] -- COMANDO ARGS...
//!
//! --rx   lectura y ejecución heredable sobre la carpeta
//! --rw   modificación heredable sobre la carpeta
//! --token  en vez de AppContainer: token restringido (sin Administradores ni privilegios), mismo usuario
//! --red  capacidades internetClient y privateNetworkClientServer
//! Al terminar revoca los permisos y borra el perfil del contenedor.

#[cfg(not(windows))]
fn main() {
    eprintln!("Solo Windows.");
}

#[cfg(windows)]
fn main() {
    if let Err(e) = win::run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use windows::core::{Result, PCWSTR, PWSTR};
    use windows::Win32::Foundation::*;
    use windows::Win32::Security::Authorization::*;
    use windows::Win32::Security::Isolation::*;
    use windows::Win32::Security::*;
    use windows::Win32::Storage::FileSystem::*;
    use windows::Win32::System::Pipes::CreatePipe;
    use windows::Win32::System::Threading::*;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    unsafe fn sid_de(texto: &str) -> Result<PSID> {
        let mut p = PSID::default();
        ConvertStringSidToSidW(PCWSTR(w(texto).as_ptr()), &mut p)?;
        Ok(p)
    }

    /// Añade (GRANT_ACCESS) o quita (REVOKE_ACCESS) las ACE de `sid` sobre `ruta`.
    unsafe fn modificar_acl(ruta: &str, sid: PSID, mascara: u32, modo: ACCESS_MODE) -> Result<()> {
        let wr = w(ruta);
        let mut vieja: *mut ACL = null_mut();
        let mut sd = PSECURITY_DESCRIPTOR::default();
        GetNamedSecurityInfoW(
            PCWSTR(wr.as_ptr()),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            None,
            None,
            Some(&mut vieja),
            None,
            &mut sd,
        )
        .ok()?;
        let ea = EXPLICIT_ACCESS_W {
            grfAccessPermissions: mascara,
            grfAccessMode: modo,
            grfInheritance: SUB_CONTAINERS_AND_OBJECTS_INHERIT,
            Trustee: TRUSTEE_W {
                pMultipleTrustee: null_mut(),
                MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
                TrusteeForm: TRUSTEE_IS_SID,
                TrusteeType: TRUSTEE_IS_UNKNOWN,
                ptstrName: PWSTR(sid.0 as *mut u16),
            },
        };
        let mut nueva: *mut ACL = null_mut();
        let r1 = SetEntriesInAclW(Some(&[ea]), Some(vieja as *const ACL), &mut nueva).ok();
        let r2 = if r1.is_ok() {
            SetNamedSecurityInfoW(
                PCWSTR(wr.as_ptr()),
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(nueva as *const ACL),
                None,
            )
            .ok()
        } else {
            Ok(())
        };
        if !nueva.is_null() {
            LocalFree(HLOCAL(nueva as *mut c_void));
        }
        LocalFree(HLOCAL(sd.0));
        r1?;
        r2
    }

    pub fn run() -> Result<()> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let (mut rx, mut rw, mut red, mut cwd) = (vec![], vec![], false, None::<String>);
        let mut token = false;
        let mut i = 0;
        while i < args.len() && args[i] != "--" {
            match args[i].as_str() {
                "--rx" => { i += 1; rx.push(args[i].clone()) }
                "--rw" => { i += 1; rw.push(args[i].clone()) }
                "--red" => red = true,
                "--token" => token = true,
                "--cwd" => { i += 1; cwd = Some(args[i].clone()) }
                otro => { eprintln!("opción desconocida: {otro}"); std::process::exit(2) }
            }
            i += 1;
        }
        let comando = args.get(i + 1..).unwrap_or(&[]).iter()
            .map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a.clone() })
            .collect::<Vec<_>>().join(" ");
        if comando.is_empty() { eprintln!("falta el comando tras --"); std::process::exit(2) }

        if token {
            let codigo = unsafe { lanzar_token(&comando, cwd.as_deref())? };
            eprintln!("[puente-windows] salida del proceso: {codigo}");
            std::process::exit(codigo as i32);
        }
        unsafe {
            let nombre = format!("quimera.fiber.{}", std::process::id());
            let _ = DeleteAppContainerProfile(PCWSTR(w(&nombre).as_ptr()));
            let sid_ac = CreateAppContainerProfile(
                PCWSTR(w(&nombre).as_ptr()),
                PCWSTR(w("Quimera Fiber").as_ptr()),
                PCWSTR(w("Aislamiento temporal de un agente").as_ptr()),
                None,
            )?;
            let mut aplicados: Vec<String> = vec![];
            let resultado = (|| -> Result<u32> {
                for d in &rx {
                    modificar_acl(d, sid_ac, (FILE_GENERIC_READ | FILE_GENERIC_EXECUTE).0, GRANT_ACCESS)?;
                    aplicados.push(d.clone());
                }
                for d in &rw {
                    modificar_acl(d, sid_ac, FILE_ALL_ACCESS.0, GRANT_ACCESS)?;
                    aplicados.push(d.clone());
                }
                lanzar(sid_ac, red, &comando, cwd.as_deref())
            })();
            for d in &aplicados {
                let _ = modificar_acl(d, sid_ac, 0, REVOKE_ACCESS);
            }
            let _ = DeleteAppContainerProfile(PCWSTR(w(&nombre).as_ptr()));
            let codigo = resultado?;
            eprintln!("[puente-windows] salida del proceso: {codigo}");
            std::process::exit(codigo as i32);
        }
    }

    /// Modo token restringido: mismo usuario (conserva el Administrador de credenciales),
    /// sin el grupo Administradores y sin privilegios. No limita carpetas.
    unsafe fn lanzar_token(comando: &str, cwd: Option<&str>) -> Result<u32> {
        let mut actual = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY, &mut actual)?;
        let admins = [SID_AND_ATTRIBUTES { Sid: sid_de("S-1-5-32-544")?, Attributes: 0 }];
        let mut nuevo = HANDLE::default();
        CreateRestrictedToken(actual, DISABLE_MAX_PRIVILEGE, Some(&admins), None, None, &mut nuevo)?;
        let sa = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: null_mut(), bInheritHandle: true.into() };
        let (mut lee, mut escribe) = (HANDLE::default(), HANDLE::default());
        CreatePipe(&mut lee, &mut escribe, Some(&sa), 0)?;
        SetHandleInformation(lee, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0))?;
        let mut si = STARTUPINFOW::default();
        si.cb = size_of::<STARTUPINFOW>() as u32;
        si.dwFlags = STARTF_USESTDHANDLES;
        si.hStdOutput = escribe;
        si.hStdError = escribe;
        let mut pi = PROCESS_INFORMATION::default();
        let mut cmd = w(comando);
        let wcwd = cwd.map(w);
        CreateProcessAsUserW(
            nuevo, PCWSTR::null(), PWSTR(cmd.as_mut_ptr()), None, None, true, CREATE_NO_WINDOW, None,
            wcwd.as_ref().map(|v| PCWSTR(v.as_ptr())).unwrap_or(PCWSTR::null()),
            &si, &mut pi,
        )?;
        CloseHandle(escribe)?;
        let mut salida = Vec::new();
        let mut trozo = [0u8; 4096];
        loop {
            let mut n = 0u32;
            if ReadFile(lee, Some(&mut trozo), Some(&mut n), None).is_err() || n == 0 { break; }
            salida.extend_from_slice(&trozo[..n as usize]);
        }
        WaitForSingleObject(pi.hProcess, INFINITE);
        let mut codigo = 0u32;
        GetExitCodeProcess(pi.hProcess, &mut codigo)?;
        CloseHandle(pi.hProcess)?;
        CloseHandle(pi.hThread)?;
        CloseHandle(lee)?;
        CloseHandle(nuevo)?;
        CloseHandle(actual)?;
        print!("{}", String::from_utf8_lossy(&salida));
        Ok(codigo)
    }

    unsafe fn lanzar(sid_ac: PSID, red: bool, comando: &str, cwd: Option<&str>) -> Result<u32> {
        // Capacidades de red.
        let mut caps: Vec<SID_AND_ATTRIBUTES> = vec![];
        if red {
            for s in ["S-1-15-3-1", "S-1-15-3-3"] {
                caps.push(SID_AND_ATTRIBUTES { Sid: sid_de(s)?, Attributes: 4 /* SE_GROUP_ENABLED */ });
            }
        }
        let sc = SECURITY_CAPABILITIES {
            AppContainerSid: sid_ac,
            Capabilities: if caps.is_empty() { null_mut() } else { caps.as_mut_ptr() },
            CapabilityCount: caps.len() as u32,
            Reserved: 0,
        };
        // Lista de atributos del proceso.
        let mut tam = 0usize;
        let _ = InitializeProcThreadAttributeList(LPPROC_THREAD_ATTRIBUTE_LIST(null_mut()), 1, 0, &mut tam);
        let mut buf = vec![0u8; tam];
        let lista = LPPROC_THREAD_ATTRIBUTE_LIST(buf.as_mut_ptr() as *mut c_void);
        InitializeProcThreadAttributeList(lista, 1, 0, &mut tam)?;
        UpdateProcThreadAttribute(
            lista, 0, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,
            Some(&sc as *const _ as *const c_void), size_of::<SECURITY_CAPABILITIES>(), None, None,
        )?;
        // Tubería para capturar stdout+stderr.
        let sa = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: null_mut(), bInheritHandle: true.into() };
        let (mut lee, mut escribe) = (HANDLE::default(), HANDLE::default());
        CreatePipe(&mut lee, &mut escribe, Some(&sa), 0)?;
        SetHandleInformation(lee, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0))?;
        let mut si = STARTUPINFOEXW::default();
        si.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        si.StartupInfo.hStdOutput = escribe;
        si.StartupInfo.hStdError = escribe;
        si.lpAttributeList = lista;
        let mut pi = PROCESS_INFORMATION::default();
        let mut cmd = w(comando);
        let wcwd = cwd.map(w);
        CreateProcessW(
            PCWSTR::null(), PWSTR(cmd.as_mut_ptr()), None, None, true,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW, None,
            wcwd.as_ref().map(|v| PCWSTR(v.as_ptr())).unwrap_or(PCWSTR::null()),
            &si.StartupInfo, &mut pi,
        )?;
        CloseHandle(escribe)?;
        let mut salida = Vec::new();
        let mut trozo = [0u8; 4096];
        loop {
            let mut n = 0u32;
            if ReadFile(lee, Some(&mut trozo), Some(&mut n), None).is_err() || n == 0 { break; }
            salida.extend_from_slice(&trozo[..n as usize]);
        }
        WaitForSingleObject(pi.hProcess, INFINITE);
        let mut codigo = 0u32;
        GetExitCodeProcess(pi.hProcess, &mut codigo)?;
        CloseHandle(pi.hProcess)?;
        CloseHandle(pi.hThread)?;
        CloseHandle(lee)?;
        DeleteProcThreadAttributeList(lista);
        print!("{}", String::from_utf8_lossy(&salida));
        let _ = null::<u8>();
        Ok(codigo)
    }
}
