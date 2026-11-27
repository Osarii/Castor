//! Implementación de aislamiento en Windows:
//! - AppContainer para Codex y Claude Code (`ModoAislamiento::ContenedorEstricto`).
//! - Token restringido para Antigravity (`ModoAislamiento::TokenRestringidoAgy`),
//!   conservando el Administrador de credenciales.
//! Reutiliza el diseño y llamadas Win32 probadas en `prototipo/puente-windows/src/main.rs`.

use std::ffi::c_void;
use std::collections::BTreeMap;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::{Result as WinResult, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Security::Authorization::*;
use windows::Win32::Security::Isolation::*;
use windows::Win32::Security::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Pipes::CreatePipe;
use windows::Win32::System::Threading::*;

use crate::isolation::{Aislamiento, ModoAislamiento, SalidaAislada, SolicitudAislada};

pub struct AislamientoWindows;

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

unsafe fn sid_de(texto: &str) -> WinResult<PSID> {
    let mut p = PSID::default();
    ConvertStringSidToSidW(PCWSTR(w(texto).as_ptr()), &mut p)?;
    Ok(p)
}

unsafe fn modificar_acl(ruta: &str, sid: PSID, mascara: u32, modo: ACCESS_MODE) -> WinResult<()> {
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

fn construir_linea_comando(solicitud: &SolicitudAislada) -> String {
    let mut partes = Vec::with_capacity(1 + solicitud.args.len());
    partes.push(solicitud.programa.clone());
    partes.extend(solicitud.args.iter().cloned());
    partes
        .into_iter()
        .map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a })
        .collect::<Vec<_>>()
        .join(" ")
}

fn bloque_entorno(overrides: &[(String, String)]) -> Vec<u16> {
    let mut entorno: BTreeMap<String, String> = std::env::vars()
        .map(|(k, v)| (k.to_uppercase(), format!("{k}={v}")))
        .collect();
    for (clave, valor) in overrides {
        entorno.insert(clave.to_uppercase(), format!("{clave}={valor}"));
    }
    let mut bloque: Vec<u16> = entorno.values().flat_map(|par| par.encode_utf16().chain(Some(0))).collect();
    bloque.push(0);
    bloque
}

unsafe fn lanzar_token(comando: &str, cwd: Option<&str>, entorno: &[u16]) -> WinResult<SalidaAislada> {
    let mut actual = HANDLE::default();
    OpenProcessToken(
        GetCurrentProcess(),
        TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY,
        &mut actual,
    )?;
    let admins = [SID_AND_ATTRIBUTES {
        Sid: sid_de("S-1-5-32-544")?,
        Attributes: 0,
    }];
    let mut nuevo = HANDLE::default();
    CreateRestrictedToken(actual, DISABLE_MAX_PRIVILEGE, Some(&admins), None, None, &mut nuevo)?;
    let sa = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: null_mut(),
        bInheritHandle: true.into(),
    };
    let (mut lee, mut escribe) = (HANDLE::default(), HANDLE::default());
    CreatePipe(&mut lee, &mut escribe, Some(&sa), 0)?;
    SetHandleInformation(lee, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0))?;
    let mut si = STARTUPINFOW::default();
    si.cb = size_of::<STARTUPINFOW>() as u32;
    si.dwFlags = STARTF_USESTDHANDLES;
    let stdin_nulo = CreateFileW(PCWSTR(w("NUL").as_ptr()), FILE_GENERIC_READ.0, FILE_SHARE_READ | FILE_SHARE_WRITE, Some(&sa), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None)?;
    si.hStdInput = stdin_nulo;
    si.hStdOutput = escribe;
    si.hStdError = escribe;
    let mut pi = PROCESS_INFORMATION::default();
    let mut cmd = w(comando);
    let wcwd = cwd.map(w);
    CreateProcessAsUserW(
        nuevo,
        PCWSTR::null(),
        PWSTR(cmd.as_mut_ptr()),
        None,
        None,
        true,
        CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
        Some(entorno.as_ptr() as *const c_void),
        wcwd.as_ref().map(|v| PCWSTR(v.as_ptr())).unwrap_or(PCWSTR::null()),
        &si,
        &mut pi,
    )?;
    CloseHandle(stdin_nulo)?;
    CloseHandle(escribe)?;
    let mut salida = Vec::new();
    let mut trozo = [0u8; 4096];
    loop {
        let mut n = 0u32;
        if ReadFile(lee, Some(&mut trozo), Some(&mut n), None).is_err() || n == 0 {
            break;
        }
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
    Ok(SalidaAislada {
        exit_code: codigo as i32,
        stdout: String::from_utf8_lossy(&salida).to_string(),
        stderr: String::new(),
    })
}

