use crate::git;
use std::{collections::BTreeSet, fs, path::Path};

/// Estructura Rust prevista por el planificador, antes de que existan sus archivos.
pub struct ProyectoCargo {
    carpetas: BTreeSet<String>,
    tauri: Option<String>,
    build_previstos: BTreeSet<String>,
}

fn ruta(carpeta: &str, archivo: &str) -> String {
    if carpeta.is_empty() {
        archivo.to_owned()
    } else {
        format!("{carpeta}/{archivo}")
    }
}

impl ProyectoCargo {
    pub fn desde_fases<'a>(
        fases: impl IntoIterator<Item = impl IntoIterator<Item = &'a str>>,
    ) -> Self {
        let fases: Vec<Vec<_>> = fases.into_iter().map(|f| f.into_iter().collect()).collect();
        let configuraciones: BTreeSet<_> = fases
            .iter()
            .flatten()
            .filter_map(|p| {
                let archivo = Path::new(p);
                if archivo.file_name()?.to_str()? != "tauri.conf.json" {
                    return None;
                }
                archivo.parent()?.to_str()
            })
            .collect();
        let mut carpetas: BTreeSet<String> = fases
            .iter()
            .flat_map(|archivos| manifiestos_rust(archivos))
            .map(|r| {
                Path::new(&r)
                    .parent()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        carpetas.extend(configuraciones.iter().map(|p| (*p).to_owned()));
        if carpetas.is_empty() {
            carpetas.insert(String::new());
        }
        let tauri = configuraciones
            .first()
            .map(|p| (*p).to_owned())
            .or_else(|| carpetas.get("src-tauri").cloned());
        let build_previstos = fases
            .into_iter()
            .flatten()
            .filter(|p| *p == "build.rs" || p.ends_with("/build.rs"))
            .map(str::to_owned)
            .collect();
        Self {
            carpetas,
            tauri,
            build_previstos,
        }
    }

    pub fn necesita_manifiestos(&self, repo: &Path) -> Result<bool, String> {
        self.manifiesto_existente(repo).map(|ruta| ruta.is_none())
    }

    pub(crate) fn manifiesto_existente(&self, repo: &Path) -> Result<Option<String>, String> {
        // Las fases pueden apuntar a un miembro de un workspace con raíz virtual.
        let candidatas = std::iter::once("src-tauri/Cargo.toml".to_owned())
            .chain(self.carpetas.iter().map(|dir| ruta(dir, "Cargo.toml")))
            .chain(std::iter::once("Cargo.toml".to_owned()));
        for ruta in candidatas {
            if git::ruta_sin_enlaces(repo, &ruta)?.is_file() {
                return Ok(Some(ruta));
            }
        }
        Ok(None)
    }

    pub(crate) fn crates(&self) -> impl Iterator<Item = (String, bool)> + '_ {
        self.carpetas
            .iter()
            .map(|dir| (ruta(dir, "Cargo.toml"), self.tauri.as_ref() == Some(dir)))
    }

    pub(crate) fn archivos_nuevos(
        &self,
        repo: &Path,
        tauri_build: bool,
    ) -> Result<Vec<(String, String)>, String> {
        let workspace = self.carpetas.len() > 1 || !self.carpetas.contains("");
        let mut archivos = Vec::new();
        let mut nombres = BTreeSet::new();
        for dir in &self.carpetas {
            let nombre = if dir.is_empty() {
                repo.file_name()
            } else {
                Path::new(dir).file_name()
            };
            let nombre: String = nombre
                .and_then(|n| n.to_str())
                .unwrap_or("quimera-app")
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                        c
                    } else {
                        '-'
                    }
                })
                .collect();
            let nombre = if nombre.starts_with(|c: char| c.is_ascii_alphabetic()) {
                nombre
            } else {
                format!("quimera-{nombre}")
            };
            let mut nombre_unico = nombre.clone();
            let mut indice = 2;
            while !nombres.insert(nombre_unico.replace('-', "_")) {
                nombre_unico = format!("{nombre}-{indice}");
                indice += 1;
            }
            archivos.push((
                ruta(dir, "Cargo.toml"),
                format!(
                    "[package]\nname = {nombre_unico:?}\nversion = \"0.1.0\"\nedition = \"2021\"\n"
                ),
            ));
            let tiene_target = git::ruta_sin_enlaces(repo, &ruta(dir, "src/lib.rs"))?.is_file()
                || git::ruta_sin_enlaces(repo, &ruta(dir, "src/main.rs"))?.is_file()
                || tiene_binarios(repo, dir)?;
            if !tiene_target {
                archivos.push((ruta(dir, "src/lib.rs"), String::new()));
            }
            let build = ruta(dir, "build.rs");
            if tauri_build
                && self.tauri.as_ref() == Some(dir)
                && !self.build_previstos.contains(&build)
                && !git::ruta_sin_enlaces(repo, &build)?.is_file()
            {
                archivos.push((
                    build,
                    concat!(
                        "fn main() {\n",
                        "    println!(\"cargo:rerun-if-changed=tauri.conf.json\");\n",
                        "    if std::path::Path::new(\"tauri.conf.json\").is_file() {\n",
                        "        tauri_build::build();\n",
                        "    }\n",
                        "}\n",
                    )
                    .into(),
                ));
            }
        }
        if workspace {
            let miembros: Vec<_> = self.carpetas.iter().filter(|d| !d.is_empty()).collect();
            let configuracion = format!(
                "[workspace]\nresolver = \"2\"\nmembers = {}\n",
                serde_json::to_string(&miembros).map_err(|e| e.to_string())?
            );
            if let Some((_, raiz)) = archivos.iter_mut().find(|(p, _)| p == "Cargo.toml") {
                raiz.push('\n');
                raiz.push_str(&configuracion);
                // Cargo ejecuta solo el paquete raíz por defecto en un workspace no virtual.
                let defaults: Vec<&str> = std::iter::once(".")
                    .chain(miembros.iter().map(|d| d.as_str()))
                    .collect();
                let defaults = serde_json::to_string(&defaults).map_err(|e| e.to_string())?;
                raiz.push_str(&format!("default-members = {defaults}\n"));
            } else {
                archivos.push(("Cargo.toml".into(), configuracion));
            }
        }
        Ok(archivos)
    }
}

