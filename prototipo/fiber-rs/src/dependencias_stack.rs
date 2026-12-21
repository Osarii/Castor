//! Política única de las dependencias que pertenecen a Quimera y de los residuos de pruebas.
pub use instalador_rs::{Dependencia, validar_dependencias};

/// Compatibilidad obsoleta: las instalaciones dentro de una fase se retirarán.
pub fn instalacion_en_fase() -> bool {
    std::env::var("QUIMERA_INSTALACION_EN_FASE").as_deref() == Ok("1")
}

pub fn es_dependencia(ruta: &str) -> bool {
    matches!(ruta.rsplit('/').next().unwrap_or(ruta),
        "package.json" | "bun.lock" | "bun.lockb" | "package-lock.json" | "npm-shrinkwrap.json"
        | "pnpm-lock.yaml" | "yarn.lock" | "Cargo.toml" | "Cargo.lock" | "requirements.txt"
        | "pyproject.toml" | "poetry.lock" | "uv.lock" | "go.mod" | "go.sum" | "pubspec.yaml"
        | "pubspec.lock" | "composer.json" | "composer.lock" | "Gemfile" | "Gemfile.lock")
}

pub use instalador_rs::CACHES_PRUEBAS;

pub fn es_cache(ruta: &str) -> bool {
    ruta.split('/').any(|p| CACHES_PRUEBAS.contains(&p))
}

pub const CONSIGNA: &str = "Las dependencias ya están instaladas. No instales paquetes ni edites package.json, Cargo.toml ni lockfiles. Si te falta una librería, termina la fase con `NECESITA_DEPENDENCIA: <paquete>`.";

pub fn solicitud(texto: &str) -> Option<&str> {
    texto.lines().find_map(|l| l.trim().strip_prefix("NECESITA_DEPENDENCIA:").map(str::trim))
}

/// Copia el árbol ya instalado; no ejecuta gestores ni comparte escritura con el proyecto.
pub fn reutilizar_modulos(origen: &std::path::Path, destino: &std::path::Path) -> Result<(), String> {
    use crate::safe_git::git_seguro;
    let rutas = git_seguro(origen, &["ls-files", "--cached", "--others", "--exclude-standard", "-z"])?;
    let mut dirs = std::collections::BTreeSet::from([String::new()]);
    for ruta in rutas.split_terminator('\0').filter(|r| r.ends_with("package.json")) {
        if let Some((dir, _)) = ruta.rsplit_once('/') { dirs.insert(dir.to_owned()); }
    }
    for dir in dirs {
        let relativa = if dir.is_empty() { "node_modules".to_owned() } else { format!("{dir}/node_modules") };
        let fuente = crate::scope_audit::ruta_sin_enlaces(origen, &relativa)?;
        if !fuente.is_dir() { continue; }
        let copia = crate::scope_audit::ruta_sin_enlaces(destino, &relativa)?;
        std::fs::create_dir_all(&copia).map_err(|e| e.to_string())?;
        let salida = std::process::Command::new("cp").args(["-R", "-P"]).arg(fuente.join(".")).arg(&copia).output().map_err(|e| e.to_string())?;
        if !salida.status.success() { return Err("No se pudieron copiar las dependencias ya instaladas a la fase.".into()); }
    }
    Ok(())
}

pub fn reutilizar_modulos_principal(repo: &std::path::Path) -> Result<(), String> {
    let common = crate::safe_git::git_seguro(repo, &["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
    let principal = std::path::Path::new(&common).parent().ok_or("Falta la raíz del proyecto")?;
    if principal != repo { reutilizar_modulos(principal, repo)?; }
    Ok(())
}

#[cfg(test)]
pub(crate) fn probar_compatibilidad() -> bool {
    if instalacion_en_fase() { return false; }
    // Cada prueba heredada corre en otro proceso: no se muta el entorno de pruebas concurrentes.
    let hilo = std::thread::current();
    let nombre = hilo.name().expect("nombre de prueba");
    let salida = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", nombre, "--nocapture"]).env("QUIMERA_INSTALACION_EN_FASE", "1").output().unwrap();
    assert!(salida.status.success(), "{}\n{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr));
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ningun_manifiesto_ni_lock_entra_en_el_alcance_del_agente() {
        if instalacion_en_fase() { return; }
        for ruta in ["package.json", "apps/web/package.json", "bun.lock", "bun.lockb", "package-lock.json", "pnpm-lock.yaml", "yarn.lock"] {
            assert!(!crate::scope_audit::ruta_autorizada(ruta, &["**".into(), ruta.into()]));
            assert!(crate::scope_audit::auditar_alcance(&[ruta.into()], &["src/**".into()]).ok);
        }
    }

    #[test]
    fn caches_comparten_una_lista_y_no_ocultan_codigo_con_nombre_parecido() {
        for cache in CACHES_PRUEBAS { assert!(es_cache(&format!("apps/web/{cache}/resultado"))); }
        assert!(!es_cache("src/coverage.ts"));
        assert!(!es_cache("src/.next-generation.ts"));
    }

    #[test]
    fn solicitud_excepcional_conserva_el_paquete_para_validarlo_en_quimera() {
        assert_eq!(solicitud("Resumen\nNECESITA_DEPENDENCIA: zod\n"), Some("zod"));
        assert_eq!(solicitud("NECESITA_DEPENDENCIA: git+https://invalido"), Some("git+https://invalido"));
        assert_eq!(solicitud("No falta ninguna biblioteca"), None);
    }
}
