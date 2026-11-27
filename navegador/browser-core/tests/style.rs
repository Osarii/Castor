use quimera_browser_core::{
    dom::{DomLimits, NodeKind, parse_html},
    style::{Color, Display, StyleSheet, compute_styles, compute_styles_at_width},
};
use url::Url;

fn document(html: &str) -> quimera_browser_core::dom::Document {
    parse_html(
        html.as_bytes(),
        None,
        Url::parse("https://example.org/").unwrap(),
        &DomLimits::default(),
    )
    .unwrap()
}

fn element_index(document: &quimera_browser_core::dom::Document, tag: &str) -> usize {
    document
        .nodes()
        .iter()
        .position(|node| matches!(&node.kind, NodeKind::Element { name, .. } if name == tag))
        .unwrap()
}

#[test]
fn cascada_especificidad_inline_y_herencia() {
    let doc = document("<p id='x' class='notice' style='color: #0f0'><span>Texto</span></p>");
    let sheet = StyleSheet::parse(
        "p { color: #123456; font-size: 18px } .notice { color: red } #x { color: blue }",
        4096,
        10,
    );
    assert_eq!(sheet.rule_count(), 3);
    let styles = compute_styles(&doc, &sheet);
    let p = &styles[element_index(&doc, "p")];
    assert_eq!(p.color, Color(0, 255, 0));
    assert_eq!(p.font_size_px, 18);
    assert_eq!(p.display, Display::Block);
    let span = &styles[element_index(&doc, "span")];
    assert_eq!(span.color, p.color);
    assert_eq!(span.font_size_px, p.font_size_px);
}

#[test]
fn orden_y_valores_invalidos_no_rompen_estilo() {
    let doc = document(
        "<p class='x' style='padding: 6px; background-color: #abc'>Hola</p><script>oculto</script>",
    );
    let sheet = StyleSheet::parse(
        ".x { color: red; margin: -2px } .x { color: blue; display: block; unknown: 9 }",
        4096,
        10,
    );
    let styles = compute_styles(&doc, &sheet);
    let p = &styles[element_index(&doc, "p")];
    assert_eq!(p.color, Color(0, 0, 255));
    assert_eq!(p.margin_px, 0);
    assert_eq!(p.padding_px, 6);
    assert_eq!(p.background, Some(Color(170, 187, 204)));
    assert_eq!(styles[element_index(&doc, "script")].display, Display::None);
}

#[test]
fn hoja_excesiva_se_ignora() {
    let sheet = StyleSheet::parse("p { color: red }", 4, 10);
    assert_eq!(sheet.rule_count(), 0);
}

#[test]
fn hoja_style_del_documento_se_aplica() {
    let doc = document("<style>p { color: red }</style><p>Hola</p>");
    let sheet = StyleSheet::from_document(&doc, 4096, 10);
    assert_eq!(sheet.rule_count(), 1);
    let styles = compute_styles(&doc, &sheet);
    assert_eq!(styles[element_index(&doc, "p")].color, Color(255, 0, 0));
}

#[test]
fn css_media_bordes_y_dimensiones() {
    let doc = document("<div class='box'>contenido</div>");
    let sheet = StyleSheet::parse(
        ".box { border: 2px solid black; width: 300px; height: 80px; width: -1px } @media (max-width: 700px) { .box { width: 240px; border-width: 4px } } @media (min-width: 900px) { .box { height: 120px } }",
        4096,
        10,
    );
    let index = element_index(&doc, "div");
    let narrow = compute_styles_at_width(&doc, &sheet, 600);
    assert_eq!(narrow[index].width_px, Some(240));
    assert_eq!(narrow[index].height_px, Some(80));
    assert_eq!(narrow[index].border_width_px, 4);
    let wide = compute_styles_at_width(&doc, &sheet, 1000);
    assert_eq!(wide[index].width_px, Some(300));
    assert_eq!(wide[index].height_px, Some(120));
    assert_eq!(wide[index].border_width_px, 2);
    assert!(sheet.rule_count() <= 10);
}