fn tiene_binarios(repo: &Path, dir: &str) -> Result<bool, String> {
    let bin = git::ruta_sin_enlaces(repo, &ruta(dir, "src/bin"))?;
    let entradas = match fs::read_dir(bin) {
        Ok(entradas) => entradas,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.to_string()),
    };
    for entrada in entradas {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let tipo = entrada.file_type().map_err(|e| e.to_string())?;
        if tipo.is_file() && entrada.path().extension().is_some_and(|e| e == "rs")
            || tipo.is_dir() && entrada.path().join("main.rs").is_file()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Detecta las mismas crates para el instalador y la reparación de planes antiguos.
pub fn manifiestos_rust(archivos: &[&str]) -> BTreeSet<String> {
    archivos
        .iter()
        .filter(|p| p.ends_with(".rs"))
        .map(|p| {
            let archivo = Path::new(p);
            let dir = archivo
                .ancestors()
                .skip(1)
                .filter(|dir| {
                    matches!(
                        dir.file_name().and_then(|n| n.to_str()),
                        Some("src" | "tests" | "examples" | "benches")
                    )
                })
                .last()
                .and_then(Path::parent)
                .and_then(Path::to_str)
                .or_else(|| {
                    if archivo.file_name().and_then(|n| n.to_str()) == Some("build.rs") {
                        return archivo.parent().and_then(Path::to_str);
                    }
                    let (dir, _) = p.split_once('/')?;
                    if matches!(dir, "src" | "test" | "tests" | "examples" | "benches") {
                        return None;
                    }
                    archivos
                        .iter()
                        .all(|p| p.split_once('/').is_some_and(|(d, _)| d == dir))
                        .then_some(dir)
                })
                .unwrap_or("");
            ruta(dir, "Cargo.toml")
        })
        .collect()
}
