use portable_pty::CommandBuilder;
use std::{ffi::OsString, path::Path};

// Lista positiva: ninguna clave de API, cuenta, motor o proyecto se hereda.
pub fn permitido(clave: &str) -> bool {
    matches!(clave.to_ascii_uppercase().as_str(), "PATH" | "HOME" | "USERPROFILE" | "USER" | "LOGNAME" | "SYSTEMROOT" | "WINDIR" | "COMSPEC" | "TMP" | "TEMP" | "TMPDIR" | "LANG" | "LC_ALL" | "LC_CTYPE")
}

pub fn preparar(cmd: &mut CommandBuilder, heredado: impl Iterator<Item = (OsString, OsString)>, cuenta: Option<(&str, &Path, &Path)>) -> Result<(), String> {
    cmd.env_clear();
    for (clave, valor) in heredado { if permitido(&clave.to_string_lossy()) { cmd.env(clave, valor); } }
    cmd.env("TERM", "xterm-256color");
    cmd.env("HISTFILE", if cfg!(windows) { "NUL" } else { "/dev/null" });
    if let Some((proveedor, ruta, bin)) = cuenta {
        let clave = match proveedor { "codex" => "CODEX_HOME", "claude" => "CLAUDE_CONFIG_DIR", _ => return Err("Gravity no garantiza separación de cuentas; utiliza su inicio de sesión habitual.".into()) };
        // Claude predeterminado conserva el comportamiento del motor y su posible Keychain.
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default();
        if proveedor != "claude" || ruta != Path::new(&home).join(".claude") { cmd.env(clave, ruta); }
        cmd.env("QUIMERA_CLI", bin);
        bin.parent().ok_or("Ruta de CLI inválida")?;
        // Incluye la carpeta de `node` aunque Quimera se haya abierto desde el Finder.
        let path = fiber_rs::objetivo_proveedores::path_para_cli(Some(bin), cmd.get_env("PATH"));
        cmd.env("PATH", path);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn elimina_claves_y_cuentas_y_elige_solo_la_solicitada() {
        for proveedor in ["codex", "claude"] {
            let mut cmd = CommandBuilder::new("sh");
            preparar(&mut cmd, ["CODEX_HOME", "CLAUDE_CONFIG_DIR", "OPENAI_API_KEY", "ANTHROPIC_API_KEY", "GEMINI_API_KEY", "GOOGLE_APPLICATION_CREDENTIALS", "ENV", "BASH_ENV", "NODE_OPTIONS", "ORCHESTOR_DATA_DIR", "SSH_AUTH_SOCK"].into_iter().map(|k| (k.into(), "ajena".into())), Some((proveedor, Path::new("/cuenta"), Path::new("/cli/agente")))).unwrap();
            assert_eq!(cmd.get_env(if proveedor == "codex" { "CODEX_HOME" } else { "CLAUDE_CONFIG_DIR" }), Some(Path::new("/cuenta").as_os_str()));
            assert!(cmd.get_env(if proveedor == "codex" { "CLAUDE_CONFIG_DIR" } else { "CODEX_HOME" }).is_none());
            assert!(cmd.get_env("OPENAI_API_KEY").is_none());
            assert!(cmd.get_env("BASH_ENV").is_none());
        }
        assert!(!permitido("ANTHROPIC_AUTH_TOKEN"));
    }
}
