//! Correo de la cuenta con sesión iniciada, leído de los archivos locales de cada CLI.
//! Solo se extrae el correo; tokens y demás datos nunca salen de esta función.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use fiber_rs::cuentas_agente::Proveedor;
use serde_json::Value;
use std::{io::Read, path::Path};

const LIMITE_AUTH: u64 = 256 * 1024;
const LIMITE_CLAUDE: u64 = 64 * 1024 * 1024;

fn leer_json(ruta: &Path, limite: u64) -> Option<Value> {
    let meta = std::fs::symlink_metadata(ruta).ok()?;
    if !meta.is_file() || meta.len() > limite { return None; }
    let mut texto = String::new();
    std::fs::File::open(ruta).ok()?.take(limite).read_to_string(&mut texto).ok()?;
    serde_json::from_str(&texto).ok()
}

fn correo_valido(texto: &str) -> Option<String> {
    let t = texto.trim();
    let (usuario, dominio) = t.split_once('@')?;
    (t.len() <= 254 && !usuario.is_empty() && dominio.contains('.') && !t.chars().any(|c| c.is_control() || c.is_whitespace()))
        .then(|| t.to_owned())
}

/// Correo del `id_token` de `$CODEX_HOME/auth.json` (sin verificar la firma: solo se muestra).
pub(crate) fn correo_codex(codex_home: &Path) -> Option<String> {
    let auth = leer_json(&codex_home.join("auth.json"), LIMITE_AUTH)?;
    let token = auth.pointer("/tokens/id_token")?.as_str()?;
    let carga = token.split('.').nth(1)?;
    let datos: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(carga.trim_end_matches('=')).ok()?).ok()?;
    correo_valido(datos.get("email")?.as_str()?)
}

/// Correo de `oauthAccount.emailAddress` en el `.claude.json` del perfil.
/// La cuenta predeterminada usa `~/.claude.json`; un perfil propio, el de su carpeta.
pub(crate) fn correo_claude(config: &Path, home: Option<&Path>) -> Option<String> {
    let archivo = match home { Some(h) => h.join(".claude.json"), None => config.join(".claude.json") };
    let datos = leer_json(&archivo, LIMITE_CLAUDE)?;
    correo_valido(datos.pointer("/oauthAccount/emailAddress")?.as_str()?)
}

pub(crate) fn correo(proveedor: Proveedor, ruta: &Path, predeterminada: bool) -> Option<String> {
    match proveedor {
        Proveedor::Codex => correo_codex(ruta),
        Proveedor::Claude => {
            let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
            correo_claude(ruta, if predeterminada { home.as_deref() } else { None })
        }
        // Gravity guarda la identidad en el llavero; no hay un archivo legible con el correo.
        Proveedor::Agy => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lee_solo_el_correo_de_codex_y_claude() {
        let dir = std::env::temp_dir().join(format!("correo-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let carga = URL_SAFE_NO_PAD.encode(serde_json::json!({"email": "ana@ejemplo.com", "name": "Ana"}).to_string());
        std::fs::write(dir.join("auth.json"), serde_json::json!({"tokens": {"id_token": format!("e30.{carga}.firma"), "access_token": "secreto"}}).to_string()).unwrap();
        assert_eq!(correo_codex(&dir).as_deref(), Some("ana@ejemplo.com"));
        std::fs::write(dir.join(".claude.json"), serde_json::json!({"oauthAccount": {"emailAddress": "beto@ejemplo.com"}}).to_string()).unwrap();
        assert_eq!(correo_claude(&dir, None).as_deref(), Some("beto@ejemplo.com"));
        assert_eq!(correo_claude(&dir.join("x"), Some(&dir)).as_deref(), Some("beto@ejemplo.com"));
        std::fs::write(dir.join("auth.json"), serde_json::json!({"tokens": {"id_token": "basura"}}).to_string()).unwrap();
        assert!(correo_codex(&dir).is_none());
        assert!(correo_valido("sin-arroba").is_none());
        assert!(correo_valido("a b@c.com").is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
