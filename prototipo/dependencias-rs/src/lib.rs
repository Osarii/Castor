//! Catálogo de preparación de proyectos. No ejecuta procesos ni abre conexiones.
mod catalogo;
mod deteccion;
#[cfg(test)]
mod tests;

pub use catalogo::comando_para_regenerar_lock;
use serde::Serialize;
use std::{ffi::OsStr, path::Path};

#[derive(Clone, Debug, Serialize)]
pub struct Paso {
    pub ecosistema: &'static str,
    pub carpeta: String,
    pub instalar: String,
    pub pruebas: String,
    pub ejecuta_codigo_al_instalar: bool,
    #[serde(skip)]
    pub entorno_pruebas: Vec<(&'static str, &'static str)>,
    #[serde(skip)]
    pub argv_pruebas: Vec<String>,
    #[serde(skip)]
    herramientas: Vec<(&'static str, &'static str)>,
    #[serde(skip)]
    ignorar: &'static [&'static str],
}

#[derive(Debug, Serialize)]
pub struct Plan {
    pub pasos: Vec<Paso>,
    pub ignorar: Vec<&'static str>,
    pub faltantes: Vec<String>,
}

impl Plan {
    /// Únicos archivos versionables que puede incorporar la instalación de cada gestor.
    pub fn archivos_instalacion(&self) -> Vec<String> {
        self.pasos.iter().flat_map(|paso| {
            let nombres: &[&str] = match paso.ecosistema {
                "Bun" => &["package.json", "bun.lock", "bun.lockb"],
                "npm" => &["package.json", "package-lock.json", "npm-shrinkwrap.json"],
                "pnpm" => &["package.json", "pnpm-lock.yaml", "pnpm-workspace.yaml"],
                "Yarn" => &["package.json", "yarn.lock"],
                "Cargo" => &["Cargo.toml", "Cargo.lock"],
                "Go" => &["go.mod", "go.sum"],
                "Dart" | "Flutter" => &["pubspec.yaml", "pubspec.lock"],
                "uv" => &["pyproject.toml", "uv.lock"],
                "Poetry" => &["pyproject.toml", "poetry.lock"],
                "pip" => &["requirements.txt"],
                "Composer" => &["composer.json", "composer.lock"],
                "Bundler" => &["Gemfile", "Gemfile.lock"],
                ".NET" => &["packages.lock.json"],
                "Gradle" => &["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts", "gradle.lockfile"],
                "Maven" => &["pom.xml"],
                _ => &[],
            };
            nombres.iter().map(move |nombre| {
                if paso.carpeta.is_empty() { (*nombre).into() }
                else { format!("{}/{nombre}", paso.carpeta) }
            })
        }).collect()
    }

    pub fn castor_json(&self) -> Result<Vec<u8>, String> {
        let comandos: Vec<_> = self.pasos.iter().map(|p| p.instalar.as_str()).collect();
        if comandos.len() > 20
            || comandos
                .iter()
                .any(|c| c.chars().count() > 2000 || c.chars().any(invisible))
        {
            return Err("El plan supera los límites de comandos de castor.json.".into());
        }
        let mut bytes = serde_json::to_vec_pretty(&serde_json::json!({
            "preparacion": comandos, "limpieza": [], "red": true, "timeout_segundos": 900,
        }))
        .map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        if bytes.len() > 16 * 1024 {
            return Err("El plan supera los 16 KiB de castor.json.".into());
        }
        Ok(bytes)
    }

    pub fn gitignore(&self, base: &str) -> String {
        let mut salida = base.to_owned();
        // Agregar al final también funciona si hay una negación anterior.
        if base
            .lines()
            .rev()
            .take(self.ignorar.len())
            .eq(self.ignorar.iter().rev().copied())
        {
            return salida;
        }
        if !salida.is_empty() && !salida.ends_with('\n') {
            salida.push('\n');
        }
        for patron in &self.ignorar {
            salida.push_str(patron);
            salida.push('\n');
        }
        salida
    }
}

pub fn planificar<'a>(
    rutas: impl IntoIterator<Item = &'a str>,
    es_flutter: impl Fn(&str) -> bool,
    path: Option<&OsStr>,
) -> Result<Plan, String> {
    planificar_modo(rutas, es_flutter, path, false)
}

/// Instalación autorizada de una app en construcción: conserva los locks generados.
pub fn planificar_app<'a>(
    rutas: impl IntoIterator<Item = &'a str>,
    es_flutter: impl Fn(&str) -> bool,
    path: Option<&OsStr>,
) -> Result<Plan, String> {
    planificar_modo(rutas, es_flutter, path, true)
}

fn planificar_modo<'a>(
    rutas: impl IntoIterator<Item = &'a str>,
    es_flutter: impl Fn(&str) -> bool,
    path: Option<&OsStr>,
    app_nueva: bool,
) -> Result<Plan, String> {
    let mut pasos = Vec::new();
    let mut ignorar = vec![".quimera-deps/"];
    let mut faltantes = Vec::new();
    for (dir, ecosistema, archivos) in deteccion::detectar(rutas, app_nueva) {
        let paso = catalogo::paso(dir, ecosistema, &archivos, &es_flutter, app_nueva)?;
        for patron in paso.ignorar {
            if !ignorar.contains(patron) {
                ignorar.push(patron);
            }
        }
        for (binario, nombre) in &paso.herramientas {
            let mensaje = format!("Falta {nombre} para instalar las dependencias de esta app.");
            if !disponible(binario, path) && !faltantes.contains(&mensaje) {
                faltantes.push(mensaje);
            }
        }
        pasos.push(paso);
    }
    let plan = Plan {
        pasos,
        ignorar,
        faltantes,
    };
    plan.castor_json()?;
    Ok(plan)
}

fn disponible(nombre: &str, path: Option<&OsStr>) -> bool {
    path.into_iter()
        .flat_map(std::env::split_paths)
        .filter(|dir| dir.is_absolute())
        .any(|dir| {
            es_ejecutable(&dir.join(nombre))
                || (cfg!(windows)
                    && ["exe", "cmd", "bat"]
                        .iter()
                        .any(|ext| es_ejecutable(&dir.join(format!("{nombre}.{ext}")))))
        })
}

fn es_ejecutable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|m| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            m.is_file() && m.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        m.is_file()
    })
}

// Mismo rango de caracteres rechazados por el lector de castor.json.
fn invisible(c: char) -> bool {
    c.is_control()
        || (c.is_whitespace() && c != ' ')
        || matches!(c,
        '\u{00ad}' | '\u{034f}' | '\u{0600}'..='\u{0605}' | '\u{061c}' | '\u{070f}' | '\u{08e2}'
        | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}'
        | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{200b}'..='\u{200f}'
        | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
        | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{e0001}' | '\u{e007f}'
        | '\u{e0100}'..='\u{e01ef}')
}
