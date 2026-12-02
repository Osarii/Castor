use super::Paquete;
pub fn manifiesto(p: &str) -> bool {
    let n = p.rsplit('/').next().unwrap_or(p);
    n == "package.json" || n == "Cargo.toml" || super::bloqueos::reconocido(n)
        || (n.starts_with("requirements") && n.ends_with(".txt"))
}
pub fn valido(p: &Paquete) -> bool {
    ["npm", "crates.io", "PyPI"].contains(&p.ecosistema.as_str()) && !p.nombre.is_empty() && p.nombre.len() <= 214
        && p.nombre.bytes().all(|c| c.is_ascii_alphanumeric() || b"@/._-".contains(&c))
        && (p.version == "sin-version-exacta" || version_exacta(&p.ecosistema, &p.version))
}
fn version_exacta(eco: &str, v: &str) -> bool {
    let caracteres = !v.is_empty() && v.len() <= 80 && v.starts_with(|c: char| c.is_ascii_digit())
        && v.bytes().all(|c| c.is_ascii_alphanumeric() || b".-+".contains(&c))
        && !v.ends_with(['.','-','+']);
    if eco == "PyPI" { return caracteres; }
    let principal = v.split(['-','+']).next().unwrap_or("");
    caracteres && principal.split('.').count() == 3
        && principal.split('.').all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()))
}
pub(super) fn agregar(salida: &mut Vec<Paquete>, parcial: &mut bool, eco: &str, nombre: &str, version: &str) {
    let version = if version_exacta(eco, version) { version } else { *parcial = true; "sin-version-exacta" };
    let p = Paquete { ecosistema: eco.into(), nombre: nombre.into(), version: version.into() };
    if valido(&p) { salida.push(p); } else { *parcial = true; }
}
pub fn extraer(ruta: &str, texto: &str) -> (Vec<Paquete>, bool) {
    let mut salida = vec![];
    let mut parcial = false;
    if texto.is_empty() { return (salida, false); }
    let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
    if super::bloqueos::reconocido(nombre) { return super::bloqueos::extraer(nombre, texto); }
    if ruta.ends_with("package.json") {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(texto) else { return (salida, true); };
        if !v.is_object() { return (salida, true); }
        for campo in ["dependencies", "devDependencies", "optionalDependencies", "peerDependencies"] {
            if let Some(v) = v.get(campo) {
                if let Some(o) = v.as_object() {
                    for (n,v) in o { agregar(&mut salida, &mut parcial, "npm", n, v.as_str().unwrap_or("")); }
                } else { parcial = true; }
            }
        }
    } else if ruta.ends_with("Cargo.toml") {
        let mut dependencia = false;
        for s in texto.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#')) {
            if s.starts_with('[') {
                dependencia = ["dependencies]", "dev-dependencies]", "build-dependencies]"].iter().any(|e| s.ends_with(e));
                // shortcut: TOML complejo se marca revisar; usar un parser existente cuando el motor lo incorpore.
                if s.contains("dependencies.") || s.starts_with("[[") || !s.ends_with(']') { parcial = true; }
                continue;
            }
            if dependencia {
                let Some((n,v)) = s.split_once('=') else { parcial = true; continue; };
                let v = v.trim();
                if v.starts_with(['"', '\'']) {
                    let q = v.chars().next().unwrap();
                    if let Some((ver,resto)) = v[1..].split_once(q) {
                        if !resto.trim().is_empty() && !resto.trim().starts_with('#') { parcial = true; }
                        // Cargo "1.2.3" es un rango; solo =1.2.3 fija una versión.
                        agregar(&mut salida, &mut parcial, "crates.io", n.trim().trim_matches(['"','\'']), ver.strip_prefix('=').unwrap_or(""));
                    } else { parcial = true; }
                } else { agregar(&mut salida, &mut parcial, "crates.io", n.trim().trim_matches(['"','\'']), ""); }
            }
        }
    } else {
        for s in texto.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#')) {
            let fin = s.find(|c: char| !c.is_ascii_alphanumeric() && !"._-".contains(c)).unwrap_or(s.len());
            let n = &s[..fin];
            let v = s[fin..].trim().strip_prefix("==").unwrap_or("").split('#').next().unwrap_or("").trim();
            agregar(&mut salida, &mut parcial, "PyPI", &normalizar(n), v);
        }
    }
    (salida, parcial)
}
fn normalizar(s: &str) -> String {
    let mut salida = String::new();
    for c in s.to_ascii_lowercase().chars() {
        let c = if c == '_' || c == '.' { '-' } else { c };
        if c != '-' || !salida.ends_with('-') { salida.push(c); }
    }
    salida
}
pub fn parecido(p: &Paquete) -> bool {
    let populares: &[&str] = match p.ecosistema.as_str() {
        "npm" => &["react", "react-dom", "svelte", "vite", "typescript", "lodash", "express", "axios", "next", "@tauri-apps/api"],
        "crates.io" => &["serde", "serde_json", "tokio", "reqwest", "tauri", "anyhow", "clap"],
        _ => &["requests", "numpy", "pandas", "django", "flask", "fastapi", "pillow", "urllib3"],
    };
    let normal = |s: &str| if p.ecosistema == "PyPI" { normalizar(s) } else { s.to_ascii_lowercase() };
    let nombre = normal(&p.nombre);
    if populares.iter().any(|s| nombre == normal(s)) { return false; }
    populares.iter().any(|s| distancia_uno(nombre.as_bytes(), normal(s).as_bytes()))
}
fn distancia_uno(a: &[u8], b: &[u8]) -> bool {
    if a.len().abs_diff(b.len()) > 1 { return false; }
    if a.len() == b.len() {
        let dif: Vec<_> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
        return dif.len() == 1 || (dif.len() == 2 && dif[1] == dif[0]+1 && a[dif[0]] == b[dif[1]] && a[dif[1]] == b[dif[0]]);
    }
    let (corto,largo) = if a.len() < b.len() { (a,b) } else { (b,a) };
    let i = corto.iter().zip(largo).position(|(a,b)| a != b).unwrap_or(corto.len());
    corto[i..] == largo[i+1..]
}
