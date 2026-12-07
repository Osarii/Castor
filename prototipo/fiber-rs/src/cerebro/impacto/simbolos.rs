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

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClaseDeclaracion {
    Funcion,
    Estructura,
    Tipo,
    Variable,
    Clase,
}

impl ClaseDeclaracion {
    fn desde(clase: &str) -> Option<Self> {
        match clase {
            "fn" | "function" | "def" => Some(Self::Funcion),
            "struct" | "enum" | "trait" | "interface" => Some(Self::Estructura),
            "type" => Some(Self::Tipo),
            "const" | "let" | "static" => Some(Self::Variable),
            "class" => Some(Self::Clase),
            _ => None,
        }
    }

    fn es_estructura(self) -> bool {
        matches!(self, Self::Estructura | Self::Tipo)
    }
}

pub fn analizar(p: &str, s: &str) -> Fuente {
    let es_python = p.ends_with(".py");
    let t = tokens(&script(p, s), es_python, p.ends_with(".rs"));
    let mut f = Fuente { simbolos: BTreeMap::new(), nombres: BTreeMap::new(), parcial: false };
    contar_nombres(&t, &mut f.nombres);
    if p.ends_with(".svelte") {
        contar_nombres_marcado_svelte(s, &mut f.nombres);
    }
    extraer_simbolos(&t, es_python, &mut f);
    f
}

fn contar_nombres(tokens_fuente: &[Token], nombres: &mut BTreeMap<String, usize>) {
    for token in tokens_fuente {
        if let Token::Nombre(n) = token {
            *nombres.entry(n.clone()).or_default() += 1;
        }
    }
}

fn contar_nombres_marcado_svelte(s: &str, nombres: &mut BTreeMap<String, usize>) {
    // Las expresiones del marcado también pueden consumir símbolos del script.
    let mut marcado = s.to_owned();
    for (inicio, fin) in [("<script", "</script>"), ("<style", "</style>"), ("<!--", "-->")] {
        while let Some(i) = marcado.find(inicio) {
            let Some(j) = marcado[i..].find(fin) else {
                marcado.truncate(i);
                break;
            };
            marcado.replace_range(i..i + j + fin.len(), " ");
        }
    }
    let mut nivel = 0;
    for token in tokens(&marcado, false, false) {
        match token {
            Token::Signo('{') => nivel += 1,
            Token::Signo('}') => nivel -= 1,
            Token::Nombre(n) if nivel > 0 => {
                *nombres.entry(n).or_default() += 1;
            }
            _ => {}
        }
    }
}

fn extraer_simbolos(t: &[Token], es_python: bool, f: &mut Fuente) {
    let mut linea = 1;
    let mut llaves = 0i32;
    for (i, token) in t.iter().enumerate() {
        match token {
            Token::Salto => {
                linea += 1;
                continue;
            }
            Token::Signo('{') => llaves += 1,
            Token::Signo('}') => llaves -= 1,
            _ => {}
        }
        // shortcut: declaraciones de módulo; métodos y módulos inline requieren un analizador semántico futuro.
        if llaves != 0 && !es_python {
            continue;
        }
        let Some((clase, nombre)) = detectar_declaracion(t, i) else {
            continue;
        };
        if f.simbolos.len() >= 1024 {
            f.parcial = true;
            break;
        }
        let (firma, firma_parcial) = extraer_firma(t, i, clase, es_python);
        f.parcial |= firma_parcial;
        let simbolo = Simbolo { firma, linea };
        if f.simbolos.insert(nombre.to_owned(), simbolo).is_some() {
            f.parcial = true;
        }
    }
}

fn detectar_declaracion(t: &[Token], i: usize) -> Option<(ClaseDeclaracion, &str)> {
    let Token::Nombre(clase_str) = t.get(i)? else {
        return None;
    };
    let clase = ClaseDeclaracion::desde(clase_str)?;
    let Token::Nombre(nombre) = t.get(i + 1)? else {
        return None;
    };
    if clase == ClaseDeclaracion::Variable && matches!(nombre.as_str(), "fn" | "function" | "mut") {
        return None;
    }
    Some((clase, nombre.as_str()))
}

