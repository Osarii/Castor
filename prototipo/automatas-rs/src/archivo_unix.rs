// Las operaciones se hacen relativas al descriptor de la carpeta. Cada componente
// se abre con O_NOFOLLOW, incluso si alguien cambia la ruta durante la escritura.
use std::{
    ffi::CString,
    fs::File,
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            ffi::OsStrExt,
            fs::{MetadataExt, PermissionsExt},
        },
    },
    path::{Component, Path},
};

#[cfg(target_os = "macos")]
const NOFOLLOW: i32 = 0x100;
#[cfg(target_os = "macos")]
const DIRECTORY: i32 = 0x100000;
#[cfg(target_os = "macos")]
const CREATE_EXCLUSIVE: i32 = 0x200 | 0x800;
#[cfg(target_os = "macos")]
const CLOEXEC: i32 = 0x1000000;
#[cfg(target_os = "macos")]
const NONBLOCK: i32 = 0x4;

#[cfg(target_os = "linux")]
const NOFOLLOW: i32 = 0x20000;
#[cfg(target_os = "linux")]
const DIRECTORY: i32 = 0x10000;
#[cfg(target_os = "linux")]
const CREATE_EXCLUSIVE: i32 = 0x40 | 0x80;
#[cfg(target_os = "linux")]
const CLOEXEC: i32 = 0x80000;
#[cfg(target_os = "linux")]
const NONBLOCK: i32 = 0x800;

unsafe extern "C" {
    fn openat(dir: i32, nombre: *const std::ffi::c_char, flags: i32, ...) -> i32;
    fn renameat(
        origen: i32,
        nombre: *const std::ffi::c_char,
        destino: i32,
        nuevo: *const std::ffi::c_char,
    ) -> i32;
    fn linkat(
        origen: i32,
        nombre: *const std::ffi::c_char,
        destino: i32,
        nuevo: *const std::ffi::c_char,
        flags: i32,
    ) -> i32;
    fn unlinkat(dir: i32, nombre: *const std::ffi::c_char, flags: i32) -> i32;
}

pub(super) struct Carpeta(File);

fn abrir(dir: &File, nombre: &CString, flags: i32, modo: u32) -> io::Result<File> {
    // SAFETY: nombre es una cadena C viva; el descriptor nuevo pertenece a File.
    let fd = unsafe {
        openat(
            dir.as_raw_fd(),
            nombre.as_ptr(),
            flags | NOFOLLOW | CLOEXEC,
            modo,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { File::from_raw_fd(fd) })
}

impl Carpeta {
    pub(super) fn abrir(ruta: &Path) -> Result<Self, String> {
        if !ruta.is_absolute() {
            return Err("Elegí una carpeta fija existente.".into());
        }
        let mut dir = File::open("/").map_err(|e| e.to_string())?;
        for parte in ruta.components() {
            match parte {
                Component::RootDir | Component::CurDir => {}
                Component::Normal(nombre) => {
                    let nombre =
                        CString::new(nombre.as_bytes()).map_err(|_| "Carpeta inválida.")?;
                    dir = abrir(&dir, &nombre, DIRECTORY, 0)
                        .map_err(|_| "La carpeta cambió o contiene un enlace.")?;
                }
                _ => return Err("Elegí una carpeta fija existente.".into()),
            }
        }
        Ok(Self(dir))
    }

    pub(super) fn identidad(&self) -> Result<(u64, u64), String> {
        let m = self
            .0
            .metadata()
            .map_err(|_| "No se pudo consultar la carpeta.")?;
        Ok((m.dev(), m.ino()))
    }

    pub(super) fn leer(&self, nombre: &str, max: usize) -> Result<Option<(String, u32)>, String> {
        let nombre = CString::new(nombre).map_err(|_| "Nombre inválido.")?;
        let f = match abrir(&self.0, &nombre, NONBLOCK, 0) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("El destino no es un archivo normal.".into()),
        };
        let metadatos = f
            .metadata()
            .map_err(|_| "No se pudo consultar el archivo actual.")?;
        if !metadatos.is_file() {
            return Err("El destino no es un archivo normal.".into());
        }
        let mut contenido = String::new();
        f.take((max + 1) as u64)
            .read_to_string(&mut contenido)
            .map_err(|_| "No se pudo leer el archivo actual.")?;
        if contenido.len() > max {
            return Err("El archivo supera los 256 KB.".into());
        }
        Ok(Some((contenido, metadatos.mode() & 0o777)))
    }

    pub(super) fn escribir(
        &self,
        nombre: &str,
        contenido: &str,
        reemplazar: bool,
        verificar: impl FnOnce() -> Result<Option<u32>, String>,
    ) -> Result<(), String> {
        let nombre = CString::new(nombre).map_err(|_| "Nombre inválido.")?;
        let temporal = CString::new(format!(".{}.tmp", uuid::Uuid::new_v4())).unwrap();
        let fd = self.0.as_raw_fd();
        let mut archivo = abrir(
            &self.0,
            &temporal,
            1 | CREATE_EXCLUSIVE,
            if reemplazar { 0 } else { 0o666 },
        )
        .map_err(|_| "No se pudo preparar el archivo.")?;
        let resultado = (|| {
            archivo
                .write_all(contenido.as_bytes())
                .and_then(|_| archivo.sync_all())
                .map_err(|_| "No se pudo guardar el archivo.")?;
            let modo = verificar()?;
            if reemplazar {
                let modo = modo.ok_or("El archivo cambió desde que pedimos tu aprobación.")?;
                archivo
                    .set_permissions(std::fs::Permissions::from_mode(modo))
                    .and_then(|_| archivo.sync_all())
                    .map_err(|_| "No se pudieron conservar los permisos del archivo.")?;
            }
            // SAFETY: ambos nombres son cadenas C vivas y fd permanece abierto.
            let r = unsafe {
                if reemplazar {
                    renameat(fd, temporal.as_ptr(), fd, nombre.as_ptr())
                } else {
                    linkat(fd, temporal.as_ptr(), fd, nombre.as_ptr(), 0)
                }
            };
            if r != 0 {
                return Err("No se pudo escribir el archivo.".into());
            }
            self.0
                .sync_all()
                .map_err(|_| crate::cambios::ESCRITURA_INCIERTA.into())
        })();
        unsafe {
            unlinkat(fd, temporal.as_ptr(), 0);
        }
        resultado
    }
}
