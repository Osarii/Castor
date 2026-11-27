use quimera_browser_core::{
    dom::{DomLimits, parse_html},
    layout::{
        LayoutError, LayoutLimits, PaintCommand, PaintKind, PaintList, PaintRect, layout_document,
    },
    style::{StyleSheet, compute_styles},
};
use url::Url;

fn layout(
    html: &str,
    width: f32,
    limits: &LayoutLimits,
) -> Result<quimera_browser_core::layout::Layout, LayoutError> {
    let document = parse_html(
        html.as_bytes(),
        None,
        Url::parse("https://example.org/").unwrap(),
        &DomLimits::default(),
    )
    .unwrap();
    let sheet = StyleSheet::from_document(&document, 4096, 100);
    let styles = compute_styles(&document, &sheet);
    layout_document(&document, &styles, width, limits)
}

#[test]
fn hit_test_enlace_superpuesto() {
    let base = Url::parse("https://example.org/").unwrap();
    let first = base.join("primero").unwrap();
    let second = base.join("segundo").unwrap();
    let rect = PaintRect {
        x: 10.0,
        y: 10.0,
        width: 40.0,
        height: 20.0,
    };
    let paints = PaintList {
        commands: vec![
            PaintCommand::Text {
                rect,
                content: "primero".into(),
                color: quimera_browser_core::style::Color(0, 0, 0),
                font_size_px: 16,
                link: Some(first),
            },
            PaintCommand::Text {
                rect: PaintRect {
                    x: 20.0,
                    y: 10.0,
                    width: 40.0,
                    height: 20.0,
                },
                content: "segundo".into(),
                color: quimera_browser_core::style::Color(0, 0, 0),
                font_size_px: 16,
                link: Some(second.clone()),
            },
        ],
    };
    assert_eq!(paints.hit_test_link(25.0, 15.0), Some(&second));
    assert_eq!(paints.hit_test_link(12.0, 15.0).unwrap().path(), "/primero");
    assert_eq!(paints.hit_test_link(f32::NAN, 15.0), None);
}

#[test]
fn resize_refluye_texto_y_oculta_scripts() {
    let html = "<style>p { color: #123456 }</style><main><p>Una frase larga con varias palabras para probar el ajuste de líneas</p><script>secreto</script></main>";
    let wide = layout(html, 400.0, &LayoutLimits::default()).unwrap();
    let narrow = layout(html, 100.0, &LayoutLimits::default()).unwrap();
    assert!(narrow.height > wide.height);
    assert!(wide.boxes.iter().any(|item| matches!(&item.kind, PaintKind::Text { content, .. } if content.contains("Una frase"))));
    assert!(!narrow.boxes.iter().any(
        |item| matches!(&item.kind, PaintKind::Text { content, .. } if content.contains("secreto"))
    ));
}

#[test]
fn fondo_y_padding_producen_caja() {
    let page = layout(
        "<p style='background-color: #abc; padding: 8px'>Hola</p>",
        300.0,
        &LayoutLimits::default(),
    )
    .unwrap();
    let background = page
        .boxes
        .iter()
        .find(|item| matches!(item.kind, PaintKind::Background(_)))
        .unwrap();
    let text = page
        .boxes
        .iter()
        .find(|item| matches!(item.kind, PaintKind::Text { .. }))
        .unwrap();
    assert!(background.height > text.height);
    assert!(text.x > background.x);
}

#[test]
fn limites_de_cajas_y_altura_detienen_layout() {
    let limits = LayoutLimits {
        max_boxes: 1,
        ..Default::default()
    };
    assert_eq!(
        layout("<p>Uno</p><p>Dos</p>", 100.0, &limits).err(),
        Some(LayoutError::TooManyBoxes)
    );
    let limits = LayoutLimits {
        max_height: 10.0,
        ..Default::default()
    };
    assert_eq!(
        layout("<p>Una frase</p>", 100.0, &limits).err(),
        Some(LayoutError::TooTall)
    );
}

#[test]
fn layout_inline_y_resize_estable() {
    let html = "<main style='width: 240px; border: 2px solid black; padding: 4px'><p>Antes <span>texto inline</span> después y una frase suficientemente larga para reflujo por ancho.</p></main>";
    let wide = layout(html, 400.0, &LayoutLimits::default()).unwrap();
    let narrow = layout(html, 160.0, &LayoutLimits::default()).unwrap();
    let wide_text: Vec<_> = wide
        .boxes
        .iter()
        .filter_map(|item| match &item.kind {
            PaintKind::Text { content, .. } => {
                Some((content.as_str(), item.x, item.y, item.width, item.height))
            }
            _ => None,
        })
        .collect();
    let narrow_text: Vec<_> = narrow
        .boxes
        .iter()
        .filter_map(|item| match &item.kind {
            PaintKind::Text { content, .. } => {
                Some((content.as_str(), item.x, item.y, item.width, item.height))
            }
            _ => None,
        })
        .collect();
    // Inline fragments retain DOM ownership for Design Mode while sharing a line.
    let before = wide_text
        .iter()
        .find(|(text, ..)| text.contains("Antes"))
        .unwrap();
    let inline = wide_text
        .iter()
        .find(|(text, ..)| text.contains("texto inline"))
        .unwrap();
    assert_eq!(before.2, inline.2);
    assert!(inline.1 >= before.1 + before.3);
    assert!(wide_text.iter().any(|(line, ..)| line.contains("después")));
    assert!(narrow_text.len() > wide_text.len());
    assert!(narrow.height > wide.height);
    assert!(
        wide_text
            .iter()
            .all(|(_, x, y, width, height)| x.is_finite()
                && y.is_finite()
                && *width > 0.0
                && *height > 0.0)
    );
}
