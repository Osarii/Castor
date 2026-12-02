use super::*;

pub fn render_template(template: &Template, values: &Value) -> Result<String, ContractError> {
    let mut files = render_template_files(template, values)?;
    if template.repo {
        return Ok(String::new());
    }
    files
        .remove("index.html")
        .ok_or_else(|| err("ZIP_REQUIRED"))
}
pub fn rendered_template_files(
    template: &Template,
    values: &Value,
) -> Result<BTreeMap<String, Vec<u8>>, ContractError> {
    let rendered = render_template_files(template, values)?;
    let mut files = template.files.clone();
    for (path, text) in rendered {
        files.insert(path, text.into_bytes());
    }
    Ok(files
        .into_iter()
        .filter(|(path, _)| path != "plantilla.json")
        .collect())
}
pub fn render_template_files(
    template: &Template,
    values: &Value,
) -> Result<BTreeMap<String, String>, ContractError> {
    if serde_json::to_vec(values).map_or(true, |v| v.len() > RESPONSE_MAX_BYTES) {
        return Err(err("VALUES_SIZE"));
    }
    let obj = values.as_object().ok_or_else(|| err("VALUES"))?;
    if obj.len() != template.fields.len() || obj.keys().any(|k| !template.fields.contains_key(k)) {
        return Err(err("VALUES_KEYS"));
    }
    for (name, spec) in &template.fields {
        if let Some(item) = &spec.item {
            let values = obj
                .get(name)
                .and_then(Value::as_array)
                .ok_or_else(|| err("VALUES_TYPE"))?;
            if values.len() > spec.max_items {
                return Err(err("VALUES_LIST"));
            }
            for value in values {
                let map = value.as_object().ok_or_else(|| err("VALUES_LIST"))?;
                if map.len() != item.len() || map.keys().any(|k| !item.contains_key(k)) {
                    return Err(err("VALUES_KEYS"));
                }
                for (key, f) in item {
                    let text = map
                        .get(key)
                        .and_then(Value::as_str)
                        .ok_or_else(|| err("VALUES_TYPE"))?;
                    if text.chars().count() > f.max || text.chars().any(char::is_control) {
                        return Err(err("VALUES_TEXT"));
                    }
                }
            }
        } else {
            let text = obj
                .get(name)
                .and_then(Value::as_str)
                .ok_or_else(|| err("VALUES_TYPE"))?;
            if text.chars().count() > spec.max
                || text.chars().any(char::is_control)
                || text.contains("{{")
            {
                return Err(err("VALUES_TEXT"));
            }
        }
    }
    let mut rendered = BTreeMap::new();
    for (path, raw) in &template.files {
        if (!template.repo && !is_text(path))
            || (template.repo && !template.campos_en.contains(path))
        {
            continue;
        }
        let mut result = String::from_utf8(raw.clone()).map_err(|_| err("UTF8"))?;
        for (name, field) in &template.fields {
            if let Some(item) = &field.item {
                if result.contains(&format!("{{{{#{name}}}}}")) {
                    result = render_list(
                        &result,
                        name,
                        item,
                        obj.get(name).and_then(Value::as_array).unwrap(),
                        path,
                    )?;
                }
            } else if result.contains(&format!("{{{{{name}}}}}")) {
                result = replace_scalar(path, &result, name, obj[name].as_str().unwrap())?;
            }
        }
        result = result
            .replace("{{@abre}}", "{{")
            .replace("{{@cierra}}", "}}");
        if !template.repo {
            validate_output(&result, path, &template.permite_externos)?;
        }
        rendered.insert(path.clone(), result);
    }
    Ok(rendered)
}
fn render_list(
    source: &str,
    name: &str,
    fields: &BTreeMap<String, TemplateField>,
    values: &[Value],
    path: &str,
) -> Result<String, ContractError> {
    let open = format!("{{{{#{name}}}}}");
    let close = format!("{{{{/{}}}}}", name);
    let start = source.find(&open).ok_or_else(|| err("MARKERS"))?;
    let end = source[start + open.len()..]
        .find(&close)
        .map(|p| start + open.len() + p)
        .ok_or_else(|| err("MARKERS"))?;
    let body = &source[start + open.len()..end];
    // `{{@sep}}` splits the body: the text after it is emitted only between items.
    let (item_body, separator) = body.split_once("{{@sep}}").unwrap_or((body, ""));
    let mut joined = String::new();
    for (index, value) in values.iter().enumerate() {
        let mut row = item_body.to_string();
        for key in fields.keys() {
            row = replace_scalar(path, &row, key, value[key].as_str().unwrap())?;
        }
        joined.push_str(&row);
        if index + 1 < values.len() {
            joined.push_str(separator);
        }
    }
    Ok(format!(
        "{}{}{}",
        &source[..start],
        joined,
        &source[end + close.len()..]
    ))
}
fn escape_code_string(
    quote: Option<u8>,
    after: Option<u8>,
    text: &str,
) -> Result<String, ContractError> {
    if quote != after || !matches!(quote, Some(b'\"' | b'\'' | b'`')) {
        return Err(err("MARKERS_CONTEXT"));
    }
    Ok(match quote.unwrap() {
        b'\"' => {
            let json = serde_json::to_string(text).unwrap();
            json[1..json.len() - 1].replace('<', "\\u003c")
        }
        b'\'' => text
            .replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('<', "\\u003c"),
        b'`' => text
            .replace('\\', "\\\\")
            .replace('`', "\\`")
            .replace("${", "\\${")
            .replace('<', "\\u003c"),
        _ => unreachable!(),
    })
}
fn replace_scalar(
    path: &str,
    source: &str,
    name: &str,
    text: &str,
) -> Result<String, ContractError> {
    let marker = format!("{{{{{name}}}}}");
    let mut out = String::new();
    let mut rest = source;
    while let Some(at) = rest.find(&marker) {
        out.push_str(&rest[..at]);
        let escaped = if is_code_string_file(path) {
            escape_code_string(
                out.as_bytes().last().copied(),
                rest.get(at + marker.len()..)
                    .and_then(|tail| tail.as_bytes().first())
                    .copied(),
                text,
            )?
        } else if path.ends_with(".html") || path.ends_with(".svg") {
            escape_html(text)
        } else {
            return Err(err("MARKERS_CONTEXT"));
        };
        out.push_str(&escaped);
        rest = &rest[at + marker.len()..];
    }
    out.push_str(rest);
    Ok(out)
}
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Rust port of validarHtmlLibre: rejects executable HTML/CSS and unapproved tags/attributes.
pub fn validate_html(html: &str) -> Result<(), ContractError> {
    let lower = decodificar_referencias(html).to_ascii_lowercase();
    let sin_controles: String = lower.chars().filter(|c| !matches!(c, '\t' | '\r' | '\n')).collect();
    if ["javascript:", "vbscript:"].iter().any(|esquema| sin_controles.contains(esquema)) {
        return Err(err("HTML_LOCK"));
    }
    for forbidden in [
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "<svg",
        "<link",
        "javascript:",
        "vbscript:",
        "@import",
        "url(",
        "expression(",
        "-moz-binding",
        "behavior:",
    ] {
        if lower.contains(forbidden) {
            return Err(err("HTML_LOCK"));
        }
    }
    if lower.contains("<style")
        && (lower.contains("\\")
            || lower.contains('<')
                && lower.matches("<style").count() != lower.matches("</style").count())
    {
        return Err(err("HTML_LOCK"));
    }
    for tag in lower.split('<').skip(1) {
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c == '>' || c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("");
        if name.starts_with('!') || name.is_empty() {
            continue;
        }
        if ![
            "a", "article", "button", "div", "footer", "form", "h1", "h2", "h3", "header", "input",
            "ul", "ol", "li", "img", "br", "label", "main", "nav", "p", "section", "span",
            "textarea", "html", "head", "body", "meta", "title", "style",
        ]
        .contains(&name)
        {
            return Err(err("HTML_LOCK"));
        }
        if tag.split(|c: char| c.is_ascii_whitespace() || c == '/').any(|a| a.starts_with("on"))
            || (name == "meta" && tag.contains("http-equiv"))
        {
            return Err(err("HTML_LOCK"));
        }
    }
    Ok(())
}

