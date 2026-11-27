//! Completa los manifiestos de un objetivo nuevo con datos que se pueden deducir del repositorio,
//! para que el usuario no tenga que escribirlos: la base se fija al SHA real y el comando de
//! pruebas se detecta por los archivos del proyecto. Nunca inventa valores: si no puede deducir
//! algo, devuelve un error que dice qué falta.

use std::path::Path;

use serde_json::Value;

use crate::safe_git::{es_sha_git, git_seguro};

/// Recorre `tareas[*].variantes[*].manifiesto.project` y completa `base_commit` y `test_command`.
pub fn completar_objetivo(datos: &mut Value) -> Result<(), String> {
    let Some(tareas) = datos.get_mut("tareas").and_then(Value::as_array_mut) else { return Ok(()) };
    for tarea in tareas {
        let Some(variantes) = tarea.get_mut("variantes").and_then(Value::as_array_mut) else { continue };
        for v in variantes {
            if let Some(proyecto) = v.pointer_mut("/manifiesto/project") {
                completar_proyecto(proyecto)?;
            }
        }
    }
    Ok(())
}

fn completar_proyecto(p: &mut Value) -> Result<(), String> {
    let repo = p.get("repo").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if repo.is_empty() {
        return Ok(()); // validar_manifiesto/ejecución informan de la falta de repositorio.
    }
    let ruta = Path::new(&repo);
    let base = p.get("base_commit").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if !es_sha_git(&base) {
        let referencia = if base.is_empty() { "HEAD".to_string() } else { base };
        if referencia.starts_with('-') {
            return Err(format!("BASE_INVALIDA: '{referencia}'"));
        }
        let sha = git_seguro(ruta, &["rev-parse", "--verify", &format!("{referencia}^{{commit}}")])
            .map_err(|e| format!("No se pudo leer '{referencia}' en {repo}. ¿Es un repositorio Git con al menos un commit? ({e})"))?;
        p["base_commit"] = Value::String(sha.trim().to_string());
    }
    let sin_comando = p.get("test_command").and_then(Value::as_str).is_none_or(|c| c.trim().is_empty());
    if sin_comando {
        if let Some(comando) = detectar_comando_pruebas(ruta) {
            p["test_command"] = Value::String(comando);
        }
    }
    Ok(())
}

/// Último recurso para sitios sin pruebas: un repositorio con páginas HTML, o todavía sin código.
/// Solo comprueba que quede al menos una página; el auditor y la persona revisan el resto.
pub fn comando_pagina_estatica(repo: &Path) -> Option<String> {
    let entradas: Vec<_> = std::fs::read_dir(repo).ok()?.flatten().map(|e| e.path()).collect();
    let es_html = |p: &Path| p.extension().is_some_and(|x| x == "html");
    let tiene_html = entradas.iter().any(|p| es_html(p))
        || std::fs::read_dir(repo.join("src")).is_ok_and(|d| d.flatten().any(|e| es_html(&e.path())));
    let sin_codigo = entradas.iter().all(|p| p.file_name().and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with('.') || n.eq_ignore_ascii_case("README.md") || n == "LICENSE"));
    if !tiene_html && !sin_codigo { return None; }
    Some(if cfg!(windows) { "dir /s /b *.html >nul".into() } else { "find . -name '*.html' -not -path './.git/*' | grep -q .".into() })
}

