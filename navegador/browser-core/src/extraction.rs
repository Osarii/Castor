//! Bounded, non-visual extraction for the first experimental browser view.
use encoding_rs::{Encoding, UTF_8};
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use thiserror::Error;
use url::Url;

#[derive(Clone, Debug)]
pub struct ExtractionLimits {
    pub max_input_bytes: usize,
    pub max_nodes: usize,
    pub max_title_chars: usize,
    pub max_text_chars: usize,
    pub max_links: usize,
}

impl Default for ExtractionLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 1024 * 1024,
            max_nodes: 25_000,
            max_title_chars: 512,
            max_text_chars: 200_000,
            max_links: 2_000,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Link {
    pub url: Url,
    pub label: String,
}

#[derive(Debug)]
pub struct ExtractedDocument {
    pub title: String,
    pub text: String,
    pub links: Vec<Link>,
    pub nodes_visited: usize,
    pub had_decoding_errors: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExtractionError {
    #[error("HTML supera el límite de entrada")]
    InputTooLarge,
    #[error("HTML supera el límite de nodos")]
    TooManyNodes,
    #[error("texto HTML supera el límite")]
    TooMuchText,
    #[error("HTML supera el límite de enlaces")]
    TooManyLinks,
}

pub fn extract_html(
    bytes: &[u8],
    content_type: Option<&str>,
    page_url: &Url,
    limits: &ExtractionLimits,
) -> Result<ExtractedDocument, ExtractionError> {
    if bytes.len() > limits.max_input_bytes {
        return Err(ExtractionError::InputTooLarge);
    }
    let encoding = encoding_for(bytes, content_type);
    let (decoded, _, had_decoding_errors) = encoding.decode(bytes);
    let dom = parse_document(RcDom::default(), Default::default()).one(decoded.as_ref());
    let mut visitor = Visitor {
        limits,
        page_url,
        text_chars: 0,
        title_chars: 0,
        document: ExtractedDocument {
            title: String::new(),
            text: String::new(),
            links: Vec::new(),
            nodes_visited: 0,
            had_decoding_errors,
        },
    };
    visitor.visit(&dom.document, false, false)?;
    visitor.document.title = visitor.document.title.trim().to_owned();
    Ok(visitor.document)
}

pub(crate) fn encoding_for(bytes: &[u8], content_type: Option<&str>) -> &'static Encoding {
    if let Some((encoding, _)) = Encoding::for_bom(bytes) {
        return encoding;
    }
    let label = content_type.and_then(|value| {
        value.split(';').find_map(|part| {
            let (name, value) = part.trim().split_once('=')?;
            name.trim()
                .eq_ignore_ascii_case("charset")
                .then_some(value.trim().trim_matches('"'))
        })
    });
    label
        .and_then(|value| Encoding::for_label(value.as_bytes()))
        .unwrap_or(UTF_8)
}

struct Visitor<'a> {
    limits: &'a ExtractionLimits,
    page_url: &'a Url,
    text_chars: usize,
    title_chars: usize,
    document: ExtractedDocument,
}

impl Visitor<'_> {
    fn visit(
        &mut self,
        node: &Handle,
        hidden: bool,
        in_title: bool,
    ) -> Result<(), ExtractionError> {
        self.document.nodes_visited += 1;
        if self.document.nodes_visited > self.limits.max_nodes {
            return Err(ExtractionError::TooManyNodes);
        }
        let (hidden, in_title, block, href) = match &node.data {
            NodeData::Element { name, attrs, .. } => {
                let name = name.local.as_ref();
                let hidden = hidden
                    || matches!(
                        name,
                        "script" | "style" | "template" | "noscript" | "svg" | "head"
                    );
                let in_title = in_title || name == "title";
                let block = matches!(
                    name,
                    "p" | "div"
                        | "section"
                        | "article"
                        | "li"
                        | "h1"
                        | "h2"
                        | "h3"
                        | "h4"
                        | "h5"
                        | "h6"
                        | "br"
                );
                let href = if name == "a" {
                    attrs
                        .borrow()
                        .iter()
                        .find(|attr| attr.name.local.to_string() == "href")
                        .map(|attr| attr.value.to_string())
                } else {
                    None
                };
                (hidden, in_title, block, href)
            }
            NodeData::Text { contents } => {
                let value = contents.borrow();
                if in_title {
                    push_limited(
                        &mut self.document.title,
                        &mut self.title_chars,
                        &value,
                        self.limits.max_title_chars,
                    )?;
                } else if !hidden {
                    push_limited(
                        &mut self.document.text,
                        &mut self.text_chars,
                        &value,
                        self.limits.max_text_chars,
                    )?;
                }
                return Ok(());
            }
            _ => (hidden, in_title, false, None),
        };
        if block && !hidden {
            push_limited(
                &mut self.document.text,
                &mut self.text_chars,
                "\n",
                self.limits.max_text_chars,
            )?;
        }
        let before = self.document.text.len();
        for child in node.children.borrow().iter() {
            self.visit(child, hidden, in_title)?;
        }
        if let Some(href) = href
            && let Ok(url) = self.page_url.join(&href)
            && matches!(url.scheme(), "http" | "https")
        {
            if self.document.links.len() >= self.limits.max_links {
                return Err(ExtractionError::TooManyLinks);
            }
            let label = self
                .document
                .text
                .get(before..)
                .unwrap_or("")
                .trim()
                .chars()
                .take(256)
                .collect();
            self.document.links.push(Link { url, label });
        }
        if block && !hidden {
            push_limited(
                &mut self.document.text,
                &mut self.text_chars,
                "\n",
                self.limits.max_text_chars,
            )?;
        }
        Ok(())
    }
}

fn push_limited(
    target: &mut String,
    char_count: &mut usize,
    value: &str,
    max_chars: usize,
) -> Result<(), ExtractionError> {
    let additional = value.chars().count();
    if char_count.saturating_add(additional) > max_chars {
        return Err(ExtractionError::TooMuchText);
    }
    target.push_str(value);
    *char_count += additional;
    Ok(())
}
