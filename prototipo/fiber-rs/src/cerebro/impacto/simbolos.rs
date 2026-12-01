//! Firmas léxicas; no ejecuta analizadores, macros ni resolutores del proyecto.
use super::super::directorio::relaciones::{tokens, Token};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq)]
pub struct Simbolo { pub firma: String, pub linea: u32 }
pub struct Fuente {
    pub simbolos: BTreeMap<String, Simbolo>,
    pub nombres: BTreeMap<String, usize>,
    pub parcial: bool,
}

fn script(p: &str, s: &str) -> String {
    if !p.ends_with(".svelte") { return s.into(); }
    let mut salida = String::new();
    let mut resto = s;
    while let Some(i) = resto.find("<script") {
        let Some(fin) = resto[i..].find('>') else { break; };
        let inicio = i + fin + 1;
        salida.extend(resto[..inicio].chars().filter(|c| *c == '\n'));
        resto = &resto[inicio..];
        let Some(fin) = resto.find("</script>") else { break; };
        salida.push_str(&resto[..fin]);
        resto = &resto[fin..];
    }
    salida
}

pub fn analizar(p: &str, s: &str) -> Fuente {
    let t = tokens(&script(p, s), p.ends_with(".py"), p.ends_with(".rs"));
    let mut f = Fuente { simbolos: BTreeMap::new(), nombres: BTreeMap::new(), parcial: false };
    for token in &t {
        if let Token::Nombre(n) = token { *f.nombres.entry(n.clone()).or_default() += 1; }
    }
    if p.ends_with(".svelte") {
        // Las expresiones del marcado también pueden consumir símbolos del script.
        let mut marcado = s.to_owned();
        for (inicio, fin) in [("<script", "</script>"), ("<style", "</style>"), ("<!--", "-->")] {
            while let Some(i) = marcado.find(inicio) {
                let Some(j) = marcado[i..].find(fin) else { marcado.truncate(i); break; };
                marcado.replace_range(i..i + j + fin.len(), " ");
            }
        }
        let mut nivel = 0;
        for token in tokens(&marcado, false, false) {
            match token {
                Token::Signo('{') => nivel += 1,
                Token::Signo('}') => nivel -= 1,
                Token::Nombre(n) if nivel > 0 => { *f.nombres.entry(n).or_default() += 1; },
                _ => {},
            }
        }
    }
    let mut linea = 1;
    let mut llaves = 0i32;
    for (i, token) in t.iter().enumerate() {
        match token {
            Token::Salto => { linea += 1; continue; },
            Token::Signo('{') => llaves += 1,
            Token::Signo('}') => llaves -= 1,
            _ => {},
        }
        // shortcut: declaraciones de módulo; métodos y módulos inline requieren un analizador semántico futuro.
        if llaves != 0 && !p.ends_with(".py") { continue; }
        let Token::Nombre(clase) = token else { continue; };
        let funcion = matches!(clase.as_str(), "fn" | "function" | "def");
        let estructura = matches!(clase.as_str(), "struct" | "enum" | "trait" | "interface" | "type");
        let variable = matches!(clase.as_str(), "const" | "let" | "static");
        if !funcion && !estructura && !variable && clase != "class" { continue; }
        let Some(Token::Nombre(n)) = t.get(i + 1) else { continue; };
        if variable && matches!(n.as_str(), "fn" | "function" | "mut") { continue; }
        if f.simbolos.len() >= 1024 { f.parcial = true; break; }
        let mut firma = vec![];
        // Conserva modificadores de exportación/visibilidad en la misma línea.
        let inicio = (0..i).rev().find(|j| matches!(t[*j], Token::Salto | Token::Signo(';' | '}' | '{'))).map_or(0, |j| j + 1);
        firma.extend(t[inicio..i].iter().filter(|t| !matches!(t, Token::Salto)).cloned());
        let mut parentesis = 0i32;
        let mut corchetes = 0i32;
        let mut cuerpo = 0i32;
        for (paso, token) in t[i..].iter().enumerate() {
            if paso > 2048 { f.parcial = true; break; }
            if parentesis == 0 && corchetes == 0 && cuerpo == 0 {
                if matches!(token, Token::Signo(';' )) || (p.ends_with(".py") && matches!(token, Token::Signo(':'))) { break; }
                if matches!(token, Token::Signo('{')) && !estructura
                    && !(funcion && matches!(firma.last(), Some(Token::Signo(':' | '|' | '&')))) { break; }
                if matches!(token, Token::Salto) && variable { break; }
                if matches!(token, Token::Signo('=')) && variable && t.get(i + paso + 1) != Some(&Token::Signo('>')) {
                    let resto = &t[i + paso + 1..];
                    let mut profundidad = 0i32;
                    let flecha = resto.iter().take(2048).enumerate().find_map(|(j, token)| {
                        match token {
                            Token::Signo('(' | '[') => profundidad += 1,
                            Token::Signo(')' | ']') => profundidad -= 1,
                            Token::Signo(';' | '{') if profundidad == 0 => return Some(Err(())),
                            Token::Signo('=') if profundidad == 0 && resto.get(j + 1) == Some(&Token::Signo('>')) => return Some(Ok(j)),
                            _ => {},
                        }
                        None
                    });
                    if let Some(Ok(flecha)) = flecha {
                        firma.extend(resto[..flecha].iter().filter(|t| !matches!(t, Token::Salto)).cloned());
                        break;
                    }
                    // Las anotaciones son la firma; para tipos inferidos solo distinguimos literales básicos.
                    if !firma.contains(&Token::Signo(':')) {
                        let siguiente = t.get(i + paso + 1);
                        firma.push(Token::Nombre(match siguiente {
                            Some(Token::Texto(_)) => "cadena",
                            Some(Token::Nombre(n)) if n == "true" || n == "false" => "booleano",
                            Some(Token::Signo(c)) if c.is_ascii_digit() => "numero",
                            _ => "inferido_sin_resolver",
                        }.into()));
                    }
                    break;
                }
            }
            match token {
                Token::Signo('(') => parentesis += 1,
                Token::Signo(')') => parentesis -= 1,
                Token::Signo('[') => corchetes += 1,
                Token::Signo(']') => corchetes -= 1,
                Token::Signo('{') => cuerpo += 1,
                Token::Signo('}') => cuerpo -= 1,
                Token::Salto => continue,
                _ => {},
            }
            firma.push(token.clone());
            if estructura && clase != "type" && matches!(token, Token::Signo('}')) && cuerpo == 0 { break; }
        }
        let simbolo = Simbolo { firma: format!("{firma:?}"), linea };
        if f.simbolos.insert(n.clone(), simbolo).is_some() { f.parcial = true; }
    }
    f
}
