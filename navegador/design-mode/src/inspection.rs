use castor_browser_core::{
    basic_page::StaticPage,
    dom::{Document, NodeId, NodeKind},
    layout::PaintKind,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Element {
    pub node: u32,
    pub parent: Option<u32>,
    pub tag: String,
    pub selector: String,
    pub attributes: BTreeMap<String, String>,
    pub text: String,
    pub html: String,
    pub rect: Rect,
    pub computed: BTreeMap<String, String>,
    pub inline: String,
    #[serde(default)]
    pub details: serde_json::Value,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Paint {
    pub node: u32,
    pub rect: Rect,
    pub text: Option<String>,
    pub color: String,
    pub font_size: Option<u16>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub session_id: String,
    pub url: String,
    pub title: String,
    pub width: f32,
    pub height: f32,
    pub elements: Vec<Element>,
    pub paint: Vec<Paint>,
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub screenshot: Option<String>,
    #[serde(default)]
    pub scroll_x: f32,
    #[serde(default)]
    pub scroll_y: f32,
    #[serde(default)]
    pub region: Option<Rect>,
}
fn bounded(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn sensitive(doc: &Document, mut id: NodeId) -> bool {
    loop {
        let Some(n) = doc.node(id) else {
            return true;
        };
        if let NodeKind::Element { name, attributes } = &n.kind {
            if ["input", "textarea", "script", "style", "noscript"].contains(&name.as_str())
                || attributes
                    .iter()
                    .any(|(k, v)| k == "contenteditable" && v != "false")
            {
                return true;
            }
        }
        match n.parent {
            Some(p) => id = p,
            None => return false,
        }
    }
}
fn text(doc: &Document, id: NodeId, budget: &mut usize) -> String {
    if *budget == 0 || sensitive(doc, id) {
        return String::new();
    }
    *budget -= 1;
    let Some(n) = doc.node(id) else {
        return String::new();
    };
    match &n.kind {
        NodeKind::Text(t) => bounded(t, 300),
        _ => bounded(
            &doc.children(id)
                .map(|c| text(doc, c, budget))
                .collect::<Vec<_>>()
                .join(" "),
            600,
        ),
    }
}
fn attribute_allowed(k: &str) -> bool {
    matches!(
        k,
        "id" | "class"
            | "role"
            | "aria-label"
            | "aria-labelledby"
            | "alt"
            | "title"
            | "data-testid"
            | "data-test"
    )
}
fn css_string(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_string()
            } else {
                format!("\\{:x} ", c as u32)
            }
        })
        .collect()
}
fn selector(doc: &Document, id: NodeId, name: &str, attrs: &BTreeMap<String, String>) -> String {
    for key in ["id", "data-testid", "data-test"] {
        if let Some(v) = attrs.get(key).filter(|v| !v.is_empty()) {
            let count = doc.nodes().iter().filter(|n| matches!(&n.kind, NodeKind::Element{attributes,..} if attributes.iter().any(|(k,x)| k == key && x == v))).count();
            if count == 1 {
                return format!("[{key}=\"{}\"]", css_string(v));
            }
        }
    }
    let Some(node) = doc.node(id) else {
        return name.into();
    };
    let Some(parent) = node.parent else {
        return name.into();
    };
    let peers: Vec<_> = doc
        .children(parent)
        .filter(
            |p| matches!(&doc.node(*p).unwrap().kind, NodeKind::Element{name:n,..} if n == name),
        )
        .collect();
    let part = if peers.len() > 1 {
        format!(
            "{name}:nth-of-type({})",
            peers.iter().position(|x| *x == id).unwrap_or(0) + 1
        )
    } else {
        name.into()
    };
    match &doc.node(parent).unwrap().kind {
        NodeKind::Element {
            name: n,
            attributes: a,
        } => {
            let attrs = a
                .iter()
                .filter(|(k, _)| attribute_allowed(k))
                .cloned()
                .collect();
            format!("{} > {part}", selector(doc, parent, n, &attrs))
        }
        _ => part,
    }
}
pub fn snapshot(page: &StaticPage, width: f32, session_id: String) -> Snapshot {
    let mut elements = Vec::new();
    let doc = &page.document;
    let mut bounds: BTreeMap<u32, Rect> = BTreeMap::new();
    for b in &page.layout.boxes {
        if sensitive(doc, b.node) {
            continue;
        }
        let mut current = Some(b.node);
        while let Some(id) = current {
            bounds
                .entry(id.get())
                .and_modify(|r| {
                    let right = (r.x + r.width).max(b.x + b.width);
                    let bottom = (r.y + r.height).max(b.y + b.height);
                    r.x = r.x.min(b.x);
                    r.y = r.y.min(b.y);
                    r.width = right - r.x;
                    r.height = bottom - r.y;
                })
                .or_insert(Rect {
                    x: b.x,
                    y: b.y,
                    width: b.width,
                    height: b.height,
                });
            current = doc.node(id).and_then(|n| n.parent);
        }
    }
    let mut stack = vec![doc.root()];
    while let Some(id) = stack.pop() {
        stack.extend(doc.children(id));
        if sensitive(doc, id) {
            continue;
        }
        let Some(node) = doc.node(id) else {
            continue;
        };
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        let Some(rect) = bounds.get(&id.get()).cloned() else {
            continue;
        };
        let attrs: BTreeMap<String, String> = attributes
            .iter()
            .filter(|(k, _)| attribute_allowed(k))
            .map(|(k, v)| (k.clone(), bounded(v, 300)))
            .collect();
        let mut computed = BTreeMap::new();
        if let Some(s) = page.styles.get(id.get() as usize) {
            let c = s.color;
            computed.insert("color".into(), format!("rgb({}, {}, {})", c.0, c.1, c.2));
            computed.insert("font-size".into(), format!("{}px", s.font_size_px));
            computed.insert("padding".into(), format!("{}px", s.padding_px));
            computed.insert("margin".into(), format!("{}px", s.margin_px));
            computed.insert("display".into(), format!("{:?}", s.display).to_lowercase());
        }
        let content = text(doc, id, &mut 80);
        let html = format!(
            "<{name}{}>{}</{name}>",
            attrs
                .iter()
                .map(|(k, v)| format!(" {k}=\"{}\"", escape(v)))
                .collect::<String>(),
            escape(&content)
        );
        elements.push(Element {
            node: id.get(),
            parent: node.parent.map(|p| p.get()),
            tag: name.clone(),
            selector: selector(doc, id, name, &attrs),
            attributes: attrs,
            text: content,
            html,
            rect,
            computed,
            inline: String::new(),
            details: serde_json::Value::Null,
        });
    }
    let paint = page
        .layout
        .boxes
        .iter()
        .filter(|b| !sensitive(doc, b.node))
        .map(|b| {
            let (text, c, font_size) = match &b.kind {
                PaintKind::Background(c) => (None, *c, None),
                PaintKind::Text {
                    content,
                    color,
                    font_size_px,
                } => (Some(bounded(content, 2000)), *color, Some(*font_size_px)),
            };
            Paint {
                node: b.node.get(),
                rect: Rect {
                    x: b.x,
                    y: b.y,
                    width: b.width,
                    height: b.height,
                },
                text,
                color: format!("rgb({},{},{})", c.0, c.1, c.2),
                font_size,
            }
        })
        .collect();
    Snapshot {
        session_id,
        url: page.basic.url.to_string(),
        title: bounded(&page.basic.title, 300),
        width,
        height: page.layout.height,
        elements,
        paint,
        screenshot: None,
        scroll_x: 0.,
        scroll_y: 0.,
        region: None,
        capabilities: vec![
            "static-dom".into(),
            "lodge-css-subset".into(),
            "selection".into(),
        ],
    }
}
