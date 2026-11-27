use quimera_browser_core::extraction::{ExtractionError, ExtractionLimits, extract_html};
use url::Url;

fn url() -> Url {
    Url::parse("https://example.org/docs/page").unwrap()
}

#[test]
fn extrae_titulo_texto_y_enlaces_de_html_malformado() {
    let html = b"<title>T&iacute;tulo</title><main><h1>Hola &amp; mundo<a href='../otro'> Ir</a><script>secreto</script>";
    let page = extract_html(html, None, &url(), &ExtractionLimits::default()).unwrap();
    assert_eq!(page.title, "Título");
    assert!(page.text.contains("Hola & mundo"));
    assert!(!page.text.contains("secreto"));
    assert_eq!(page.links[0].url.as_str(), "https://example.org/otro");
    assert_eq!(page.links[0].label, "Ir");
}

#[test]
fn respeta_codificacion_de_cabecera() {
    let page = extract_html(
        b"<p>caf\xe9</p>",
        Some("text/html; charset=windows-1252"),
        &url(),
        &ExtractionLimits::default(),
    )
    .unwrap();
    assert!(page.text.contains("café"));
    assert!(!page.had_decoding_errors);
}

#[test]
fn rechaza_documentos_y_arboles_excesivos() {
    let limits = ExtractionLimits {
        max_input_bytes: 8,
        ..Default::default()
    };
    assert_eq!(
        extract_html(b"<p>demasiado</p>", None, &url(), &limits).unwrap_err(),
        ExtractionError::InputTooLarge
    );
    let limits = ExtractionLimits {
        max_nodes: 3,
        ..Default::default()
    };
    assert_eq!(
        extract_html(b"<p>a</p>", None, &url(), &limits).unwrap_err(),
        ExtractionError::TooManyNodes
    );
}
