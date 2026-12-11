//! Auditoría de alcance de archivos modificados (port de `src/scope-audit.mjs`).

use serde::{Deserialize, Serialize};

use crate::contracts::es_ruta_protegida;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ViolacionAlcance {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoAuditoriaAlcance {
    pub ok: bool,
    pub violations: Vec<ViolacionAlcance>,
}

/// Rutas portables estrictas; no normalizar entradas que podrían ocultar escapes.
pub fn ruta_relativa_valida(ruta: &str) -> bool {
    !ruta.is_empty() && ruta.trim() == ruta
        && !ruta.contains(['\\', ':', '*', '?', '[', ']', '{', '}'])
        && !ruta.chars().any(char::is_control)
        && !ruta.split('/').any(|p| p.is_empty() || p == "." || p == ".." || p.ends_with(['.', ' '])
            || es_dispositivo_windows(p))
}

fn es_dispositivo_windows(parte: &str) -> bool {
    let nombre = parte.split('.').next().unwrap_or(parte);
    match nombre.len() {
        3 => ["con", "prn", "aux", "nul"].iter().any(|p| nombre.eq_ignore_ascii_case(p)),
        4 => (nombre.as_bytes()[..3].eq_ignore_ascii_case(b"com") || nombre.as_bytes()[..3].eq_ignore_ascii_case(b"lpt"))
            && matches!(nombre.as_bytes()[3], b'1'..=b'9'),
        _ => false,
    }
}

pub fn patron_valido(patron: &str) -> bool {
    if patron == "**" { return true; }
    let ruta = patron.strip_suffix("/**").or_else(|| patron.strip_suffix("/*"))
        .or_else(|| patron.strip_suffix('/')).unwrap_or(patron);
    ruta_relativa_valida(ruta) && !es_ruta_protegida(ruta) && !crate::contratos::es_reservado(ruta)
}

/// Resuelve una ruta relativa dentro de `raiz` sin seguir enlaces (permite leer rutas protegidas ya rastreadas).
pub fn ruta_sin_enlaces(raiz: &std::path::Path, relativa: &str) -> Result<std::path::PathBuf, String> {
    if !ruta_relativa_valida(relativa) {
        return Err(format!("CANDIDATE_PATH_INVALID: {relativa}"));
    }
    let mut actual = raiz.to_path_buf();
    for parte in std::iter::once("").chain(relativa.split('/')) {
        if !parte.is_empty() { actual.push(parte); }
        match std::fs::symlink_metadata(&actual) {
            Ok(meta) if meta.file_type().is_symlink() => return Err(format!("CANDIDATE_PATH_SYMLINK: {relativa}")),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("CANDIDATE_PATH_IO: {relativa}: {e}")),
            _ => {}
        }
    }
    Ok(actual)
}

/// Resuelve una ruta concreta sin seguir enlaces ni permitir rutas protegidas, incluidos destinos aún no creados.
pub fn ruta_segura(raiz: &std::path::Path, relativa: &str) -> Result<std::path::PathBuf, String> {
    if es_ruta_protegida(relativa) {
        return Err(format!("CANDIDATE_PATH_INVALID: {relativa}"));
    }
    ruta_sin_enlaces(raiz, relativa)
}

/// Comprueba si `ruta` coincide con un patrón de `write_scope`.
pub fn coincide_alcance(ruta: &str, patron: &str) -> bool {
    if !crate::dependencias_stack::instalacion_en_fase() && crate::dependencias_stack::es_dependencia(ruta) { return false; }
    let r = ruta;
    let p = patron;
    if crate::contratos::es_reservado(r) || !ruta_relativa_valida(r) || es_ruta_protegida(r) || !patron_valido(p) {
        return false;
    }
    if p == "**" { return true; }
    if let Some(prefijo) = p.strip_suffix("/**") {
        r == prefijo || r.starts_with(&format!("{prefijo}/"))
    } else if p.ends_with('/') {
        r.starts_with(p)
    } else if let Some(prefijo) = p.strip_suffix("/*") {
        if let Some(resto) = r.strip_prefix(&format!("{prefijo}/")) {
            !resto.contains('/')
        } else {
            false
        }
    } else {
        r == p || r.starts_with(&format!("{p}/"))
    }
}

/// Indica si `ruta` está cubierta por alguno de los patrones autorizados (exactos, `dir/*` o `dir/**`).
pub fn ruta_autorizada(ruta: &str, autorizados: &[String]) -> bool {
    autorizados.iter().any(|p| coincide_alcance(ruta, p))
}

