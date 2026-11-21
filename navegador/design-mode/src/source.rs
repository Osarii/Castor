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
pub fn locate(root: &Path, element: &Element) -> Result<Vec<Candidate>, String> {
    let root = project_root(root)?;
    let mut stack = vec![root.clone()];
    let mut found = Vec::new();
    let mut files = 0;
    let needles: Vec<_> = [
        element.attributes.get("id"),
        element.attributes.get("data-testid"),
        Some(&element.text),
    ]
    .into_iter()
    .flatten()
    .filter(|v| v.len() >= 3 && v.len() < 300)
    .collect();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let e = entry.map_err(|e| e.to_string())?;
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