unsafe fn lanzar_appcontainer(
    sid_ac: PSID,
    red: bool,
    comando: &str,
    cwd: Option<&str>,
    entorno: &[u16],
) -> WinResult<SalidaAislada> {
    let mut caps: Vec<SID_AND_ATTRIBUTES> = vec![];
    if red {
        for s in ["S-1-15-3-1", "S-1-15-3-3"] {
            caps.push(SID_AND_ATTRIBUTES {
                Sid: sid_de(s)?,
                Attributes: 4,
            });
        }
    }
    let sc = SECURITY_CAPABILITIES {
        AppContainerSid: sid_ac,
        Capabilities: if caps.is_empty() { null_mut() } else { caps.as_mut_ptr() },
        CapabilityCount: caps.len() as u32,
        Reserved: 0,
    };
    let mut tam = 0usize;
    let _ = InitializeProcThreadAttributeList(LPPROC_THREAD_ATTRIBUTE_LIST(null_mut()), 1, 0, &mut tam);
    let mut buf = vec![0u8; tam];
    let lista = LPPROC_THREAD_ATTRIBUTE_LIST(buf.as_mut_ptr() as *mut c_void);
    InitializeProcThreadAttributeList(lista, 1, 0, &mut tam)?;
    UpdateProcThreadAttribute(
        lista,
        0,
        PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES as usize,
        Some(&sc as *const _ as *const c_void),
        size_of::<SECURITY_CAPABILITIES>(),
        None,
        None,
    )?;
    let sa = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: null_mut(),
        bInheritHandle: true.into(),
    };
    let (mut lee, mut escribe) = (HANDLE::default(), HANDLE::default());
    CreatePipe(&mut lee, &mut escribe, Some(&sa), 0)?;
    SetHandleInformation(lee, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0))?;
    let mut si = STARTUPINFOEXW::default();
    si.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    let stdin_nulo = CreateFileW(PCWSTR(w("NUL").as_ptr()), FILE_GENERIC_READ.0, FILE_SHARE_READ | FILE_SHARE_WRITE, Some(&sa), OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None)?;
    si.StartupInfo.hStdInput = stdin_nulo;
    si.StartupInfo.hStdOutput = escribe;
    si.StartupInfo.hStdError = escribe;
    si.lpAttributeList = lista;
    let mut pi = PROCESS_INFORMATION::default();
    let mut cmd = w(comando);
    let wcwd = cwd.map(w);
    CreateProcessW(
        PCWSTR::null(),
        PWSTR(cmd.as_mut_ptr()),
        None,
        None,
        true,
        EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
        Some(entorno.as_ptr() as *const c_void),
        wcwd.as_ref().map(|v| PCWSTR(v.as_ptr())).unwrap_or(PCWSTR::null()),
        &si.StartupInfo,
        &mut pi,
    )?;
    CloseHandle(stdin_nulo)?;
    CloseHandle(escribe)?;
    let mut salida = Vec::new();
    let mut trozo = [0u8; 4096];
    loop {
        let mut n = 0u32;
        if ReadFile(lee, Some(&mut trozo), Some(&mut n), None).is_err() || n == 0 {
            break;
        }
        salida.extend_from_slice(&trozo[..n as usize]);
    }
    WaitForSingleObject(pi.hProcess, INFINITE);
    let mut codigo = 0u32;
    GetExitCodeProcess(pi.hProcess, &mut codigo)?;
    CloseHandle(pi.hProcess)?;
    CloseHandle(pi.hThread)?;
    CloseHandle(lee)?;
    DeleteProcThreadAttributeList(lista);
    let _ = null::<u8>();
    Ok(SalidaAislada {
        exit_code: codigo as i32,
        stdout: String::from_utf8_lossy(&salida).to_string(),
        stderr: String::new(),
    })
}

