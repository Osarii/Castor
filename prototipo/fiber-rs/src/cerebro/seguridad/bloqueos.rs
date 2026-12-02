//! Dependencias resueltas, también transitivas, sin ejecutar gestores de paquetes.
use super::{paquetes::agregar, Paquete};
use serde_json::Value;

pub(super) fn reconocido(nombre: &str) -> bool {
    matches!(nombre, "bun.lock" | "bun.lockb" | "Cargo.lock" | "package-lock.json"
        | "npm-shrinkwrap.json" | "yarn.lock" | "pnpm-lock.yaml" | "poetry.lock" | "uv.lock" | "Pipfile.lock")
}

// Bun escribe comas finales; conservar literalmente las cadenas, incluidas URLs y escapes.
fn json_bun(texto: &str) -> Result<Value, serde_json::Error> {
    let bytes = texto.as_bytes();
    let mut limpio = Vec::with_capacity(bytes.len());
    let (mut cadena, mut escape) = (false, false);
    for (i, &b) in bytes.iter().enumerate() {
        if cadena {
            if escape { escape = false; }
            else if b == b'\\' { escape = true; }
            else if b == b'"' { cadena = false; }
        } else if b == b'"' { cadena = true; }
        else if b == b',' && bytes[i + 1..].iter().find(|c| !c.is_ascii_whitespace()).is_some_and(|c| matches!(c, b'}' | b']')) {
            continue;
        }
        limpio.push(b);
    }
    serde_json::from_slice(&limpio)
}

pub(super) fn extraer(nombre: &str, texto: &str) -> (Vec<Paquete>, bool) {
    if nombre == "Cargo.lock" { return cargo(texto); }
    let bun = nombre == "bun.lock";
    if !bun && !matches!(nombre, "package-lock.json" | "npm-shrinkwrap.json") { return (vec![], true); }
    let v = if bun { json_bun(texto) } else { serde_json::from_str(texto) };
    let Ok(v) = v else { return (vec![], true); };
    let version = v["lockfileVersion"].as_u64();
    if !(if bun { matches!(version, Some(1 | 2)) } else { matches!(version, Some(2 | 3)) }) { return (vec![], true); }
    let Some(paquetes) = v["packages"].as_object() else { return (vec![], true); };
    let mut salida = vec![];
    let mut parcial = false;
    for (ruta, datos) in paquetes {
        let identidad = if bun {
            datos.as_array().and_then(|a| a.first()).and_then(Value::as_str).and_then(|s| s.rsplit_once('@'))
        } else {
            // El nombre real de un alias prevalece sobre su ruta en node_modules.
            if ruta.is_empty() { continue; }
            if datos["link"] == true { parcial = true; continue; }
            let nombre = datos["name"].as_str().or_else(|| ruta.rsplit_once("node_modules/").map(|(_, n)| n));
            nombre.zip(datos["version"].as_str())
        };
        if let Some((nombre, version)) = identidad {
            agregar(&mut salida, &mut parcial, "npm", nombre, version);
        } else { parcial = true; }
    }
    salida.dedup();
    (salida, parcial)
}

#[derive(Default)]
struct EntradaCargo { nombre: Option<String>, version: Option<String>, fuente: Option<String> }
fn guardar_cargo(e: EntradaCargo, salida: &mut Vec<Paquete>, parcial: &mut bool) {
    let (Some(nombre), Some(version)) = (e.nombre, e.version) else { *parcial = true; return; };
    match e.fuente.as_deref() {
        Some("registry+https://github.com/rust-lang/crates.io-index" | "sparse+https://index.crates.io/") =>
            agregar(salida, parcial, "crates.io", &nombre, &version),
        None => (), // Paquete del workspace o ruta local; no inventar identidad de registro.
        Some(_) => *parcial = true,
    }
}

fn cargo(texto: &str) -> (Vec<Paquete>, bool) {
    let (mut salida, mut parcial, mut version_valida) = (vec![], false, false);
    let mut entrada: Option<EntradaCargo> = None;
    let mut dependencias = false;
    // shortcut: formato canónico de Cargo.lock v3/v4; TOML extendido requiere revisión.
    for linea in texto.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#')) {
        if dependencias {
            if linea == "]" { dependencias = false; }
            else if serde_json::from_str::<String>(linea.trim_end_matches(',')).is_err() { parcial = true; }
            continue;
        }
        if linea == "[[package]]" {
            if let Some(e) = entrada.take() { guardar_cargo(e, &mut salida, &mut parcial); }
            entrada = Some(EntradaCargo::default());
            continue;
        }
        let Some((clave, valor)) = linea.split_once('=') else { parcial = true; continue; };
        let (clave, valor) = (clave.trim(), valor.trim());
        let Some(e) = entrada.as_mut() else {
            if clave == "version" && matches!(valor, "3" | "4") && !version_valida { version_valida = true; }
            else { parcial = true; }
            continue;
        };
        if clave == "dependencies" && matches!(valor, "[" | "[]") { dependencias = valor == "["; continue; }
        if clave == "checksum" {
            if serde_json::from_str::<String>(valor).is_err() { parcial = true; }
            continue;
        }
        let destino = match clave {
            "name" => &mut e.nombre, "version" => &mut e.version, "source" => &mut e.fuente,
            _ => { parcial = true; continue; }
        };
        match serde_json::from_str::<String>(valor) {
            Ok(v) if destino.is_none() => *destino = Some(v),
            _ => parcial = true,
        }
    }
    if let Some(e) = entrada { guardar_cargo(e, &mut salida, &mut parcial); }
    (salida, parcial || !version_valida || dependencias)
}
