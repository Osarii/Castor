//! Navegador predeterminado del usuario (macOS), para que las pruebas de los agentes lo abran en vez de
//! buscar Google Chrome. El sandbox solo concede leer y ejecutar la app; sus perfiles siguen bloqueados
//! (`privado.rs`), así que el navegador arranca con un perfil temporal vacío.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavegadorSistema {
    /// CFBundleIdentifier tal como lo declara la app (p. ej. `com.brave.Browser`).
    pub id: String,
    pub app: PathBuf,
    pub ejecutable: PathBuf,
    /// Familia Chromium: Playwright y Puppeteer lo pueden usar con `executablePath`.
    pub chromium: bool,
}

const SAFARI: &str = "com.apple.safari";
const CHROMIUM: &[&str] = &[
    "com.google.chrome", "com.google.chrome.beta", "com.google.chrome.canary", "com.brave.browser",
    "com.brave.browser.beta", "com.brave.browser.nightly", "com.microsoft.edgemac", "company.thebrowser.browser",
    "org.chromium.chromium", "com.vivaldi.vivaldi", "com.operasoftware.opera",
];

/// Se detecta una vez por proceso; un cambio del predeterminado se ve al reiniciar Quimera.
pub fn predeterminado() -> Option<&'static NavegadorSistema> {
    static CACHE: OnceLock<Option<NavegadorSistema>> = OnceLock::new();
    CACHE.get_or_init(detectar).as_ref()
}

/// Variables para el proceso aislado: `QUIMERA_NAVEGADOR` siempre; las de Chromium solo si aplica.
pub fn variables(nav: &NavegadorSistema) -> Vec<(&'static str, String)> {
    let ruta = nav.ejecutable.to_string_lossy().into_owned();
    let mut vars = vec![("QUIMERA_NAVEGADOR", ruta.clone())];
    if nav.chromium {
        vars.push(("CHROME_PATH", ruta.clone()));
        vars.push(("PUPPETEER_EXECUTABLE_PATH", ruta));
        vars.push(("QUIMERA_NAVEGADOR_ARGS", "--use-mock-keychain --password-store=basic --no-first-run".into()));
    }
    vars
}

fn detectar() -> Option<NavegadorSistema> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let preferencias = home.join("Library/Preferences/com.apple.LaunchServices/com.apple.launchservices.secure.plist");
    let id = leer_json(&preferencias).and_then(|v| manejador_https(&v)).unwrap_or_else(|| SAFARI.into());
    let app = buscar_app(&id, &[PathBuf::from("/Applications"), home.join("Applications")])?;
    let info = app.join("Contents/Info.plist");
    let nombre = plist_texto(&info, "CFBundleExecutable")?;
    if nombre.contains('/') || nombre.is_empty() { return None; }
    let id_app = plist_texto(&info, "CFBundleIdentifier").filter(|v| id_valido(v))?;
    let ejecutable = app.join("Contents/MacOS").join(nombre);
    ejecutable.is_file().then(|| NavegadorSistema { chromium: es_chromium(&id), id: id_app, app, ejecutable })
}

pub(crate) fn manejador_https(preferencias: &serde_json::Value) -> Option<String> {
    preferencias.get("LSHandlers")?.as_array()?.iter()
        .find(|h| h.get("LSHandlerURLScheme").and_then(|s| s.as_str()) == Some("https"))?
        .get("LSHandlerRoleAll")?.as_str()
        .filter(|id| id_valido(id))
        .map(str::to_ascii_lowercase)
}

fn id_valido(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

pub(crate) fn es_chromium(id: &str) -> bool { CHROMIUM.contains(&id.to_ascii_lowercase().as_str()) }

fn buscar_app(id: &str, carpetas: &[PathBuf]) -> Option<PathBuf> {
    carpetas.iter().filter_map(|c| std::fs::read_dir(c).ok()).flatten().flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "app"))
        .find(|p| plist_texto(&p.join("Contents/Info.plist"), "CFBundleIdentifier")
            .is_some_and(|v| v.eq_ignore_ascii_case(id)))
        .and_then(|p| p.canonicalize().ok())
        .or_else(|| (id == SAFARI).then(|| PathBuf::from("/Applications/Safari.app")).filter(|p| p.exists()))
}

fn leer_json(ruta: &Path) -> Option<serde_json::Value> {
    let salida = Command::new("/usr/bin/plutil").args(["-convert", "json", "-o", "-"]).arg(ruta).output().ok()?;
    salida.status.success().then(|| serde_json::from_slice(&salida.stdout).ok()).flatten()
}

fn plist_texto(ruta: &Path, clave: &str) -> Option<String> {
    let salida = Command::new("/usr/bin/plutil").args(["-extract", clave, "raw", "-o", "-"]).arg(ruta).output().ok()?;
    if !salida.status.success() { return None; }
    Some(String::from_utf8(salida.stdout).ok()?.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_el_manejador_https_y_reconoce_chromium() {
        let v = serde_json::json!({"LSHandlers": [
            {"LSHandlerURLScheme": "http", "LSHandlerRoleAll": "org.mozilla.firefox"},
            {"LSHandlerURLScheme": "https", "LSHandlerRoleAll": "com.brave.Browser"},
        ]});
        assert_eq!(manejador_https(&v).as_deref(), Some("com.brave.browser"));
        assert!(es_chromium("com.brave.browser"));
        assert!(!es_chromium("org.mozilla.firefox"));
        assert!(!es_chromium(SAFARI));
    }

    #[test]
    fn rechaza_identificadores_raros_y_sin_manejador() {
        assert_eq!(manejador_https(&serde_json::json!({"LSHandlers": [{"LSHandlerURLScheme": "https", "LSHandlerRoleAll": "a' OR 1"}]})), None);
        assert_eq!(manejador_https(&serde_json::json!({})), None);
    }

    #[test]
    fn variables_solo_de_chromium_cuando_aplica() {
        let mut nav = NavegadorSistema { id: "x".into(), app: "/Applications/X.app".into(), ejecutable: "/Applications/X.app/Contents/MacOS/X".into(), chromium: false };
        assert_eq!(variables(&nav).len(), 1);
        nav.chromium = true;
        assert!(variables(&nav).iter().any(|(k, _)| *k == "PUPPETEER_EXECUTABLE_PATH"));
        assert_eq!(variables(&nav), vec![
            ("QUIMERA_NAVEGADOR", nav.ejecutable.to_string_lossy().into_owned()),
            ("CHROME_PATH", nav.ejecutable.to_string_lossy().into_owned()),
            ("PUPPETEER_EXECUTABLE_PATH", nav.ejecutable.to_string_lossy().into_owned()),
            ("QUIMERA_NAVEGADOR_ARGS", "--use-mock-keychain --password-store=basic --no-first-run".into()),
        ]);
    }
}
