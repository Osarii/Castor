use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ContextoProyecto {
    pub repo: String,
    pub base_commit: String,
    pub archivos_codigo: Vec<String>,
    pub archivos_pruebas: Vec<String>,
    pub comando_pruebas: Option<String>,
}

pub fn detectar_contexto(repo: &Path) -> Result<ContextoProyecto, String> {
    let repo = repo.canonicalize().map_err(|e| format!("No se pudo resolver la ruta del repositorio: {e}"))?;
    let base_commit = crate::safe_git::head_sha(&repo).map_err(|e| format!("El directorio no es un repositorio Git válido o no tiene commits: {e}"))?;
    let raices_codigo: Vec<PathBuf> = ["src", "app", "lib"].into_iter().map(|d| repo.join(d)).filter(|p| p.is_dir()).collect();
    let mut rutas = Vec::new();
    recolectar(&repo, &repo, &mut rutas)?;
    rutas.sort();
    let archivos_pruebas: Vec<_> = rutas.iter().filter(|r| es_prueba(r)).cloned().collect();
    let archivos_codigo = rutas.iter().filter(|r| es_codigo(r) && (raices_codigo.is_empty() || raices_codigo.iter().any(|base| base.strip_prefix(&repo).ok().is_some_and(|p| r.starts_with(&format!("{}/", p.to_string_lossy())))))).take(200).cloned().collect();
    let comando_pruebas = comando_pruebas(&repo);
    Ok(ContextoProyecto { repo: repo.to_string_lossy().into_owned(), base_commit, archivos_codigo, archivos_pruebas, comando_pruebas })
}

fn recolectar(repo: &Path, dir: &Path, rutas: &mut Vec<String>) -> Result<(), String> {
    for entrada in fs::read_dir(dir).map_err(|e| format!("No se pudo leer {}: {e}", dir.display()))? {
        let entrada = entrada.map_err(|e| format!("No se pudo leer una entrada: {e}"))?;
        let ruta = entrada.path();
        let nombre = entrada.file_name();
        if ruta.is_dir() && (nombre.to_string_lossy().starts_with('.') || matches!(nombre.to_str(), Some("node_modules" | "target" | "dist" | "build" | "bin"))) { continue; }
        if ruta.is_dir() { recolectar(repo, &ruta, rutas)?; }
        else if ruta.is_file() && es_texto(&ruta) {
            if let Ok(rel) = ruta.strip_prefix(repo) { rutas.push(rel.to_string_lossy().replace('\\', "/")); }
        }
    }
    Ok(())
}

fn es_texto(path: &Path) -> bool {
    fs::read(path).map(|b| !b.contains(&0) && std::str::from_utf8(&b).is_ok()).unwrap_or(false)
}

fn es_prueba(ruta: &str) -> bool {
    let lower = ruta.to_ascii_lowercase();
    lower.split('/').any(|p| matches!(p, "tests" | "test" | "__tests__")) || lower.split('/').next_back().is_some_and(|n| n.contains(".test.") || n.contains(".spec."))
}

fn es_codigo(ruta: &str) -> bool {
    let lower = ruta.to_ascii_lowercase();
    let ext = Path::new(ruta).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    matches!(ext.as_str(), "rs" | "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "py" | "go" | "java" | "kt" | "swift" | "c" | "h" | "cc" | "cpp" | "hpp" | "cs" | "php" | "rb" | "vue" | "svelte") && (lower.starts_with("src/") || lower.starts_with("app/") || lower.starts_with("lib/") || !lower.contains('/'))
}

fn comando_pruebas(repo: &Path) -> Option<String> {
    // Prioridad: Bun, pytest, unittest, Cargo, Make, Go.
    if let Ok(pkg) = fs::read_to_string(repo.join("package.json")) {
        if serde_json::from_str::<serde_json::Value>(&pkg).ok().and_then(|v| v.pointer("/scripts/test").and_then(|v| v.as_str()).map(str::to_owned)).is_some() {
            return Some(if repo.join("bun.lock").exists() || repo.join("bun.lockb").exists() { "bun run test" } else { "npm test" }.into());
        }
    }
    if repo.join("pytest.ini").is_file() || repo.join("pyproject.toml").is_file() || repo.join("conftest.py").is_file() {
        return Some("python3 -m pytest -q".into());
    }
    if repo.join("tests").is_dir() && repo.join("tests").join("__init__.py").is_file() {
        return Some("python3 -m unittest discover -s tests -t .".into());
    }
    if repo.join("tests").is_dir() && fs::read_dir(repo.join("tests")).ok().is_some_and(|it| it.flatten().any(|e| e.path().extension().is_some_and(|x| x == "py"))) {
        return Some("python3 -m unittest discover -s tests".into());
    }
    if repo.join("Cargo.toml").is_file() { return Some("cargo test".into()); }
    if repo.join("Makefile").is_file() && fs::read_to_string(repo.join("Makefile")).is_ok_and(|s| s.lines().any(|l| l.trim() == "test:")) { return Some("make test".into()); }
    if repo.join("go.mod").is_file() { return Some("go test ./...".into()); }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safe_git;

    fn repo() -> PathBuf {
        let p = std::env::temp_dir().join(format!("fiber-context-{}", uuid::Uuid::new_v4()));
        safe_git::inicializar_repo_desechable(&p).unwrap();
        p
    }

    #[test]
    fn detecta_archivos_pruebas_comando_y_head() {
        let p = repo();
        fs::create_dir_all(p.join("src")).unwrap();
        fs::create_dir_all(p.join("tests")).unwrap();
        fs::write(p.join("src/main.rs"), "fn main() {}\n").unwrap();
        fs::write(p.join("tests/a.rs"), "#[test] fn it_works() {}\n").unwrap();
        fs::write(p.join("src/logo.png"), [0, 1, 2]).unwrap();
        fs::write(p.join("Cargo.toml"), "[package]\nname='x'\n").unwrap();
        let c = detectar_contexto(&p).unwrap();
        assert_eq!(c.repo, p.canonicalize().unwrap().to_string_lossy());
        assert!(c.base_commit.len() == 40);
        assert_eq!(c.archivos_codigo, vec!["src/main.rs"]);
        assert_eq!(c.archivos_pruebas, vec!["tests/a.rs"]);
        assert_eq!(c.comando_pruebas.as_deref(), Some("cargo test"));
        fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn exige_repositorio_con_commit() {
        let p = std::env::temp_dir().join(format!("fiber-context-nogit-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&p).unwrap();
        assert!(detectar_contexto(&p).unwrap_err().contains("Git válido o no tiene commits"));
        fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn detecta_frameworks_python_e_prioridade_sem_executar() {
        let p = repo();
        fs::create_dir_all(p.join("tests")).unwrap();
        fs::write(p.join("tests/test_x.py"), "").unwrap();
        assert_eq!(comando_pruebas(&p), Some("python3 -m unittest discover -s tests".into()));
        fs::write(p.join("pytest.ini"), "").unwrap();
        assert_eq!(comando_pruebas(&p), Some("python3 -m pytest -q".into()));
        fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn bun_test_usa_runner_bun_y_sin_inventar_comando() {
        let p = repo();
        fs::write(p.join("package.json"), r#"{"scripts":{"test":"jest"}}"#).unwrap();
        fs::write(p.join("bun.lock"), "").unwrap();
        assert_eq!(comando_pruebas(&p), Some("bun run test".into()));
        fs::remove_file(p.join("package.json")).unwrap();
        fs::remove_file(p.join("bun.lock")).unwrap();
        assert_eq!(comando_pruebas(&p), None);
        fs::remove_dir_all(p).unwrap();
    }
}