/// Audita una lista de archivos modificados contra `write_scope` permitido.
/// Bloquea rutas protegidas, escapes (`..`), rutas absolutas y archivos fuera de alcance.
pub fn auditar_alcance(archivos_modificados: &[String], write_scope: &[String]) -> ResultadoAuditoriaAlcance {
    let mut violations = Vec::new();

    for archivo in archivos_modificados {
        let norm = archivo.as_str();
        if !crate::dependencias_stack::instalacion_en_fase() && crate::dependencias_stack::es_dependencia(norm) { continue; }
        if ruta_relativa_valida(norm) && crate::contratos::es_reservado(norm) { continue; }
        if !ruta_relativa_valida(norm) {
            violations.push(ViolacionAlcance {
                path: archivo.clone(),
                reason: "PATH_ESCAPE".into(),
            });
            continue;
        }
        if es_ruta_protegida(&norm) {
            violations.push(ViolacionAlcance {
                path: archivo.clone(),
                reason: "PROTECTED_PATH".into(),
            });
            continue;
        }
        let permitido = write_scope.iter().any(|p| coincide_alcance(&norm, p));
        if !permitido {
            violations.push(ViolacionAlcance {
                path: archivo.clone(),
                reason: "OUT_OF_SCOPE".into(),
            });
        }
    }

    ResultadoAuditoriaAlcance {
        ok: violations.is_empty(),
        violations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_el_proyecto_incluye_raiz_pero_nunca_secretos_git_ni_escapes() {
        let scope = vec!["**".into()];
        for ruta in ["index.html", "assets/icon.svg", ".github/workflows/check.yml", "src/app.ts"] {
            assert!(ruta_autorizada(ruta, &scope), "{ruta}");
            assert!(auditar_alcance(&[ruta.into()], &scope).ok);
        }
        for ruta in [".git", ".git/config", "lib/.git/hooks/pre-commit", ".env", ".env.local", ".envrc", "src/.env.prod", "llave.pem", "cert.key", ".ssh/id_rsa", "id_ed25519", "../escape", "./../escape", "/etc/passwd", "C:/escape", "C:\\escape", "src/../fuera", "./index.html", "", "src//x", ".git./config", "src/.git /config", "NUL", "con.txt", "COM1"] {
            assert!(!ruta_autorizada(ruta, &scope), "{ruta}");
            assert!(!auditar_alcance(&[ruta.into()], &scope).ok, "{ruta}");
        }
        if !crate::dependencias_stack::instalacion_en_fase() {
            for p in ["package.json", "bun.lock", "Cargo.toml"] { assert!(!ruta_autorizada(p, &scope)); assert!(auditar_alcance(&[p.into()], &scope).ok); }
        }
        for patron in ["*", "***", "**/src", "/**", "../**", "C:/**", ".git/**", ".env/**", "src//**", "src///"] { assert!(!patron_valido(patron), "{patron}"); }
    }

    #[cfg(unix)]
    #[test]
    fn rechaza_enlaces_intermedios_finales_y_colgantes() {
        let root = std::env::temp_dir().join(format!("scope-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        for (nombre, destino) in [("enlace", "/tmp"), ("colgante", "/no/existe/fiber")] {
            std::os::unix::fs::symlink(destino, root.join(nombre)).unwrap();
            for ruta in [nombre.to_owned(), format!("{nombre}/nuevo.html")] {
                assert!(ruta_autorizada(&ruta, &["**".into()]));
                assert!(ruta_segura(&root, &ruta).is_err());
            }
        }
        assert!(ruta_segura(&root, "nuevo/index.html").is_ok());
        assert!(ruta_segura(&root, "../fuera").is_err());
        assert!(ruta_segura(&root, "AGENTS.md").unwrap_err().contains("CANDIDATE_PATH_INVALID"));
        assert!(ruta_sin_enlaces(&root, "AGENTS.md").is_ok());
        assert!(ruta_sin_enlaces(&root, "../fuera").is_err());
        assert!(ruta_sin_enlaces(&root, "enlace").is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn permite_archivos_exactos_y_glob_doble_asterisco() {
        let scope = vec!["src/a.js".into(), "tests/**".into()];
        let modifs = vec!["src/a.js".into(), "tests/sub/a.test.js".into()];
        let res = auditar_alcance(&modifs, &scope);
        assert!(res.ok);
        assert!(res.violations.is_empty());
    }

    #[test]
    fn bloquea_fuera_de_alcance_protegidos_y_escapes() {
        let scope = vec!["src/a.js".into()];
        let modifs = vec![
            "src/b.js".into(),
            ".git/config".into(),
            "../afuera.js".into(),
        ];
        let res = auditar_alcance(&modifs, &scope);
        assert!(!res.ok);
        assert_eq!(res.violations.len(), 3);
        assert_eq!(res.violations[0].reason, "OUT_OF_SCOPE");
        assert_eq!(res.violations[1].reason, "PROTECTED_PATH");
        assert_eq!(res.violations[2].reason, "PATH_ESCAPE");
    }

    #[test]
    fn bloquea_glob_nivel_unico_en_subdirectorios() {
        let scope = vec!["src/*".into()];
        assert!(auditar_alcance(&["src/ok.js".into()], &scope).ok);
        assert!(!auditar_alcance(&["src/sub/no.js".into()], &scope).ok);
    }

    #[test]
    fn coincide_directorios_y_rechaza_rutas_que_escapan() {
        assert!(coincide_alcance("src/a.js", "src"));
        assert!(coincide_alcance("src/a.js", "src/"));
        assert!(coincide_alcance("src/a.js", "src/**"));
        assert!(coincide_alcance("src/nested/a.js", "src/**"));
        assert!(!coincide_alcance("src/../secrets", "src"));
        assert!(!coincide_alcance("/src/a.js", "src/**"));
    }
}