/// Deduce el comando de pruebas por los archivos de la raíz del repositorio.
pub fn detectar_comando_pruebas(repo: &Path) -> Option<String> {
    let hay = |f: &str| repo.join(f).exists();
    // Prioridad: Bun, pytest, unittest, Cargo, Make y Go.
    if hay("package.json") {
        let tiene_script = std::fs::read_to_string(repo.join("package.json")).ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|j| j.pointer("/scripts/test").and_then(Value::as_str).map(str::to_string))
            .is_some_and(|s| !s.trim().is_empty());
        let bun = hay("bun.lock") || hay("bun.lockb");
        return Some(match (bun, tiene_script) {
            (true, true) => "bun run test",
            (true, false) => "bun test",
            (false, true) if hay("pnpm-lock.yaml") => "pnpm test",
            (false, true) if hay("yarn.lock") => "yarn test",
            (false, true) => "npm test",
            (false, false) => return None,
        }.into());
    }
    if hay("pytest.ini") || hay("pyproject.toml") || hay("conftest.py") { return Some("python3 -m pytest -q".into()); }
    if hay("tests/__init__.py") { return Some("python3 -m unittest discover -s tests -t .".into()); }
    if repo.join("tests").is_dir() && std::fs::read_dir(repo.join("tests")).ok().is_some_and(|it| it.flatten().any(|e| e.path().extension().is_some_and(|x| x == "py"))) { return Some("python3 -m unittest discover -s tests".into()); }
    if hay("Cargo.toml") { return Some("cargo test".into()); }
    if hay("Makefile") && std::fs::read_to_string(repo.join("Makefile")).is_ok_and(|s| s.lines().any(|l| l.trim() == "test:")) { return Some("make test".into()); }
    if hay("go.mod") { return Some("go test ./...".into()); }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn repo_temporal() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("fiber-completar-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&d).unwrap();
        let git = |args: &[&str]| assert!(std::process::Command::new("git").args(args).current_dir(&d).output().unwrap().status.success());
        git(&["init", "-q", "-b", "main"]);
        git(&["-c", "user.email=a@b.c", "-c", "user.name=t", "commit", "-q", "--allow-empty", "-m", "inicio"]);
        d
    }

    #[test]
    fn fija_head_al_sha_y_detecta_cargo() {
        let d = repo_temporal();
        std::fs::write(d.join("Cargo.toml"), "[package]").unwrap();
        let mut datos = json!({ "tareas": [{ "variantes": [{ "manifiesto": { "project": { "repo": d.to_str().unwrap(), "base_commit": "main" } } }] }] });
        completar_objetivo(&mut datos).unwrap();
        let p = &datos["tareas"][0]["variantes"][0]["manifiesto"]["project"];
        assert!(es_sha_git(p["base_commit"].as_str().unwrap()));
        assert_eq!(p["test_command"], "cargo test");
    }

    #[test]
    fn respeta_comando_dado_y_no_inventa_pruebas() {
        let d = repo_temporal();
        let mut con = json!({ "tareas": [{ "variantes": [{ "manifiesto": { "project": { "repo": d.to_str().unwrap(), "base_commit": "", "test_command": "make check" } } }] }] });
        completar_objetivo(&mut con).unwrap();
        assert_eq!(con["tareas"][0]["variantes"][0]["manifiesto"]["project"]["test_command"], "make check");
        let mut sin = json!({ "tareas": [{ "variantes": [{ "manifiesto": { "project": { "repo": d.to_str().unwrap(), "base_commit": "HEAD" } } }] }] });
        completar_objetivo(&mut sin).unwrap();
        assert!(sin["tareas"][0]["variantes"][0]["manifiesto"]["project"].get("test_command").is_none());
    }

    #[test]
    fn bun_con_y_sin_script() {
        let d = repo_temporal();
        std::fs::write(d.join("bun.lock"), "").unwrap();
        std::fs::write(d.join("package.json"), "{}").unwrap();
        assert_eq!(detectar_comando_pruebas(&d).as_deref(), Some("bun test"));
        std::fs::write(d.join("package.json"), r#"{"scripts":{"test":"vitest"}}"#).unwrap();
        assert_eq!(detectar_comando_pruebas(&d).as_deref(), Some("bun run test"));
    }

    #[test]
    fn pagina_estatica_solo_para_web_o_repositorio_vacio() {
        let d = std::env::temp_dir().join(format!("quimera-estatica-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("README.md"), "x").unwrap();
        assert!(super::comando_pagina_estatica(&d).is_some());
        std::fs::write(d.join("app.rb"), "x").unwrap();
        assert!(super::comando_pagina_estatica(&d).is_none());
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::write(d.join("src/index.html"), "x").unwrap();
        assert!(super::comando_pagina_estatica(&d).is_some());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
