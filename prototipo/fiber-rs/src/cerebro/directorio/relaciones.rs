//! Analizador léxico acotado: referencias locales explícitas, sin ejecutar resolutores ni código.
use std::collections::BTreeSet;
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token { Nombre(String), Texto(String), Signo(char), Salto }
pub(crate) fn tokens(s: &str, python: bool, rust: bool) -> Vec<Token> {
    let c: Vec<_> = s.chars().collect();
    let mut t = vec![];
    let mut i = 0;
    while i < c.len() {
        let a = c[i];
        if (python && a == '#') || (a == '/' && c.get(i + 1) == Some(&'/')) {
            while i < c.len() && c[i] != '\n' { i += 1; }
        } else if a == '/' && c.get(i + 1) == Some(&'*') {
            i += 2; let mut nivel = 1;
            while i < c.len() && nivel > 0 {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') { nivel += 1; i += 2; }
                else if c[i] == '*' && c.get(i + 1) == Some(&'/') { nivel -= 1; i += 2; }
                else { if c[i] == '\n' { t.push(Token::Salto); } i += 1; }
            }
        } else if rust && a == '\'' && c.get(i + 1).is_some_and(|c| c.is_alphabetic() || *c == '_')
            && c.get(i + 2) != Some(&'\'') {
            // Lifetime Rust, no una cadena que absorba el resto de la firma.
            t.push(Token::Signo(a)); i += 1;
        } else if a == '\'' || a == '"' || a == '`' {
            let inicio = i;
            let triple = python && c.get(i + 1) == Some(&a) && c.get(i + 2) == Some(&a);
            i += if triple { 3 } else { 1 };
            let mut texto = String::new();
            while i < c.len() {
                if c[i] == a && (!triple || (c.get(i + 1) == Some(&a) && c.get(i + 2) == Some(&a))) {
                    i += if triple { 3 } else { 1 }; break;
                }
                if !triple && a != '`' && c[i] == '\n' { break; }
                if c[i] == '\\' { i += 1; if i < c.len() { texto.push(c[i]); i += 1; } }
                else { texto.push(c[i]); i += 1; }
            }
            t.push(Token::Texto(texto));
            t.extend(c[inicio..i].iter().filter(|c| **c == '\n').map(|_| Token::Salto));
        } else if a.is_alphabetic() || a == '_' || a == '$' {
            let inicio = i; i += 1;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '$') { i += 1; }
            t.push(Token::Nombre(c[inicio..i].iter().collect()));
        } else {
            if a == '\n' { t.push(Token::Salto); }
            else if !a.is_whitespace() { t.push(Token::Signo(a)); }
            i += 1;
        }
    }
    t
}
fn nombre(t: Option<&Token>, n: &str) -> bool { matches!(t, Some(Token::Nombre(s)) if s == n) }
fn normalizar(p: &str) -> Option<String> {
    let mut partes = vec![];
    for c in p.split('/') {
        match c { "" | "." => {}, ".." => { partes.pop()?; }, _ => partes.push(c) }
    }
    Some(partes.join("/"))
}
fn padre(p: &str) -> &str { p.rsplit_once('/').map(|(p, _)| p).unwrap_or("") }
fn encontrar(base: &str, extensiones: &[&str], archivos: &[String]) -> Option<String> {
    let base = normalizar(base)?;
    extensiones.iter().map(|e| format!("{base}{e}")).find(|p| archivos.binary_search(p).is_ok())
}
fn ts(p: &str, destino: &str, archivos: &[String]) -> Option<String> {
    let base = if destino.starts_with('.') { format!("{}/{destino}", padre(p)) }
    else if let Some(d) = destino.strip_prefix("$lib/") { format!("{}/lib/{d}", raiz_src(p)) }
    else { let d = destino.strip_prefix("@/")?; format!("{}/{d}", raiz_src(p)) };
    let base = base.strip_suffix(".js").or_else(|| base.strip_suffix(".jsx")).unwrap_or(&base);
    encontrar(base, &["", ".ts", ".tsx", ".svelte", "/index.ts", "/index.tsx"], archivos)
}
fn raiz_src(p: &str) -> String {
    p.rfind("/src/").map(|i| p[..i + 4].into()).unwrap_or_else(|| "src".into())
}
fn base_mod(p: &str) -> String {
    let nombre = p.rsplit('/').next().unwrap_or(p);
    if ["lib.rs", "main.rs", "mod.rs"].contains(&nombre) { padre(p).into() }
    else { p.trim_end_matches(".rs").into() }
}
fn rust(p: &str, referencia: &[String], archivos: &[String], modulo: bool) -> Option<String> {
    let mut partes = referencia.to_vec();
    let mut base = base_mod(p);
    if !modulo {
        if partes.first().is_some_and(|s| s == "crate") {
            partes.remove(0);
            let mut dir = padre(p);
            loop {
                if archivos.iter().any(|a| a == &format!("{dir}/lib.rs") || a == &format!("{dir}/main.rs")) { base = dir.into(); break; }
                if dir.is_empty() { return None; } dir = padre(dir);
            }
        } else if partes.first().is_some_and(|s| s == "self") { partes.remove(0); }
        else if !partes.first().is_some_and(|s| s == "super") {
            // Rust 2018 también admite rutas locales desde la raíz de la crate.
            let mut r = vec!["crate".into()]; r.extend(partes);
            return rust(p, &r, archivos, false);
        }
        while partes.first().is_some_and(|s| s == "super") { partes.remove(0); base = padre(&base).into(); }
    }
    // El sufijo puede ser un símbolo importado; el prefijo más largo identifica su módulo.
    let solo_modulo = partes.is_empty();
    while !partes.is_empty() {
        if let Some(r) = encontrar(&format!("{base}/{}", partes.join("/")), &[".rs", "/mod.rs"], archivos) { return Some(r); }
        partes.pop();
    }
    if solo_modulo { encontrar(&base, &[".rs", "/mod.rs", "/lib.rs", "/main.rs"], archivos) } else { None }
}
fn usos(t: &[Token], i: &mut usize, prefijo: Vec<String>, salida: &mut Vec<Vec<String>>, profundidad: usize, limitado: &mut bool) {
    if profundidad >= 32 || salida.len() >= 1024 { *limitado = true; *i = t.len(); return; }
    let mut ruta = prefijo.clone();
    while *i < t.len() {
        match &t[*i] {
            Token::Nombre(n) if n == "as" => {
                salida.push(ruta); *i += 1;
                while *i < t.len() && !matches!(t[*i], Token::Signo(',' | '}' | ';')) { *i += 1; }
                return;
            }
            Token::Nombre(n) => {
                if ruta.len() >= 64 { *limitado = true; *i = t.len(); return; }
                ruta.push(n.clone()); *i += 1;
            }
            Token::Signo('{') => {
                *i += 1;
                while *i < t.len() && t[*i] != Token::Signo('}') {
                    usos(t, i, ruta.clone(), salida, profundidad + 1, limitado);
                    if t.get(*i) == Some(&Token::Signo(',')) { *i += 1; } else { break; }
                }
                if t.get(*i) == Some(&Token::Signo('}')) { *i += 1; }
                return;
            }
            Token::Signo(',' | '}' | ';') => { salida.push(ruta); return; }
            Token::Signo('*') => { salida.push(ruta); *i += 1; return; }
            _ => { *i += 1; }
        }
    }
    salida.push(ruta);
}
fn python(p: &str, destino: &str, archivos: &[String]) -> Option<String> {
    let puntos = destino.chars().take_while(|c| *c == '.').count();
    let modulo = destino[puntos..].replace('.', "/");
    if puntos > 0 {
        let mut base = padre(p);
        for _ in 1..puntos { if base.is_empty() { return None; } base = padre(base); }
        return encontrar(&format!("{base}/{modulo}"), &[".py", "/__init__.py"], archivos);
    }
    let src = raiz_src(p);
    encontrar(&modulo, &[".py", "/__init__.py"], archivos)
        .or_else(|| encontrar(&format!("{src}/{modulo}"), &[".py", "/__init__.py"], archivos))
        .or_else(|| encontrar(&format!("{}/{modulo}", padre(p)), &[".py", "/__init__.py"], archivos))
}
pub(crate) fn extraer(p: &str, texto: &str, archivos: &[String]) -> (Vec<(String, String)>, usize, bool) {
    let python_fuente = p.ends_with(".py");
    let texto = if p.ends_with(".svelte") {
        let mut scripts = String::new(); let mut resto = texto;
        while let Some(i) = resto.find("<script") {
            let Some(fin) = resto[i..].find('>') else { break; };
            resto = &resto[i + fin + 1..];
            let Some(fin) = resto.find("</script>") else { break; };
            scripts.push_str(&resto[..fin]); scripts.push('\n'); resto = &resto[fin + 9..];
        }
        scripts
    } else { texto.into() };
    let t = tokens(&texto, python_fuente, p.ends_with(".rs"));
    let mut enlaces = BTreeSet::new(); let mut faltantes = 0; let mut limitado = false;
    let mut agregar = |r: Option<String>, tipo: &str| {
        if let Some(r) = r { if r != p { enlaces.insert((r, tipo.to_owned())); } }
        else { faltantes += 1; }
    };
    let mut i = 0;
    while i < t.len() {
        if p.ends_with(".rs") {
            if nombre(t.get(i), "mod") && matches!(t.get(i + 2), Some(Token::Signo(';'))) {
                if let Some(Token::Nombre(n)) = t.get(i + 1) { agregar(rust(p, std::slice::from_ref(n), archivos, true), "mod"); }
            } else if nombre(t.get(i), "use") {
                i += 1; let mut rutas = vec![]; usos(&t, &mut i, vec![], &mut rutas, 0, &mut limitado);
                for r in rutas { agregar(rust(p, &r, archivos, false), "use"); }
            }
        } else if python_fuente && (nombre(t.get(i), "from") || nombre(t.get(i), "import")) {
            let desde = nombre(t.get(i), "from"); i += 1;
            let mut destino = String::new();
            while i < t.len() {
                match &t[i] {
                    Token::Nombre(n) if n == "as" && !desde => { i += 2; continue; }
                    Token::Nombre(n) if n == "import" || n == "as" => break,
                    Token::Nombre(n) => destino.push_str(n),
                    Token::Signo('.') => destino.push('.'),
                    Token::Signo(',') if !desde => { agregar(python(p, &destino, archivos), "import"); destino.clear(); }
                    _ => break,
                }
                i += 1;
            }
            agregar(python(p, &destino, archivos), "import");
            if desde && nombre(t.get(i), "import") {
                i += 1;
                // «from . import modulo» y módulos de un paquete, además de su __init__.
                while i < t.len() && !matches!(t[i], Token::Salto | Token::Signo(';')) {
                    if nombre(t.get(i), "as") { i += 2; continue; }
                    if let Token::Nombre(n) = &t[i] {
                        let separador = if destino.ends_with('.') { "" } else { "." };
                        if let Some(r) = python(p, &format!("{destino}{separador}{n}"), archivos) { agregar(Some(r), "import"); }
                    }
                    i += 1;
                }
            }
        } else if !python_fuente && (nombre(t.get(i), "import") || nombre(t.get(i), "export")) {
            let inicio = i; i += 1;
            if let Some(Token::Texto(s)) = t.get(i) { agregar(ts(p, s, archivos), "import"); }
            else if t.get(i) == Some(&Token::Signo('(')) {
                if let Some(Token::Texto(s)) = t.get(i + 1) { agregar(ts(p, s, archivos), "import"); }
            } else {
                while i < t.len() && i - inicio < 200 && !matches!(t[i], Token::Signo(';')) {
                    if nombre(t.get(i), "from") {
                        if let Some(Token::Texto(s)) = t.get(i + 1) { agregar(ts(p, s, archivos), "import"); }
                        break;
                    }
                    if i > inicio + 1 && (nombre(t.get(i), "import") || nombre(t.get(i), "export")) { i -= 1; break; }
                    i += 1;
                }
            }
        }
        i += 1;
    }
    (enlaces.into_iter().collect(), faltantes, limitado)
}
