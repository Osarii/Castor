//! El planificador propone archivos; el alcance admite todo el proyecto de forma explícita.
use std::{fs, path::Path};

pub fn validar_plan(plan: &fiber_rs::objetivos::NuevoObjetivo) -> Result<(), String> {
    plan.validar()?;
    for variante in plan.tareas.iter().flat_map(|t| &t.variantes) {
        let m: fiber_rs::mission::ManifiestoMision = serde_json::from_value(variante.manifiesto.clone()).map_err(|e| e.to_string())?;
        validar_comando(m.project.test_command.as_deref().unwrap_or(""))?;
        for ruta in m.authorized_files.iter().chain(m.assignments.iter().flat_map(|a| &a.write_scope)) {
            if ruta == "**" { continue; }
            if !fiber_rs::scope_audit::patron_valido(ruta) { return Err(format!("Alcance inválido: {ruta}")); }
            if let Some(prefijo) = ruta.strip_suffix("/**").or_else(|| ruta.strip_suffix("/*")) {
                fiber_rs::scope_audit::ruta_segura(Path::new(&m.project.repo), prefijo)?;
            } else { validar(&m.project.repo, ruta)?; }
        }
    }
    Ok(())
}

pub fn validar_comando(comando: &str) -> Result<(), String> {
    if comando.trim().is_empty() || comando.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').any(|p| matches!(p, "node" | "npm" | "npx" | "yarn" | "pnpm")) {
        return Err("¿Cómo verificas este proyecto con Bun, Cargo u otra herramienta sin Node? Puedes indicarlo en Avanzado.".into());
    }
    Ok(())
}

pub fn validar(repo: &str, ruta: &str) -> Result<(), String> {
    if ruta.is_empty() || ruta.trim() != ruta || ruta.contains(['\\', ':', '*', '?', '[', ']', '{', '}', '\0'])
        || ruta.chars().any(char::is_control)
        || ruta.split('/').any(|p| p.is_empty() || p == "." || p == ".." || p.eq_ignore_ascii_case(".git"))
        || fiber_rs::contracts::es_ruta_protegida(ruta) {
        return Err(format!("El plan necesita una ruta exacta dentro del proyecto: {ruta}"));
    }
    let mut actual = Path::new(repo).to_path_buf();
    for parte in ruta.split('/') {
        actual.push(parte);
        match fs::symlink_metadata(&actual) {
            Ok(m) if m.file_type().is_symlink() => return Err(format!("El plan no puede autorizar enlaces: {ruta}")),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("No pude revisar {ruta}: {e}")),
            _ => {}
        }
    }
    if actual.is_dir() { return Err(format!("Indica un archivo, no una carpeta: {ruta}")); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exige_archivos_exactos_sin_normalizar_entradas_peligrosas() {
        for ruta in ["", "/tmp/secreto", "../x", "src/./x", "src/", "src/*.rs", "src/a?.rs", "C:/x", "src\\x", ".git/config", " src/a.rs"] {
            assert!(validar("/tmp", ruta).is_err(), "{ruta}");
        }
        assert!(validar("/tmp", "src/nuevo.rs").is_ok());
    }
    #[test]
    fn no_propone_node_ni_comandos_vacios() {
        for comando in ["", "node --test", "npm test", "bun run test && npx jest"] { assert!(validar_comando(comando).is_err()); }
        for comando in ["bun test", "bun --bun run test", "cargo test --offline"] { assert!(validar_comando(comando).is_ok()); }
    }
    #[cfg(unix)]
    #[test]
    fn rechaza_enlace_y_directorio_aun_si_el_archivo_no_existe() {
        let root = std::env::temp_dir().join(format!("alcance-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        std::os::unix::fs::symlink("/tmp", root.join("escape")).unwrap();
        assert!(validar(root.to_str().unwrap(), "escape/nuevo.rs").is_err());
        assert!(validar(root.to_str().unwrap(), "escape").is_err());
        fs::create_dir(root.join("src")).unwrap();
        assert!(validar(root.to_str().unwrap(), "src").is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
