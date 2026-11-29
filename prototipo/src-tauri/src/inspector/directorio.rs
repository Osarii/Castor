use std::path::Path;
pub struct Entrada { pub nombre: String, pub carpeta: bool }

#[cfg(target_os = "macos")]
pub fn listar(root: &Path, ruta: &str, limite: usize) -> Result<Vec<Entrada>, String> {
    use std::{ffi::{CStr, c_char, c_void}, os::fd::{IntoRawFd, FromRawFd}};
    // Disposición de dirent de Darwin (SDK sys/dirent.h); no se incorpora otra dependencia.
    #[repr(C, packed(4))]
    struct Dirent { ino: u64, seekoff: u64, reclen: u16, namlen: u16, tipo: u8, nombre: [c_char; 1] }
    unsafe extern "C" {
        #[cfg_attr(target_arch = "x86_64", link_name = "fdopendir$INODE64")]
        fn fdopendir(fd: i32) -> *mut c_void;
        #[cfg_attr(target_arch = "x86_64", link_name = "readdir$INODE64")]
        fn readdir(dir: *mut c_void) -> *mut Dirent;
        fn closedir(dir: *mut c_void) -> i32;
        fn __error() -> *mut i32;
    }
    struct Directorio(*mut c_void);
    impl Drop for Directorio { fn drop(&mut self) { unsafe { closedir(self.0); } } }
    let fd = super::lectura::abrir(root, ruta, true)?.into_raw_fd();
    let ptr = unsafe { fdopendir(fd) };
    if ptr.is_null() { drop(unsafe { std::fs::File::from_raw_fd(fd) }); return Err("No se pudo leer la carpeta".into()); }
    let dir = Directorio(ptr);
    let mut entradas = vec![];
    while entradas.len() < limite {
        unsafe { *__error() = 0; }
        let ptr = unsafe { readdir(dir.0) };
        if ptr.is_null() {
            if unsafe { *__error() } != 0 { return Err("No se pudo leer una entrada".into()); }
            break;
        }
        let entrada = unsafe { &*ptr };
        let Ok(nombre) = unsafe { CStr::from_ptr(entrada.nombre.as_ptr()) }.to_str() else { continue; };
        if nombre == "." || nombre == ".." { continue; }
        entradas.push(Entrada { nombre: nombre.into(), carpeta: entrada.tipo == 4 });
    }
    Ok(entradas)
}

#[cfg(not(target_os = "macos"))]
pub fn listar(root: &Path, ruta: &str, limite: usize) -> Result<Vec<Entrada>, String> {
    let _file = super::lectura::abrir(root, ruta, true)?;
    #[cfg(target_os = "linux")]
    let path = { use std::os::fd::AsRawFd; std::path::PathBuf::from(format!("/proc/self/fd/{}", _file.as_raw_fd())) };
    #[cfg(not(target_os = "linux"))]
    let path = super::rutas::resolver(root, ruta, false)?;
    let mut entradas = vec![];
    for entrada in std::fs::read_dir(path).map_err(|_| "No se pudo leer la carpeta")?.take(limite) {
        let entrada = entrada.map_err(|_| "No se pudo leer una entrada")?;
        let Some(nombre) = entrada.file_name().to_str().map(str::to_owned) else { continue; };
        entradas.push(Entrada { nombre, carpeta: entrada.file_type().map_err(|_| "No se pudo leer el tipo de archivo")?.is_dir() });
    }
    Ok(entradas)
}
