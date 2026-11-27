use quimera_browser_core::dom::{DomError, DomLimits, NodeKind, parse_html};
use url::Url;

fn base() -> Url {
    Url::parse("https://example.org/docs/page").unwrap()
}

#[test]
fn arbol_malformado_conserva_padres_y_orden() {
    let doc = parse_html(
        b"<main><p>Uno &amp; dos<p>Tres",
        None,
        base(),
        &DomLimits::default(),
    )
    .unwrap();
    let root = doc.root();
    let html = doc.children(root).find(|id| matches!(&doc.node(*id).unwrap().kind, NodeKind::Element { name, .. } if name == "html")).unwrap();
    let body = doc.children(html).find(|id| matches!(&doc.node(*id).unwrap().kind, NodeKind::Element { name, .. } if name == "body")).unwrap();
    let main = doc.children(body).find(|id| matches!(&doc.node(*id).unwrap().kind, NodeKind::Element { name, .. } if name == "main")).unwrap();
    let paragraphs: Vec<_> = doc.children(main).collect();
    assert_eq!(paragraphs.len(), 2);
    assert_eq!(doc.node(paragraphs[0]).unwrap().parent, Some(main));
    let first_text = doc.children(paragraphs[0]).next().unwrap();
    assert!(
        matches!(&doc.node(first_text).unwrap().kind, NodeKind::Text(text) if text == "Uno & dos")
    );
}

#[test]
fn enlaces_resueltos_y_esquemas_peligrosos_fuera() {
    let doc = parse_html(
        b"<a href='../otro'>Ir</a>",
        None,
        base(),
        &DomLimits::default(),
    )
    .unwrap();
    assert_eq!(
        doc.resolve_link("../otro").unwrap().as_str(),
        "https://example.org/otro"
    );
    assert!(doc.resolve_link("file:///etc/passwd").is_none());
}

#[test]
fn dom_reemplazo_libera_arbol() {
    use quimera_browser_core::tabs::{HistoryAction, Tabs};
    use quimera_browser_core::{
        basic_page::{BasicPage, StaticPage},
        layout::Layout,
    };

    let mut tabs = Tabs::new(1);
    let (nav, _) = tabs.active_mut().begin();
    let document = parse_html(b"<p>primero</p>", None, base(), &DomLimits::default()).unwrap();
    let old_id = document.children(document.root()).next().unwrap();
    let page = BasicPage {
        url: base(),
        title: String::new(),
        text: String::new(),
        links: vec![],
        had_decoding_errors: false,
    };
    assert!(tabs.active_mut().commit_static(
        nav,
        HistoryAction::New,
        StaticPage {
            styles: vec![],
            basic: page,
            layout: Layout {
                boxes: vec![],
                height: 0.0
            },
            document
        }
    ));
    assert!(tabs.active().document().unwrap().len() > 1);
    let (nav, _) = tabs.active_mut().begin();
    let replacement =
        parse_html(b"<div>segundo</div>", None, base(), &DomLimits::default()).unwrap();
    assert!(replacement.node(old_id).is_none());
    let page = BasicPage {
        url: base(),
        title: String::new(),
        text: String::new(),
        links: vec![],
        had_decoding_errors: false,
    };
    assert!(tabs.active_mut().commit_static(
        nav,
        HistoryAction::Reload,
        StaticPage {
            styles: vec![],
            basic: page,
            layout: Layout {
                boxes: vec![],
                height: 0.0
            },
            document: replacement
        }
    ));
    assert!(tabs.active().document().unwrap().node(old_id).is_none());
    tabs.close(tabs.active_id()).unwrap();
    assert!(tabs.active().document().is_none());
}

#[test]
fn limites_de_entrada_nodos_texto_y_atributos() {
    let limits = DomLimits {
        max_input_bytes: 4,
        ..Default::default()
    };
    assert_eq!(
        parse_html(b"<p>hola</p>", None, base(), &limits).err(),
        Some(DomError::InputTooLarge)
    );
    let limits = DomLimits {
        max_nodes: 2,
        ..Default::default()
    };
    assert_eq!(
        parse_html(b"<p>x</p>", None, base(), &limits).err(),
        Some(DomError::TooManyNodes)
    );
    let limits = DomLimits {
        max_text_bytes: 1,
        ..Default::default()
    };
    assert_eq!(
        parse_html(b"<p>hola</p>", None, base(), &limits).err(),
        Some(DomError::TooMuchText)
    );
    let limits = DomLimits {
        max_attribute_bytes: 3,
        ..Default::default()
    };
    assert_eq!(
        parse_html(b"<p class='largo'>x</p>", None, base(), &limits).err(),
        Some(DomError::TooManyAttributes)
    );
}