// shortcut: referencias relevantes; usar un parser HTML con lista blanca cuando exista en el motor.
fn decodificar_referencias(html: &str) -> String {
    let mut salida = String::with_capacity(html.len());
    let mut resto = html;
    while let Some(pos) = resto.find('&') {
        salida.push_str(&resto[..pos]);
        resto = &resto[pos + 1..];
        let numero = resto.strip_prefix('#').map(|s| {
            let (base, s) = if s.starts_with(['x', 'X']) { (16, &s[1..]) } else { (10, s) };
            let n = s.bytes().take_while(|b| if base == 16 { b.is_ascii_hexdigit() } else { b.is_ascii_digit() }).count();
            let valor = u32::from_str_radix(&s[..n], base).ok().and_then(char::from_u32);
            (valor, resto.len() - s.len() + n)
        });
        let referencia = numero.or_else(|| {
            [("colon;", ':'), ("Tab;", '\t'), ("NewLine;", '\n')].into_iter()
                .find_map(|(nombre, c)| resto.starts_with(nombre).then_some((Some(c), nombre.len())))
        });
        if let Some((Some(c), n)) = referencia {
            salida.push(c);
            resto = &resto[n..];
            resto = resto.strip_prefix(';').unwrap_or(resto);
        } else { salida.push('&'); }
    }
    salida.push_str(resto);
    salida
}

#[cfg(test)]
mod seguridad_tests {
    use super::*;
    #[test]
    fn literales_no_pueden_cerrar_script() {
        for quote in [b'"', b'\'', b'`'] {
            let salida = escape_code_string(Some(quote), Some(quote), "</SCRIPT>${x}").unwrap();
            assert!(!salida.contains('<'));
            assert!(salida.starts_with("\\u003c/SCRIPT>"));
        }
    }
    #[test]
    fn bloquea_evasiones_html() {
        for html in ["<img/onerror=alert(1)>", "<button\tonclick=x>",
            "<a href='java&#x73;cript&colon;alert(1)'>x</a>",
            "<a href='&#106avascript:alert(1)'>x</a>",
            "<a href='java&Tab;script:alert(1)'>x</a>",
            "<meta http-equiv='refresh' content='0;url=https://otro'>"] {
            assert!(validate_html(html).is_err(), "{html}");
        }
        assert!(validate_html("<p>Texto <a href='https://ejemplo.com'>enlace</a></p>").is_ok());
    }
}
