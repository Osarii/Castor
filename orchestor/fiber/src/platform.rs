use std::fs::Metadata;
use std::path::Path;
use std::process::{Command, ExitStatus};

#[cfg(unix)]
pub const TERM_SIGNAL: i32 = libc::SIGTERM;
#[cfg(unix)]
pub const KILL_SIGNAL: i32 = libc::SIGKILL;

// Windows no expone señales POSIX. Estos valores se conservan en los recibos
// para mantener estable el contrato serializado; la terminación real usa
// taskkill sobre el árbol de procesos.
#[cfg(windows)]
pub const TERM_SIGNAL: i32 = 15;
#[cfg(windows)]
pub const KILL_SIGNAL: i32 = 9;

#[cfg(unix)]
pub fn metadata_size(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.size()
}

#[cfg(windows)]
pub fn metadata_size(meta: &Metadata) -> u64 {
    use std::os::windows::fs::MetadataExt;
    meta.file_size()
}

#[cfg(unix)]
pub fn metadata_file_id(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.ino()
}

#[cfg(windows)]
pub fn metadata_file_id(meta: &Metadata) -> u64 {
    use std::os::windows::fs::MetadataExt;
    // La API estable de MetadataExt no expone todavía el índice NTFS por
    // handle. creation_time es estable para el archivo durante la lectura y se
    // combina con tamaño/mtime en las comprobaciones de carrera del llamador.
    meta.creation_time()
}

#[cfg(unix)]
pub fn metadata_volume_id(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.dev()
}

#[cfg(windows)]
pub fn metadata_volume_id(_meta: &Metadata) -> u64 {
    0
}

#[cfg(unix)]
pub fn metadata_links(meta: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.nlink()
}

#[cfg(windows)]
pub fn metadata_links(_meta: &Metadata) -> u64 {
    1
}

#[cfg(unix)]
pub fn metadata_mode(meta: &Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt;
    meta.mode()
}

#[cfg(windows)]
pub fn metadata_mode(_meta: &Metadata) -> u32 {
    // Git para Windows no conserva el bit ejecutable de NTFS. Los archivos
    // regulares se representan con el modo estable 100644.
    0o100644
}

#[cfg(unix)]
pub fn metadata_mtime_ns(meta: &Metadata) -> i128 {
    use std::os::unix::fs::MetadataExt;
    (meta.mtime() as i128) * 1_000_000_000 + (meta.mtime_nsec() as i128)
}

#[cfg(windows)]
pub fn metadata_mtime_ns(meta: &Metadata) -> i128 {
    use std::os::windows::fs::MetadataExt;
    (meta.last_write_time() as i128) * 100
}

#[cfg(unix)]
pub fn metadata_ctime_ns(meta: &Metadata) -> i128 {
    use std::os::unix::fs::MetadataExt;
    (meta.ctime() as i128) * 1_000_000_000 + (meta.ctime_nsec() as i128)
}

#[cfg(windows)]
pub fn metadata_ctime_ns(meta: &Metadata) -> i128 {
    use std::os::windows::fs::MetadataExt;
    (meta.creation_time() as i128) * 100
}

#[cfg(unix)]
pub fn set_private_permissions(path: &Path, directory: bool) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = if directory { 0o700 } else { 0o600 };
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

#[cfg(windows)]
pub fn set_private_permissions(path: &Path, _directory: bool) -> std::io::Result<()> {
    // Los archivos se crean dentro del perfil del usuario y heredan su DACL.
    // Quitar esa herencia rompería el acceso de SYSTEM/Administradores, por lo
    // que en Windows se conserva deliberadamente la ACL segura del directorio.
    let _ = std::fs::metadata(path)?;
    Ok(())
}

#[cfg(unix)]
pub fn configure_process_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(windows)]
pub fn configure_process_group(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    command.creation_flags(CREATE_NEW_PROCESS_GROUP);
}

#[cfg(unix)]
pub fn exit_signal(status: ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

#[cfg(windows)]
pub fn exit_signal(_status: ExitStatus) -> Option<i32> {
    None
}

pub fn path_is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    #[allow(clippy::needless_return)]
    {
        return metadata_mode(&meta) & 0o111 != 0;
    }
    #[cfg(windows)]
    {
        path.extension()
            .and_then(|value| value.to_str())
            .map(|ext| {
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "exe" | "com" | "cmd" | "bat"
                )
            })
            .unwrap_or(false)
    }
}
