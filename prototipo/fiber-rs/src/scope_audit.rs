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

fn normalizar_ruta(ruta: &str) -> String {
    ruta.trim()
        .replace('\\', "/")
        .trim_start_matches("./")
        .to_string()
}

/// Comprueba si `ruta` coincide con un patrón de `write_scope`.
pub fn coincide_alcance(ruta: &str, patron: &str) -> bool {
    let r = normalizar_ruta(ruta);
    let p = normalizar_ruta(patron);
    if r.is_empty() || r.starts_with('/') || r.split('/').any(|s| s == "..") {
        return false;
    }
    if let Some(prefijo) = p.strip_suffix("/**") {
        r == prefijo || r.starts_with(&format!("{prefijo}/"))
    } else if p.ends_with('/') {
        r.starts_with(&p)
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
        let norm = normalizar_ruta(archivo);
        if norm.is_empty() || norm.starts_with('/') || norm.split('/').any(|s| s == "..") {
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
