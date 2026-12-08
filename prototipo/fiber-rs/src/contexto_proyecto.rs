#[path = "contexto_preparacion.rs"]
mod preparacion;
pub use preparacion::preparar;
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
    let toplevel = crate::safe_git::git_seguro(&repo, &["rev-parse", "--show-toplevel"])?;
    if Path::new(&toplevel).canonicalize().ok().as_ref() != Some(&repo) {
        return Err("Selecciona la carpeta raíz del proyecto, no una subcarpeta de otro repositorio.".into());
    }
    let base_commit = crate::safe_git::head_sha(&repo).map_err(|e| format!("El directorio no es un repositorio Git válido o no tiene commits: {e}"))?;
    let raices_codigo: Vec<PathBuf> = ["src", "app", "lib"].into_iter().map(|d| repo.join(d)).filter(|p| p.is_dir()).collect();
    let mut rutas = Vec::new();
    recolectar(&repo, &repo, &mut rutas, &mut 5000)?;
    rutas.sort();
    let archivos_pruebas: Vec<_> = rutas.iter().filter(|r| es_prueba(r)).cloned().collect();
    let archivos_codigo = rutas.iter().filter(|r| es_codigo(r) && (raices_codigo.is_empty() || raices_codigo.iter().any(|base| base.strip_prefix(&repo).ok().is_some_and(|p| r.starts_with(&format!("{}/", p.to_string_lossy())))))).take(200).cloned().collect();
    let comando_pruebas = comando_pruebas(&repo).or_else(|| {
        archivos_pruebas.iter().any(|p| p.ends_with(".test.ts") || p.ends_with(".test.js")).then(|| "bun test".into())
    });
    Ok(ContextoProyecto { repo: repo.to_string_lossy().into_owned(), base_commit, archivos_codigo, archivos_pruebas, comando_pruebas })
}

fn recolectar(repo: &Path, dir: &Path, rutas: &mut Vec<String>, restantes: &mut usize) -> Result<(), String> {
    // shortcut: inventario parcial acotado; usar un índice Git si se necesitan repositorios mayores.
    if rutas.len() >= 500 || *restantes == 0 || dir.components().count() > repo.components().count() + 12 { return Ok(()); }
    for entrada in fs::read_dir(dir).map_err(|e| format!("No se pudo leer {}: {e}", dir.display()))? {
        let entrada = entrada.map_err(|e| format!("No se pudo leer una entrada: {e}"))?;
        if rutas.len() >= 500 || *restantes == 0 { break; }
        *restantes -= 1;
        let tipo = entrada.file_type().map_err(|e| e.to_string())?;
        if tipo.is_symlink() { continue; }
        let ruta = entrada.path();
        let nombre = entrada.file_name();
        if tipo.is_dir() && (nombre.to_string_lossy().starts_with('.') || matches!(nombre.to_str(), Some("node_modules" | "target" | "dist" | "build" | "bin"))) { continue; }
        if tipo.is_dir() { recolectar(repo, &ruta, rutas, restantes)?; }
        else if tipo.is_file() && (es_codigo(&ruta.file_name().unwrap_or_default().to_string_lossy()) || es_prueba(&ruta.to_string_lossy())) && es_texto(&ruta) {
            if let Ok(rel) = ruta.strip_prefix(repo) { rutas.push(rel.to_string_lossy().replace('\\', "/")); }
        }
    }
    Ok(())
}

fn es_texto(path: &Path) -> bool {
    use std::io::Read;
    const MUESTRA: usize = 8 * 1024;
    if !fs::metadata(path).is_ok_and(|m| m.len() <= 1_048_576) { return false; }
    let Ok(archivo) = fs::File::open(path) else { return false; };
    let mut muestra = Vec::with_capacity(MUESTRA);
    if archivo.take(MUESTRA as u64).read_to_end(&mut muestra).is_err() { return false; }
    if muestra.contains(&0) { return false; }
    match std::str::from_utf8(&muestra) {
        Ok(_) => true,
        // Un corte en 8 KiB puede partir un carácter UTF-8 multibyte al final.
        Err(e) => e.error_len().is_none(),
    }
}

fn es_prueba(ruta: &str) -> bool {
    let lower = ruta.to_ascii_lowercase();
    lower.split('/').any(|p| matches!(p, "pruebas" | "tests" | "test" | "__tests__")) || lower.split('/').next_back().is_some_and(|n| n.contains(".test.") || n.contains(".spec.") || n.ends_with("_test.go"))
}

