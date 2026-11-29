use std::{fs::File, path::{Component, Path}};

/// openat mantiene cada padre abierto: un cambio concurrente por un enlace no escapa del proyecto.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub fn abrir(root: &Path, ruta: &str, carpeta: bool) -> Result<File, String> {
    use std::{ffi::CString, os::{fd::{AsRawFd, FromRawFd}, unix::ffi::OsStrExt}};
    unsafe extern "C" { fn openat(fd: i32, path: *const std::ffi::c_char, flags: i32, ...) -> i32; }
    #[cfg(target_os = "macos")]
    const BASE: i32 = 0x100 | 0x4 | 0x1000000; // O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC
    #[cfg(target_os = "macos")]
    const DIRECTORY: i32 = 0x100000;
    #[cfg(target_os = "linux")]
    const BASE: i32 = 0x20000 | 0x800 | 0x80000;
    #[cfg(target_os = "linux")]
    const DIRECTORY: i32 = 0x10000;
    let mut actual = File::open(root).map_err(|_| "Proyecto no disponible")?;
    let partes: Vec<_> = Path::new(ruta).components().filter(|c| *c != Component::CurDir).collect();
    for (i, parte) in partes.iter().enumerate() {
        if !matches!(parte, Component::Normal(_)) { return Err("Ruta fuera del proyecto".into()); }
        let nombre = CString::new(parte.as_os_str().as_bytes()).map_err(|_| "Ruta inválida")?;
        let flags = BASE | if carpeta || i + 1 < partes.len() { DIRECTORY } else { 0 };
        let fd = unsafe { openat(actual.as_raw_fd(), nombre.as_ptr(), flags) };
        if fd < 0 { return Err("Archivo no disponible o enlace simbólico bloqueado.".into()); }
        actual = unsafe { File::from_raw_fd(fd) };
    }
    Ok(actual)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn abrir(root: &Path, ruta: &str, _: bool) -> Result<File, String> {
    let fisica = super::rutas::resolver(root, ruta, false)?;
    #[cfg(windows)]
    let file = {
        use std::os::windows::{fs::{OpenOptionsExt, MetadataExt}, io::AsRawHandle};
        #[link(name = "kernel32")]
        unsafe extern "system" { fn GetFinalPathNameByHandleW(handle: *mut std::ffi::c_void, path: *mut u16, size: u32, flags: u32) -> u32; }
        // BACKUP_SEMANTICS permite directorios; OPEN_REPARSE_POINT evita seguir enlaces en la hoja.
        let file = std::fs::OpenOptions::new().read(true).custom_flags(0x02000000 | 0x00200000).open(fisica).map_err(|_| "Archivo no disponible")?;
        if file.metadata().map_err(|_| "Archivo no disponible")?.file_attributes() & 0x400 != 0 { return Err("Reparse point bloqueado.".into()); }
        let mut buffer = vec![0u16; 32768];
        let n = unsafe { GetFinalPathNameByHandleW(file.as_raw_handle(), buffer.as_mut_ptr(), buffer.len() as u32, 0) } as usize;
        if n == 0 || n >= buffer.len() { return Err("No se pudo validar la ruta física abierta.".into()); }
        use std::os::windows::ffi::OsStringExt;
        let final_path = std::path::PathBuf::from(std::ffi::OsString::from_wide(&buffer[..n]));
        let interior = final_path.strip_prefix(root).map_err(|_| "Archivo fuera del proyecto")?;
        if super::rutas::secreto(interior) { return Err("Archivo protegido.".into()); }
        file
    };
    #[cfg(not(windows))]
    let file = File::open(fisica).map_err(|_| "Archivo no disponible")?;
    super::rutas::resolver(root, ruta, false)?;
    Ok(file)
}

