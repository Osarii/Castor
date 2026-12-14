use crate::inspection::Element;
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Debug, Serialize)]
pub struct Candidate {
    pub file: String,
    pub line: usize,
    pub confidence: String,
    pub evidence: String,
}
pub fn project_root(path: &Path) -> Result<PathBuf, String> {
    let root = path.canonicalize().map_err(|e| e.to_string())?;
    if !root.is_dir() || !root.join(".git").exists() {
        return Err("Selecciona un repositorio Git local".into());
    }
    Ok(root)
}
pub fn landing_path(root: &Path) -> Result<Option<String>, String> {
    let root = project_root(root)?;
    for directory in ["", "public", "src", "dist", "build", "www"] {
        if !directory.is_empty()
            && root
                .join(directory)
                .symlink_metadata()
                .is_ok_and(|metadata| metadata.file_type().is_symlink() || !metadata.is_dir())
        {
            continue;
        }
        let index = root.join(directory).join("index.html");
        if index.is_file()
            && !index
                .symlink_metadata()
                .map_err(|e| e.to_string())?
                .file_type()
                .is_symlink()
        {
            return Ok(Some(if directory.is_empty() {
                "/".into()
            } else {
                format!("/{directory}/")
            }));
        }
    }
    Ok(None)
}

pub const PAGINA_INICIAL: &str = r##"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Mi página</title>
  <style>
    :root { color-scheme: light; font-family: Inter, ui-sans-serif, system-ui, sans-serif; color: #1e2430; background: #f4f5f7; }
    * { box-sizing: border-box; }
    body { margin: 0; min-height: 100vh; display: grid; place-items: center; padding: 32px 20px; }
    main { width: min(100%, 760px); padding: clamp(28px, 7vw, 64px); border: 1px solid #e1e4e9; border-radius: 24px; background: white; box-shadow: 0 24px 70px #18223812; }
    .eyebrow { color: #6458d6; font-size: .75rem; font-weight: 700; letter-spacing: .14em; text-transform: uppercase; }
    h1 { max-width: 12ch; margin: 18px 0; font-size: clamp(2.4rem, 8vw, 5rem); line-height: .98; letter-spacing: -.06em; }
    p { max-width: 55ch; color: #646c7a; line-height: 1.7; }
    a { display: inline-flex; margin-top: 18px; padding: 12px 18px; border-radius: 10px; background: #6458d6; color: white; text-decoration: none; font-weight: 650; }
  </style>
</head>
<body>
  <main id="inicio">
    <p class="eyebrow">Tu proyecto</p>
    <h1>Una buena idea empieza aquí.</h1>
    <p>Esta página inicial se creó para que puedas abrir el modo Diseño, seleccionar elementos y dejar instrucciones para Quimera.</p>
    <a href="#inicio">Empezar</a>
  </main>
</body>
</html>
"##;

/// Crea una página estática inicial cuando el repositorio aún no tiene un punto de entrada.
/// create_new evita reemplazar cualquier archivo que aparezca entre la comprobación y la escritura.
pub fn create_starter_page(root: &Path) -> Result<String, String> {
    let root = project_root(root)?;
    if landing_path(&root)?.is_some() {
        return Err("Este repositorio ya contiene una página de inicio.".into());
    }
    let path = root.join("index.html");
    use std::io::Write;
    let mut archivo = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists {
            "index.html ya existe; vuelve a abrir el proyecto para cargarlo.".to_string()
        } else { format!("No se pudo crear index.html: {e}") })?;
    archivo.write_all(PAGINA_INICIAL.as_bytes()).map_err(|e| format!("No se pudo escribir index.html: {e}"))?;
    archivo.sync_all().map_err(|e| format!("No se pudo guardar index.html: {e}"))?;
    Ok("index.html".into())
}
pub fn locate(root: &Path, element: &Element) -> Result<Vec<Candidate>, String> {
    let root = project_root(root)?;
    let mut stack = vec![root.clone()];
    let mut found = Vec::new();
    let mut files = 0;
    let mut needles: Vec<String> = [
        element.attributes.get("id"),
        element.attributes.get("data-testid"),
        Some(&element.text),
    ]
    .into_iter()
    .flatten()
    .filter(|v| v.len() >= 3 && v.len() < 300)
    .cloned()
    .collect();
    if let Some(classes) = element.attributes.get("class") {
        needles.extend(
            classes
                .split_whitespace()
                .filter(|v| v.len() >= 3 && !v.starts_with("svelte-") && !v.starts_with("css-"))
                .take(8)
                .map(str::to_owned),
        );
    }
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let e = entry.map_err(|e| e.to_string())?;
            if e.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let p = e.path();
            let ty = e.file_type().map_err(|e| e.to_string())?;
            if ty.is_symlink() {
                continue;
            }
            if ty.is_dir() {
                if ![
                    ".git",
                    "node_modules",
                    "target",
                    "dist",
                    "build",
                    ".svelte-kit",
                ]
                .contains(&e.file_name().to_string_lossy().as_ref())
                {
                    stack.push(p);
                }
                continue;
            }
            files += 1;
            if files > 10_000 {
                return Ok(found);
            }
            if p.extension().and_then(|e| e.to_str()) == Some("map")
                && e.metadata().map_err(|e| e.to_string())?.len() <= 512_000
            {
                if let Ok(bytes) = fs::read(&p)
                    && let Ok(map) = serde_json::from_slice::<serde_json::Value>(&bytes)
                    && let Some(sources) = map["sources"].as_array()
                {
                    for source in sources.iter().take(200).filter_map(|s| s.as_str()) {
                        let parent = p.parent().unwrap_or(&root);
                        let mapped = if let Some(relative) = source.strip_prefix("webpack:///./") {
                            root.join(relative)
                        } else {
                            parent
                                .join(map["sourceRoot"].as_str().unwrap_or(""))
                                .join(source)
                        };
                        let Ok(mapped) = mapped.canonicalize() else {
                            continue;
                        };
                        if mapped.strip_prefix(&root).ok().is_none_or(|relative| {
                            relative
                                .components()
                                .any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
                        }) || !matches!(
                            mapped.extension().and_then(|e| e.to_str()),
                            Some("svelte" | "html" | "css" | "js" | "ts" | "tsx" | "jsx" | "vue")
                        ) {
                            continue;
                        }
                        if !mapped.starts_with(&root)
                            || fs::metadata(&mapped)
                                .map(|m| m.len() > 512_000)
                                .unwrap_or(true)
                        {
                            continue;
                        }
                        let Ok(text) = fs::read_to_string(&mapped) else {
                            continue;
                        };
                        if let Some((line, _)) = text
                            .lines()
                            .enumerate()
                            .find(|(_, line)| needles.iter().any(|n| line.contains(n.as_str())))
                        {
                            let file = mapped
                                .strip_prefix(&root)
                                .map_err(|e| e.to_string())?
                                .to_string_lossy()
                                .replace('\\', "/");
                            found.retain(|c: &Candidate| c.file != file);
                            found.push(Candidate{file,line:line+1,confidence:"source-map-candidate".into(),evidence:"Source map apunta a un archivo existente que coincide con el elemento".into()});
                        }
                    }
                }
                continue;
            }
            if !matches!(
                p.extension().and_then(|e| e.to_str()),
                Some("svelte" | "html" | "css" | "js" | "ts" | "tsx" | "jsx" | "vue")
            ) || e.metadata().map_err(|e| e.to_string())?.len() > 512_000
            {
                continue;
            }
            let Ok(s) = fs::read_to_string(&p) else {
                continue;
            };
            for (i, line) in s.lines().enumerate() {
                if let Some(n) = needles.iter().find(|n| line.contains(n.as_str())) {
                    if found.iter().any(|c: &Candidate| {
                        c.file
                            == p.strip_prefix(&root)
                                .unwrap()
                                .to_string_lossy()
                                .replace('\\', "/")
                    }) {
                        break;
                    }
                    found.push(Candidate {
                        file: p
                            .strip_prefix(&root)
                            .map_err(|e| e.to_string())?
                            .to_string_lossy()
                            .replace('\\', "/"),
                        line: i + 1,
                        confidence: "candidate".into(),
                        evidence: (*n).clone(),
                    });
                    break;
                }
            }
            if found.len() >= 40 {
                return Ok(found);
            }
        }
    }
    Ok(found)
}

#[derive(Serialize)]
pub struct FileEntry {
    pub path: String,
    pub bytes: u64,
}
pub fn explore(root: &Path) -> Result<Vec<FileEntry>, String> {
    let root = project_root(root)?;
    let mut stack = vec![root.clone()];
    let mut result = Vec::new();
    let mut visited = 0;
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let ty = entry.file_type().map_err(|e| e.to_string())?;
            if ty.is_symlink() {
                continue;
            }
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            visited += 1;
            if visited > 10_000 || result.len() >= 1000 {
                return Err("El proyecto supera el límite de exploración (10 000 entradas o 1000 archivos fuente)".into());
            }
            if ty.is_dir() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if !name.starts_with('.')
                    && !matches!(
                        name.as_ref(),
                        "node_modules" | "target" | "dist" | "build" | "design-context"
                    )
                {
                    stack.push(path);
                }
                continue;
            }
            if matches!(
                path.extension().and_then(|e| e.to_str()),
                Some(
                    "svelte"
                        | "html"
                        | "css"
                        | "scss"
                        | "js"
                        | "ts"
                        | "jsx"
                        | "tsx"
                        | "vue"
                        | "rs"
                        | "md"
                )
            ) {
                result.push(FileEntry {
                    path: path
                        .strip_prefix(&root)
                        .map_err(|e| e.to_string())?
                        .to_string_lossy()
                        .replace('\\', "/"),
                    bytes: entry.metadata().map_err(|e| e.to_string())?.len(),
                });
            }
        }
    }
    result.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(result)
}

#[cfg(test)]
mod landing_tests {
    use super::*;

    #[test]
    fn finds_landing_in_priority_order_without_following_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join(".git")).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("public")).unwrap();
        fs::write(root.join("src/index.html"), "").unwrap();
        fs::write(root.join("public/index.html"), "").unwrap();
        assert_eq!(landing_path(root).unwrap().as_deref(), Some("/public/"));
        fs::write(root.join("index.html"), "").unwrap();
        assert_eq!(landing_path(root).unwrap().as_deref(), Some("/"));
    }
}
pub fn read_source(root: &Path, relative: &str) -> Result<String, String> {
    let root = project_root(root)?;
    let path = crate::history::scoped_file(&root, relative)?;
    if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 512_000 {
        return Err("El archivo supera 512 KB".into());
    }
    fs::read_to_string(path).map_err(|e| e.to_string())
}