fn es_codigo(ruta: &str) -> bool {
    let lower = ruta.to_ascii_lowercase();
    let ext = Path::new(ruta).extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    matches!(ext.as_str(), "rs" | "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "py" | "go" | "java" | "kt" | "swift" | "c" | "h" | "cc" | "cpp" | "hpp" | "cs" | "php" | "rb" | "vue" | "svelte") && (lower.starts_with("src/") || lower.starts_with("app/") || lower.starts_with("lib/") || !lower.contains('/'))
}

pub fn comando_pruebas(repo: &Path) -> Option<String> {
    // Solo detectar: nunca ejecutar pruebas durante la preparación.
    if let Ok(pkg) = fs::read_to_string(repo.join("package.json")) {
        let script = serde_json::from_str::<serde_json::Value>(&pkg)
            .ok()
            .and_then(|v| v.pointer("/scripts/test").and_then(|v| v.as_str()).map(str::to_owned));
        match script.as_deref().map(str::trim) {
            Some(test) if !test.is_empty() => {
                if let Ok(argv) = crate::trusted_runner::validar_comando_node_test(test) {
                    return Some(argv.join(" "));
                }
                if !test.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').any(|p| matches!(p, "node" | "npm" | "npx" | "yarn" | "pnpm")) {
                    return Some("bun --bun run test".into());
                }
            }
            _ if repo.join("bun.lock").is_file() || repo.join("bun.lockb").is_file() => {
                return Some("bun test".into());
            }
            _ => {}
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
    if repo.join("Cargo.toml").is_file() { return Some("cargo test --offline".into()); }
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
        assert_eq!(c.comando_pruebas.as_deref(), Some("cargo test --offline"));
        fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn exige_repositorio_con_commit() {
        let p = std::env::temp_dir().join(format!("fiber-context-nogit-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&p).unwrap();
        assert!(detectar_contexto(&p).is_err());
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
        assert_eq!(comando_pruebas(&p), Some("bun --bun run test".into()));
        fs::remove_file(p.join("package.json")).unwrap();
        fs::remove_file(p.join("bun.lock")).unwrap();
        assert_eq!(comando_pruebas(&p), None);
        fs::remove_dir_all(p).unwrap();
    }
}

#[cfg(test)]
mod pruebas_seguridad {
    use super::*;
    #[test]
    fn bun_sin_lock_y_cargo_siempre_offline() {
        let root = std::env::temp_dir().join(format!("deteccion-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("package.json"), r#"{"scripts":{"test":"bun test src"}}"#).unwrap();
        assert_eq!(comando_pruebas(&root).as_deref(), Some("bun --bun run test"));
        fs::write(root.join("package.json"), r#"{"scripts":{"test":"npm run legacy"}}"#).unwrap();
        assert_eq!(comando_pruebas(&root), None);
        fs::write(root.join("Cargo.toml"), "").unwrap();
        assert_eq!(comando_pruebas(&root).as_deref(), Some("cargo test --offline"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn detecta_node_test_de_mycar_y_rechaza_scripts_inseguros() {
        let root = std::env::temp_dir().join(format!("deteccion-node-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        fs::write(
            root.join("package.json"),
            r#"{"scripts":{"test":"node --experimental-strip-types --test tests/*.test.ts"}}"#,
        ).unwrap();
        assert_eq!(
            comando_pruebas(&root).as_deref(),
            Some("node --experimental-strip-types --test tests/*.test.ts")
        );
        for mal in [
            r#"{"scripts":{"test":"node --test tests/*.test.ts && echo mal"}}"#,
            r#"{"scripts":{"test":"node --test tests/*.test.ts; id"}}"#,
            r#"{"scripts":{"test":"node --test /etc/passwd"}}"#,
            r#"{"scripts":{"test":"node --test ../fuera.test.ts"}}"#,
            r#"{"scripts":{"test":"node -e \"console.log(1)\""}}"#,
            r#"{"scripts":{"test":"node script.js"}}"#,
            r#"{"scripts":{"test":"node --test --import=./mal.js tests/a.test.ts"}}"#,
        ] {
            fs::write(root.join("package.json"), mal).unwrap();
            assert_eq!(comando_pruebas(&root), None, "{mal}");
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn inventario_no_sigue_enlaces_ni_ciclos() {
        let root = std::env::temp_dir().join(format!("deteccion-{}", uuid::Uuid::new_v4()));
        crate::safe_git::inicializar_repo_desechable(&root).unwrap();
        fs::create_dir(root.join("src")).unwrap();
        std::os::unix::fs::symlink(&root, root.join("src/ciclo")).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", root.join("src/secreto.ts")).unwrap();
        fs::write(root.join("src/real.test.ts"), "import { test } from 'bun:test';").unwrap();
        let c = detectar_contexto(&root).unwrap();
        assert_eq!(c.archivos_pruebas, vec!["src/real.test.ts"]);
        assert_eq!(c.comando_pruebas.as_deref(), Some("bun test"));
        assert!(!c.archivos_codigo.iter().any(|r| r.contains("ciclo") || r.contains("secreto")));
        assert!(detectar_contexto(&root.join("src")).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