unsafe fn esperar_o_cancelar(proceso: HANDLE, cancelado: Option<&AtomicBool>) -> Result<u32, String> {
    loop {
        if let Some(flag) = cancelado {
            if flag.load(Ordering::SeqCst) {
                let _ = TerminateProcess(proceso, 1);
                return Err("CANCELLED".into());
            }
        }
        let w = WaitForSingleObject(proceso, 50);
        if w == WAIT_OBJECT_0 {
            let mut codigo = 0u32;
            GetExitCodeProcess(proceso, &mut codigo).map_err(|e| format!("WIN_EXIT_CODE: {e}"))?;
            return Ok(codigo);
        }
    }
}

impl Aislamiento for AislamientoWindows {
    fn nombre(&self) -> &'static str {
        "windows-appcontainer-token"
    }

    fn ejecutar(&self, solicitud: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.ejecutar_con_cancelacion(solicitud, None)
    }

    fn ejecutar_cancelable(
        &self,
        solicitud: &SolicitudAislada,
        cancelado: &AtomicBool,
    ) -> Result<SalidaAislada, String> {
        self.ejecutar_con_cancelacion(solicitud, Some(cancelado))
    }
}

impl AislamientoWindows {
    // shortcut: las rutas Win32 leen la tubería antes de esperar al proceso;
    // mover lectura a un hilo y usar Job Object antes de activar timeout_ms en Windows.
    fn ejecutar_con_cancelacion(
        &self,
        solicitud: &SolicitudAislada,
        cancelado: Option<&AtomicBool>,
    ) -> Result<SalidaAislada, String> {
        if let Some(flag) = cancelado {
            if flag.load(Ordering::SeqCst) {
                return Err("CANCELLED".into());
            }
        }
        let _ = esperar_o_cancelar;
        let comando = construir_linea_comando(solicitud);
        let cwd = solicitud.cwd.to_string_lossy().to_string();
        let entorno = bloque_entorno(&solicitud.env);

        if solicitud.modo == ModoAislamiento::TokenRestringidoAgy {
            return unsafe { lanzar_token(&comando, Some(&cwd), &entorno) }
                .map_err(|e| format!("WIN_TOKEN_ERROR: {e}"));
        }

        unsafe {
            let nombre = format!("castor.fiber.{}", std::process::id());
            let _ = DeleteAppContainerProfile(PCWSTR(w(&nombre).as_ptr()));
            let sid_ac = CreateAppContainerProfile(
                PCWSTR(w(&nombre).as_ptr()),
                PCWSTR(w("Quimera Fiber").as_ptr()),
                PCWSTR(w("Aislamiento temporal de un agente").as_ptr()),
                None,
            )
            .map_err(|e| format!("WIN_APPCONTAINER_CREATE: {e}"))?;

            let mut aplicados: Vec<String> = vec![];
            let resultado = (|| -> WinResult<SalidaAislada> {
                for d in &solicitud.lectura_rx {
                    let s = d.to_string_lossy().to_string();
                    modificar_acl(&s, sid_ac, (FILE_GENERIC_READ | FILE_GENERIC_EXECUTE).0, GRANT_ACCESS)?;
                    aplicados.push(s);
                }
                for d in &solicitud.escritura_rw {
                    let s = d.to_string_lossy().to_string();
                    modificar_acl(&s, sid_ac, FILE_ALL_ACCESS.0, GRANT_ACCESS)?;
                    aplicados.push(s);
                }
                for (clave, valor) in &solicitud.env {
                    if clave == "CLAUDE_CONFIG_DIR" || (clave == "HOME" && solicitud.modo == ModoAislamiento::TokenRestringidoAgy) {
                        let s = valor.clone();
                        if !aplicados.contains(&s) { modificar_acl(&s, sid_ac, FILE_ALL_ACCESS.0, GRANT_ACCESS)?; aplicados.push(s); }
                    }
                }
                lanzar_appcontainer(sid_ac, solicitud.permitir_red, &comando, Some(&cwd), &entorno)
            })();

            for d in &aplicados {
                let _ = modificar_acl(d, sid_ac, 0, REVOKE_ACCESS);
            }
            let _ = DeleteAppContainerProfile(PCWSTR(w(&nombre).as_ptr()));
            resultado.map_err(|e| format!("WIN_APPCONTAINER_RUN: {e}"))
        }
    }
}
