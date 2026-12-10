#[path = "contexto_preparacion.rs"]
mod preparacion;
pub use preparacion::preparar;
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TecnologiaDetectada {
    pub capa: String,
    pub tecnologia: String,
    pub evidencia: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ContextoProyecto {
    pub repo: String,
    pub base_commit: String,
    pub archivos_codigo: Vec<String>,
    pub archivos_pruebas: Vec<String>,
    pub comando_pruebas: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stack_detectado: Vec<TecnologiaDetectada>,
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
    let stack_detectado = detectar_stack(&repo, comando_pruebas.as_deref());
    Ok(ContextoProyecto { repo: repo.to_string_lossy().into_owned(), base_commit, archivos_codigo, archivos_pruebas, comando_pruebas, stack_detectado })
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

fn leer_texto_acotado(path: &Path, limite: usize) -> Option<String> {
    use std::io::Read;
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > limite as u64 { return None; }
    let mut archivo = fs::File::open(path).ok()?;
    let mut buf = Vec::with_capacity(meta.len() as usize);
    archivo.take(limite as u64 + 1).read_to_end(&mut buf).ok()?;
    if buf.len() > limite { return None; }
    String::from_utf8(buf).ok()
}

fn agregar_capa(lista: &mut Vec<TecnologiaDetectada>, capa: &str, tecnologia: impl Into<String>, evidencia: impl Into<String>) {
    if lista.iter().any(|item| item.capa == capa) { return; }
    let tecnologia = tecnologia.into();
    if tecnologia.trim().is_empty() { return; }
    lista.push(TecnologiaDetectada {
        capa: capa.into(),
        tecnologia,
        evidencia: evidencia.into(),
    });
}

fn tiene_dep(pkg: &serde_json::Value, nombre: &str) -> bool {
    pkg.get("dependencies").and_then(|v| v.get(nombre)).is_some()
        || pkg.get("devDependencies").and_then(|v| v.get(nombre)).is_some()
}

pub fn detectar_stack(repo: &Path, comando_pruebas: Option<&str>) -> Vec<TecnologiaDetectada> {
    let mut stack = Vec::new();
    let pkg = leer_texto_acotado(&repo.join("package.json"), 128 * 1024)
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());

    if let Some(pkg) = pkg.as_ref() {
        let mut front = Vec::new();
        if tiene_dep(pkg, "@sveltejs/kit") { front.push("SvelteKit"); }
        else if tiene_dep(pkg, "svelte") { front.push("Svelte"); }
        else if tiene_dep(pkg, "next") { front.push("Next.js"); }
        else if tiene_dep(pkg, "react") { front.push("React"); }
        else if tiene_dep(pkg, "nuxt") { front.push("Nuxt"); }
        else if tiene_dep(pkg, "vue") { front.push("Vue"); }
        else if tiene_dep(pkg, "@angular/core") { front.push("Angular"); }
        else if tiene_dep(pkg, "astro") { front.push("Astro"); }
        if !front.is_empty() {
            if tiene_dep(pkg, "typescript") { front.push("TypeScript"); }
            if tiene_dep(pkg, "tailwindcss") { front.push("Tailwind CSS"); }
            agregar_capa(&mut stack, "frontend", front.join(" + "), "package.json");
        } else if tiene_dep(pkg, "vite") {
            let tech = if tiene_dep(pkg, "typescript") { "Vite + TypeScript" } else { "Vite" };
            agregar_capa(&mut stack, "frontend", tech, "package.json");
        }

        let mut back = Vec::new();
        if tiene_dep(pkg, "hono") { back.push("Hono"); }
        else if tiene_dep(pkg, "elysia") { back.push("Elysia"); }
        else if tiene_dep(pkg, "express") { back.push("Express"); }
        else if tiene_dep(pkg, "fastify") { back.push("Fastify"); }
        else if tiene_dep(pkg, "@nestjs/core") { back.push("NestJS"); }
        if !back.is_empty() {
            if repo.join("bun.lock").is_file() || repo.join("bun.lockb").is_file() { back.push("Bun"); }
            else if tiene_dep(pkg, "typescript") { back.push("TypeScript"); }
            agregar_capa(&mut stack, "backend", back.join(" + "), "package.json");
        }

        let mut bd = Vec::new();
        if tiene_dep(pkg, "@supabase/supabase-js") { bd.push("Supabase"); }
        if tiene_dep(pkg, "prisma") || tiene_dep(pkg, "@prisma/client") || repo.join("prisma/schema.prisma").is_file() { bd.push("Prisma"); }
        if tiene_dep(pkg, "drizzle-orm") { bd.push("Drizzle"); }
        if tiene_dep(pkg, "pg") || tiene_dep(pkg, "postgres") { bd.push("PostgreSQL"); }
        if tiene_dep(pkg, "better-sqlite3") || tiene_dep(pkg, "sqlite3") { bd.push("SQLite"); }
        if tiene_dep(pkg, "mongoose") || tiene_dep(pkg, "mongodb") { bd.push("MongoDB"); }
        if !bd.is_empty() {
            agregar_capa(&mut stack, "base_de_datos", bd.join(" + "), "package.json");
        }
    }

    if repo.join("src-tauri/Cargo.toml").is_file() {
        agregar_capa(&mut stack, "backend", "Rust (Tauri)", "src-tauri/Cargo.toml");
    } else if repo.join("Cargo.toml").is_file() {
        agregar_capa(&mut stack, "backend", "Rust", "Cargo.toml");
    } else if repo.join("go.mod").is_file() {
        agregar_capa(&mut stack, "backend", "Go", "go.mod");
    } else if repo.join("pyproject.toml").is_file() || repo.join("requirements.txt").is_file() {
        let contenido = leer_texto_acotado(&repo.join("pyproject.toml"), 64 * 1024)
            .or_else(|| leer_texto_acotado(&repo.join("requirements.txt"), 64 * 1024))
            .unwrap_or_default()
            .to_ascii_lowercase();
        let tech = if contenido.contains("fastapi") { "Python (FastAPI)" }
            else if contenido.contains("django") { "Python (Django)" }
            else if contenido.contains("flask") { "Python (Flask)" }
            else { "Python" };
        agregar_capa(&mut stack, "backend", tech, "pyproject.toml");
    }

    if let Some(cmd) = comando_pruebas {
        let lower = cmd.to_ascii_lowercase();
        let tech = if lower.starts_with("bun ") { "Bun test" }
            else if lower.starts_with("cargo ") { "Cargo test" }
            else if lower.contains("pytest") { "Pytest" }
            else if lower.contains("unittest") { "Python unittest" }
            else if lower.starts_with("go test") { "Go test" }
            else if lower.starts_with("node ") { "Node test" }
            else { cmd };
        agregar_capa(&mut stack, "pruebas", tech, cmd);
    } else if let Some(pkg) = pkg.as_ref() {
        if tiene_dep(pkg, "vitest") { agregar_capa(&mut stack, "pruebas", "Vitest", "package.json"); }
        else if tiene_dep(pkg, "playwright") || tiene_dep(pkg, "@playwright/test") { agregar_capa(&mut stack, "pruebas", "Playwright", "package.json"); }
        else if tiene_dep(pkg, "jest") { agregar_capa(&mut stack, "pruebas", "Jest", "package.json"); }
    }

    if repo.join("Dockerfile").is_file() || repo.join("docker-compose.yml").is_file() {
        agregar_capa(&mut stack, "despliegue", "Docker", "Dockerfile");
    } else if repo.join("vercel.json").is_file() {
        agregar_capa(&mut stack, "despliegue", "Vercel", "vercel.json");
    } else if repo.join("fly.toml").is_file() {
        agregar_capa(&mut stack, "despliegue", "Fly.io", "fly.toml");
    } else if repo.join("netlify.toml").is_file() {
        agregar_capa(&mut stack, "despliegue", "Netlify", "netlify.toml");
    }

    stack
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

    #[test]
    fn detecta_stack_existente_desde_archivos_del_repo() {
        let p = repo();
        fs::write(
            p.join("package.json"),
            r#"{"dependencies":{"svelte":"^5.0.0","@supabase/supabase-js":"^2.0.0"},"devDependencies":{"typescript":"^5.0.0","tailwindcss":"^4.0.0"}}"#,
        ).unwrap();
        fs::write(p.join("bun.lock"), "").unwrap();
        fs::write(p.join("Dockerfile"), "FROM oven/bun\n").unwrap();
        let c = detectar_contexto(&p).unwrap();
        assert!(c.stack_detectado.iter().any(|t| t.capa == "frontend" && t.tecnologia.contains("Svelte")));
        assert!(c.stack_detectado.iter().any(|t| t.capa == "base_de_datos" && t.tecnologia.contains("Supabase")));
        assert!(c.stack_detectado.iter().any(|t| t.capa == "pruebas" && t.tecnologia == "Bun test"));
        assert!(c.stack_detectado.iter().any(|t| t.capa == "despliegue" && t.tecnologia == "Docker"));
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
