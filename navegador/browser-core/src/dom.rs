//! Compact owned arena prepared for style, layout, and event work.
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;
use url::Url;

use crate::extraction::encoding_for;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId {
    document: u64,
    index: u32,
}

impl NodeId {
    pub fn get(self) -> u32 {
        self.index
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Document,
    Element {
        name: String,
        attributes: Vec<(String, String)>,
    },
    Text(String),
}

#[derive(Clone, Debug)]
pub struct Node {
    pub parent: Option<NodeId>,
    pub first_child: Option<NodeId>,
    pub next_sibling: Option<NodeId>,
    pub kind: NodeKind,
}

#[derive(Clone, Debug)]
pub struct DomLimits {
    pub max_input_bytes: usize,
    pub max_nodes: usize,
    pub max_text_bytes: usize,
    pub max_attribute_bytes: usize,
}

impl Default for DomLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 1024 * 1024,
            max_nodes: 25_000,
            max_text_bytes: 1024 * 1024,
            max_attribute_bytes: 1024 * 1024,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomError {
    #[error("HTML supera el límite de entrada")]
    InputTooLarge,
    #[error("DOM supera el límite de nodos")]
    TooManyNodes,
    #[error("DOM supera el límite de texto")]
    TooMuchText,
    #[error("DOM supera el límite de atributos")]
    TooManyAttributes,
}

#[derive(Debug)]
pub struct Document {
    pub url: Url,
    id: u64,
    nodes: Vec<Node>,
    pub had_decoding_errors: bool,
}

impl Document {
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        if id.document == self.id {
            self.nodes.get(id.index as usize)
        } else {
            None
        }
    }
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    pub fn root(&self) -> NodeId {
        NodeId {
            document: self.id,
            index: 0,
        }
    }
    pub fn children(&self, id: NodeId) -> Children<'_> {
        Children {
            document: self,
            next: self.node(id).and_then(|node| node.first_child),
        }
    }
    pub fn resolve_link(&self, href: &str) -> Option<Url> {
        self.url
            .join(href)
            .ok()
            .filter(|url| matches!(url.scheme(), "http" | "https"))
    }
}

pub struct Children<'a> {
    document: &'a Document,
    next: Option<NodeId>,
}

impl Iterator for Children<'_> {
    type Item = NodeId;
    fn next(&mut self) -> Option<Self::Item> {
        let id = self.next?;
        self.next = self.document.node(id).and_then(|node| node.next_sibling);
        Some(id)
    }
}

pub fn parse_html(
    bytes: &[u8],
    content_type: Option<&str>,
    url: Url,
    limits: &DomLimits,
) -> Result<Document, DomError> {
    if bytes.len() > limits.max_input_bytes {
        return Err(DomError::InputTooLarge);
    }
    let (decoded, _, had_decoding_errors) = encoding_for(bytes, content_type).decode(bytes);
    let parsed = parse_document(RcDom::default(), Default::default()).one(decoded.as_ref());
    let mut nodes = Vec::new();
    static NEXT_DOCUMENT_ID: AtomicU64 = AtomicU64::new(1);
    let document_id = NEXT_DOCUMENT_ID.fetch_add(1, Ordering::Relaxed);
    let mut last_child: Vec<Option<NodeId>> = Vec::new();
    // RcDom's Node::drop clears descendants even when their handles are cloned.
    // Keep the root owner alive until conversion is finished.
    let mut stack = vec![(parsed.document.clone(), None)];
    let mut text_bytes = 0_usize;
    let mut attribute_bytes = 0_usize;
    while let Some((handle, parent)) = stack.pop() {
        let kind = match &handle.data {
            NodeData::Document => NodeKind::Document,
            NodeData::Element { name, attrs, .. } => {
                let attributes = attrs
                    .borrow()
                    .iter()
                    .map(|attr| {
                        let name = attr.name.local.to_string();
                        let value = attr.value.to_string();
                        attribute_bytes = attribute_bytes
                            .saturating_add(name.len())
                            .saturating_add(value.len());
                        (name, value)
                    })
                    .collect();
                if attribute_bytes > limits.max_attribute_bytes {
                    return Err(DomError::TooManyAttributes);
                }
                NodeKind::Element {
                    name: name.local.to_string(),
                    attributes,
                }
            }
            NodeData::Text { contents } => {
                let text = contents.borrow().to_string();
                text_bytes = text_bytes.saturating_add(text.len());
                if text_bytes > limits.max_text_bytes {
                    return Err(DomError::TooMuchText);
                }
                NodeKind::Text(text)
            }
            _ => continue,
        };
        if nodes.len() >= limits.max_nodes || nodes.len() >= u32::MAX as usize {
            return Err(DomError::TooManyNodes);
        }
        let id = NodeId {
            document: document_id,
            index: nodes.len() as u32,
        };
        nodes.push(Node {
            parent,
            first_child: None,
            next_sibling: None,
            kind,
        });
        last_child.push(None);
        if let Some(parent) = parent {
            let parent_index = parent.index as usize;
            if let Some(previous) = last_child[parent_index] {
                nodes[previous.index as usize].next_sibling = Some(id);
            } else {
                nodes[parent_index].first_child = Some(id);
            }
            last_child[parent_index] = Some(id);
        }
        let children: Vec<Handle> = handle.children.borrow().iter().cloned().collect();
        for child in children.into_iter().rev() {
            stack.push((child, Some(id)));
        }
    }
    Ok(Document {
        url,
        id: document_id,
        nodes,
        had_decoding_errors,
    })
}
