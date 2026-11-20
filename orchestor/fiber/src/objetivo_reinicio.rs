/// The identity is recorded before the process can start. A supervisor restart
/// within the same boot does not prove that its former children stopped.
pub(crate) fn identidad_arranque() -> Option<String> {
    #[cfg(target_os = "linux")]
    let valor = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    #[cfg(target_os = "macos")]
    let valor = {
        let salida = std::process::Command::new("/usr/sbin/sysctl")
            .args(["-n", "kern.bootsessionuuid"])
            .output()
            .ok()?;
        if !salida.status.success() {
            return None;
        }
        String::from_utf8(salida.stdout).ok()?
    };
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    return uuid::Uuid::parse_str(valor.trim())
        .ok()
        .map(|id| id.to_string());

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    None
}

pub(crate) fn cambio_arranque(reserva: Option<&str>, actual: Option<&str>) -> bool {
    matches!((reserva, actual), (Some(anterior), Some(nuevo)) if anterior != nuevo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exige_dos_identidades_y_un_arranque_distinto() {
        assert!(!cambio_arranque(None, Some("actual")));
        assert!(!cambio_arranque(Some("anterior"), None));
        assert!(!cambio_arranque(Some("a"), Some("a")));
        assert!(cambio_arranque(Some("a"), Some("b")));
    }
}
