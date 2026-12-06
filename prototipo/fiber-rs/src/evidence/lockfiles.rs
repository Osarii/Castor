use std::{collections::{BTreeMap, BTreeSet}, fs, path::Path};

use crate::safe_git::{git_seguro, git_seguro_bytes_con_indice};

pub(super) fn es_lockfile(nombre: &str) -> bool {
    matches!(nombre, "package-lock.json" | "npm-shrinkwrap.json" | "bun.lock" | "bun.lockb"
        | "yarn.lock" | "pnpm-lock.yaml" | "Cargo.lock")
}

type Paquetes = BTreeMap<String, BTreeSet<String>>;

fn jsonc(texto: &str) -> String {
    let mut salida = String::new();
    let mut chars = texto.chars().peekable();
    let mut cadena = false;
    while let Some(c) = chars.next() {
        if cadena {
            salida.push(c);
            if c == '\\' { salida.extend(chars.next()); }
            if c == '"' { cadena = false; }
        } else if c == '/' && chars.peek() == Some(&'/') {
            for siguiente in chars.by_ref() {
                if siguiente == '\n' { break; }
            }
        } else if c == ',' {
            while chars.peek().is_some_and(|c| c.is_whitespace()) { chars.next(); }
            if !matches!(chars.peek(), Some(']' | '}')) { salida.push(c); }
        } else {
            salida.push(c);
            cadena = c == '"';
        }
    }
    salida
}

fn npm_v1(deps: &serde_json::Value, paquetes: &mut Paquetes) {
    if let Some(deps) = deps.as_object() {
        for (nombre, valor) in deps {
            if let Some(v) = valor["version"].as_str() {
                paquetes.entry(nombre.clone()).or_default().insert(v.into());
            }
            npm_v1(&valor["dependencies"], paquetes);
        }
    }
}

fn paquete_version(especificacion: &str) -> Option<(&str, &str)> {
    let (nombre, version) = especificacion.rsplit_once('@')?;
    (!nombre.is_empty() && !version.is_empty()).then_some((nombre, version))
}

fn leer(nombre: &str, bytes: &[u8]) -> Option<Paquetes> {
    let mut paquetes = Paquetes::new();
    if bytes.is_empty() { return Some(paquetes); }
    let texto = std::str::from_utf8(bytes).ok()?;
    let mut agregar = |n: &str, v: &str| {
        if !n.is_empty() && !v.is_empty() { paquetes.entry(n.into()).or_default().insert(v.into()); }
    };
    match nombre {
        "package-lock.json" | "npm-shrinkwrap.json" | "bun.lock" => {
            let limpio;
            let json = if nombre == "bun.lock" {
                limpio = jsonc(texto);
                &limpio
            } else { texto };
            let datos: serde_json::Value = serde_json::from_str(json).ok()?;
            if let Some(filas) = datos["packages"].as_object() {
                for (ruta, valor) in filas {
                    if nombre == "bun.lock" {
                        if let Some((n, v)) = valor[0].as_str().and_then(paquete_version) { agregar(n, v); }
                    } else if let Some(v) = valor["version"].as_str() {
                        let n = valor["name"].as_str().unwrap_or_else(|| ruta.rsplit("node_modules/").next().unwrap_or(ruta));
                        if !ruta.is_empty() { agregar(n, v); }
                    }
                }
            } else { npm_v1(&datos["dependencies"], &mut paquetes); }
        }
        "Cargo.lock" => {
            for parte in texto.split("[[package]]").skip(1) {
                let valor = |clave: &str| parte.lines().find_map(|l| l.strip_prefix(clave)).map(|s| s.trim_matches('"'));
                if let (Some(n), Some(v)) = (valor("name = "), valor("version = ")) { agregar(n, v); }
            }
        }
        "yarn.lock" => {
            let mut selectores = "";
            for linea in texto.lines() {
                if !linea.starts_with(char::is_whitespace) && linea.ends_with(':') {
                    selectores = linea.trim_end_matches(':');
                }
                let version = linea.trim().strip_prefix("version ").or_else(|| linea.trim().strip_prefix("version: "));
                if let Some(v) = version {
                    for selector in selectores.split(',') {
                        let selector = selector.trim().trim_matches('"');
                        if let Some(i) = selector.get(1..).and_then(|s| s.find('@')) {
                            agregar(&selector[..i + 1], v.trim_matches('"'));
                        }
                    }
                }
            }
        }
        "pnpm-lock.yaml" => {
            let mut en_paquetes = false;
            for linea in texto.lines().filter(|l| !l.trim().is_empty()) {
                if !linea.starts_with(' ') { en_paquetes = linea == "packages:"; }
                if !en_paquetes || !linea.starts_with("  ") || linea.starts_with("   ") { continue; }
                let Some(clave) = linea.trim().strip_suffix(':') else { continue; };
                let clave = clave.trim_matches(['\'', '"']).trim_start_matches('/');
                let clave = clave.split('(').next().unwrap_or(clave);
                if let Some((n, v)) = paquete_version(clave) { agregar(n, v); }
                else if let Some((n, v)) = clave.rsplit_once('/') { agregar(n, v); }
            }
        }
        // shortcut: Bun ya no genera el formato binario; agregar lector si se necesita auditar dependencias de un bun.lockb histórico.
        _ => return None,
    }
    Some(paquetes)
}

pub(super) fn cambios(repo: &Path, base: &str, ruta: &str) -> Result<String, String> {
    let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
    if !es_lockfile(nombre) { return Ok(String::new()); }
    let anterior = if git_seguro(repo, &["--literal-pathspecs", "ls-tree", base, "--", ruta])?.is_empty() {
        Vec::new()
    } else {
        git_seguro_bytes_con_indice(repo, &["cat-file", "blob", &format!("{base}:{ruta}")], None)?
    };
    let actual = match fs::read(crate::scope_audit::ruta_segura(repo, ruta)?) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.to_string()),
    };
    let (Some(antes), Some(despues)) = (leer(nombre, &anterior), leer(nombre, &actual)) else {
        return Ok("\nVersiones de paquetes no disponibles: formato sin lector o archivo inválido.".into());
    };
    let mut resumen = String::new();
    let versiones = |v: &BTreeSet<String>| v.iter().cloned().collect::<Vec<_>>().join(", ");
    for n in antes.keys().chain(despues.keys()).collect::<BTreeSet<_>>() {
        let linea = match (antes.get(n), despues.get(n)) {
            (None, Some(b)) => format!("Añadido {n} {}", versiones(b)),
            (Some(a), None) => format!("Quitado {n} {}", versiones(a)),
            (Some(a), Some(b)) if a != b => format!("Cambiado {n}: {} → {}", versiones(a), versiones(b)),
            _ => continue,
        };
        resumen.push('\n');
        resumen.push_str(&linea);
    }
    if resumen.is_empty() { resumen.push_str("\nSin cambios de versiones de paquetes."); }
    Ok(resumen)
}