fn modificadores_previos(t: &[Token], i: usize) -> Vec<Token> {
    // Conserva modificadores de exportación/visibilidad en la misma línea.
    let inicio = (0..i)
        .rev()
        .find(|j| matches!(t[*j], Token::Salto | Token::Signo(';' | '}' | '{')))
        .map_or(0, |j| j + 1);
    t[inicio..i]
        .iter()
        .filter(|t| !matches!(t, Token::Salto))
        .cloned()
        .collect()
}

fn extraer_firma(
    t: &[Token],
    i: usize,
    clase: ClaseDeclaracion,
    es_python: bool,
) -> (String, bool) {
    let mut firma = modificadores_previos(t, i);
    let mut parcial = false;
    let (mut parentesis, mut corchetes, mut cuerpo) = (0i32, 0i32, 0i32);

    for (paso, token) in t[i..].iter().enumerate() {
        if paso > 2048 {
            parcial = true;
            break;
        }
        if parentesis == 0 && corchetes == 0 && cuerpo == 0 {
            if termina_en_nivel_cero(token, clase, es_python, &firma) {
                break;
            }
            if matches!(token, Token::Signo('='))
                && clase == ClaseDeclaracion::Variable
                && t.get(i + paso + 1) != Some(&Token::Signo('>'))
            {
                completar_asignacion_variable(&t[i + paso + 1..], &mut firma);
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
            _ => {}
        }
        firma.push(token.clone());
        if clase == ClaseDeclaracion::Estructura
            && matches!(token, Token::Signo('}'))
            && cuerpo == 0
        {
            break;
        }
    }
    (format!("{firma:?}"), parcial)
}

fn termina_en_nivel_cero(
    token: &Token,
    clase: ClaseDeclaracion,
    es_python: bool,
    firma: &[Token],
) -> bool {
    if matches!(token, Token::Signo(';')) || (es_python && matches!(token, Token::Signo(':'))) {
        return true;
    }
    if matches!(token, Token::Signo('{'))
        && !clase.es_estructura()
        && !(clase == ClaseDeclaracion::Funcion
            && matches!(firma.last(), Some(Token::Signo(':' | '|' | '&'))))
    {
        return true;
    }
    matches!(token, Token::Salto) && clase == ClaseDeclaracion::Variable
}

fn completar_asignacion_variable(resto: &[Token], firma: &mut Vec<Token>) {
    if let Some(flecha) = buscar_flecha(resto) {
        firma.extend(resto[..flecha].iter().filter(|t| !matches!(t, Token::Salto)).cloned());
        return;
    }
    // Las anotaciones son la firma; para tipos inferidos solo distinguimos literales básicos.
    if !firma.contains(&Token::Signo(':')) {
        firma.push(Token::Nombre(tipo_literal_basico(resto.first()).into()));
    }
}

fn buscar_flecha(resto: &[Token]) -> Option<usize> {
    let mut profundidad = 0i32;
    resto
        .iter()
        .take(2048)
        .enumerate()
        .find_map(|(j, token)| {
            match token {
                Token::Signo('(' | '[') => profundidad += 1,
                Token::Signo(')' | ']') => profundidad -= 1,
                Token::Signo(';' | '{') if profundidad == 0 => return Some(Err(())),
                Token::Signo('=')
                    if profundidad == 0 && resto.get(j + 1) == Some(&Token::Signo('>')) =>
                {
                    return Some(Ok(j));
                }
                _ => {}
            }
            None
        })?
        .ok()
}

fn tipo_literal_basico(siguiente: Option<&Token>) -> &'static str {
    match siguiente {
        Some(Token::Texto(_)) => "cadena",
        Some(Token::Nombre(n)) if n == "true" || n == "false" => "booleano",
        Some(Token::Signo(c)) if c.is_ascii_digit() => "numero",
        _ => "inferido_sin_resolver",
    }
}
