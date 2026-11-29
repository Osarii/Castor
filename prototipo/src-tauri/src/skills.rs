//! Solo abre repositorios públicos; no instala ni ejecuta su contenido.
fn url_repositorio(autor: &str, nombre: &str) -> Result<String, String> {
    let autor_valido = !autor.is_empty() && autor.len() <= 39
        && autor.as_bytes()[0].is_ascii_alphanumeric()
        && autor.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-');
    let nombre_valido = !nombre.is_empty() && nombre.len() <= 100 && nombre != "." && nombre != ".."
        && nombre.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c));
    if !autor_valido || !nombre_valido { return Err("Repositorio de GitHub no válido.".into()); }
    Ok(format!("https://github.com/{autor}/{nombre}"))
}

#[tauri::command]
pub async fn skills_abrir_repositorio(autor: String, nombre: String) -> Result<(), String> {
    crate::auth_github::abrir_navegador(url_repositorio(&autor, &nombre)?).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permite_solo_rutas_de_repositorio() {
        assert_eq!(url_repositorio("openai", "codex").unwrap(), "https://github.com/openai/codex");
        for (autor, nombre) in [("", "repo"), ("-opcion", "repo"), ("autor", ".."),
            ("autor", "repo?token=x"), ("autor", "repo#fragmento"), ("autor", "../../x"),
            ("github.com@malicioso", "repo"), ("autor", "repo\ncomando")] {
            assert!(url_repositorio(autor, nombre).is_err());
        }
    }
}
