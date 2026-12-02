//! Reglas puras compartidas por Fiber y el puente Windows.
pub fn citar_argumento(arg: &str) -> String {
    let mut citado = String::from("\"");
    let mut barras = 0;
    for c in arg.chars() {
        if c == '\\' {
            barras += 1;
            continue;
        }
        citado.extend(std::iter::repeat('\\').take(if c == '"' { barras * 2 + 1 } else { barras }));
        citado.push(c);
        barras = 0;
    }
    citado.extend(std::iter::repeat('\\').take(barras * 2));
    citado.push('"');
    citado
}

pub fn entorno_base_windows(overrides: &[(String, String)]) -> Vec<(String, String)> {
    let permitidas = ["SystemRoot", "WINDIR", "PATH", "PATHEXT", "TEMP", "TMP", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "PROGRAMDATA"];
    let mut entorno = std::collections::BTreeMap::new();
    for clave in permitidas {
        if let Some(valor) = std::env::var_os(clave) {
            entorno.insert(clave.to_uppercase(), (clave.to_string(), valor.to_string_lossy().into_owned()));
        }
    }
    for (clave, valor) in overrides {
        entorno.insert(clave.to_uppercase(), (clave.clone(), valor.clone()));
    }
    entorno.into_values().collect()
}

pub fn bloque_entorno(overrides: &[(String, String)]) -> Vec<u16> {
    let mut bloque = Vec::new();
    for (clave, valor) in entorno_base_windows(overrides) {
        bloque.extend(format!("{clave}={valor}").encode_utf16());
        bloque.push(0);
    }
    if bloque.is_empty() { bloque.push(0); }
    bloque.push(0);
    bloque
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cita_argumentos_windows() {
        for (entrada, esperado) in [
            ("", "\"\""), ("a\tb", "\"a\tb\""), ("a b", "\"a b\""),
            ("a\"b", "\"a\\\"b\""), ("a\\\"b", "\"a\\\\\\\"b\""),
            ("C:\\ruta con espacio\\", "\"C:\\ruta con espacio\\\\\""),
        ] {
            assert_eq!(citar_argumento(entrada), esperado);
        }
    }

    #[test]
    fn bloque_saneado_termina_en_doble_nulo() {
        let bloque = bloque_entorno(&[("HOME".into(), "C:\\agente".into())]);
        assert!(bloque.ends_with(&[0, 0]));
        assert!(String::from_utf16_lossy(&bloque).contains("HOME=C:\\agente\0"));
    }
}
