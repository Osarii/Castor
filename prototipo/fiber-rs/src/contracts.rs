//! Hashes SHA-256 y rutas protegidas del repositorio.

use sha2::{Digest, Sha256};

pub const PROTECTED_PATHS: &[&str] = &[
    ".git",
    ".osari",
    ".orchestor",
    ".worktrees",
    "contracts",
    "orchestor.md",
    "agents.md",
    "claude.md",
    ".cursorrules",
    "docs/rules",
];

pub fn sha256_hex(texto: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(texto.as_bytes());
    hex::encode(hasher.finalize())
}

/// Indica si una ruta relativa toca alguna ruta protegida del repositorio.
pub fn es_ruta_protegida(ruta: &str) -> bool {
    let norm = ruta.trim().replace('\\', "/").to_lowercase();
    let limpia = norm.trim_start_matches("./");
    if limpia.split('/').any(|p| p == ".git" || p == ".ssh" || p == ".aws" || p == ".gnupg"
        || p.starts_with(".env") || p == "id_rsa" || p == "id_ed25519" || p == "id_ecdsa" || p == "id_dsa"
        || p.ends_with(".pem") || p.ends_with(".key") || p.ends_with(".p12") || p.ends_with(".pfx")) { return true; }
    PROTECTED_PATHS.iter().any(|p| {
        let prot = p.to_lowercase();
        limpia == prot || limpia.starts_with(&format!("{prot}/"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_hex_es_determinista() {
        let a = sha256_hex("quimera");
        let b = sha256_hex("quimera");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn detecta_rutas_protegidas() {
        assert!(es_ruta_protegida(".git/config"));
        assert!(es_ruta_protegida("CLAUDE.md"));
        assert!(es_ruta_protegida("docs/rules/seguridad.md"));
        assert!(!es_ruta_protegida("src/modulo.js"));
    }
}
