//! Representación acotada de controles HTML y preparación de envíos sin script.
use std::collections::HashSet;
use thiserror::Error;
use url::Url;

use crate::{
    dom::{Document, NodeId, NodeKind},
    network::{NetworkError, parse_http_url},
};

pub const MAX_CONTROLS: usize = 256;
pub const MAX_FIELD_BYTES: usize = 16 * 1024;
pub const MAX_FORM_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusEvent {
    Focus,
    Blur,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputEvent {
    Input,
    Change,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitMethod {
    Get,
    Post,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormControl {
    pub node: NodeId,
    pub name: String,
    pub value: String,
    pub disabled: bool,
    pub checked: bool,
    pub kind: ControlKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Input,
    TextArea,
    Select,
    Button,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormSubmission {
    pub method: SubmitMethod,
    pub url: Url,
    pub body: Vec<u8>,
    pub content_type: Option<&'static str>,
}

#[derive(Debug, Error)]
pub enum FormError {
    #[error("formulario o control inválido")]
    Invalid,
    #[error("formulario supera el límite de controles")]
    TooManyControls,
    #[error("campo supera el límite de tamaño")]
    FieldTooLarge,
    #[error("envío supera el límite de tamaño")]
    TooLarge,
    #[error("método de formulario no permitido")]
    UnsupportedMethod,
    #[error("URL de formulario inválida: {0}")]
    Url(#[from] NetworkError),
}

/// Extracts successful controls from the bounded DOM arena.
pub fn controls(document: &Document, form: NodeId) -> Result<Vec<FormControl>, FormError> {
    if !matches!(document.node(form).map(|node| &node.kind), Some(NodeKind::Element { name, .. }) if name == "form")
    {
        return Err(FormError::Invalid);
    }
    let mut result = Vec::new();
    let mut stack: Vec<NodeId> = document.children(form).collect();
    while let Some(id) = stack.pop() {
        let Some(node) = document.node(id) else {
            continue;
        };
        let NodeKind::Element { name, attributes } = &node.kind else {
            continue;
        };
        if matches!(name.as_str(), "input" | "textarea" | "select" | "button") {
            if result.len() >= MAX_CONTROLS {
                return Err(FormError::TooManyControls);
            }
            let attr = |key: &str| {
                attributes
                    .iter()
                    .find(|(n, _)| n == key)
                    .map(|(_, v)| v.as_str())
            };
            let Some(field_name) = attr("name").filter(|s| !s.is_empty()) else {
                continue;
            };
            if attr("disabled").is_some() {
                continue;
            }
            let kind = match name.as_str() {
                "input" => ControlKind::Input,
                "textarea" => ControlKind::TextArea,
                "select" => ControlKind::Select,
                _ => ControlKind::Button,
            };
            let value = attr("value").unwrap_or("").to_owned();
            if field_name.len().saturating_add(value.len()) > MAX_FIELD_BYTES {
                return Err(FormError::FieldTooLarge);
            }
            let input_type = attr("type").unwrap_or("text");
            let checked = attr("checked").is_some();
            if matches!(input_type, "checkbox" | "radio") && !checked {
                continue;
            }
            if matches!(input_type, "submit" | "button" | "reset" | "image")
                || kind == ControlKind::Button
            {
                continue;
            }
            result.push(FormControl {
                node: id,
                name: field_name.to_owned(),
                value,
                disabled: false,
                checked,
                kind,
            });
        }
        stack.extend(document.children(id));
    }
    Ok(result)
}

/// Validates method, URL, controls and encoded size before any network request.
pub fn prepare_submission(
    document: &Document,
    form: NodeId,
    submitter: Option<NodeId>,
) -> Result<FormSubmission, FormError> {
    let Some(node) = document.node(form) else {
        return Err(FormError::Invalid);
    };
    let NodeKind::Element { attributes, .. } = &node.kind else {
        return Err(FormError::Invalid);
    };
    let attr = |key: &str| {
        attributes
            .iter()
            .find(|(n, _)| n == key)
            .map(|(_, v)| v.as_str())
    };
    let method = match attr("method")
        .unwrap_or("get")
        .to_ascii_lowercase()
        .as_str()
    {
        "get" => SubmitMethod::Get,
        "post" => SubmitMethod::Post,
        _ => return Err(FormError::UnsupportedMethod),
    };
    let raw_action = attr("action").unwrap_or(document.url.as_str());
    if raw_action.len() > MAX_FIELD_BYTES {
        return Err(FormError::FieldTooLarge);
    }
    let url = document
        .url
        .join(raw_action)
        .map_err(|e| NetworkError::InvalidUrl(e.to_string()))?;
    let url = parse_http_url(url.as_str())?;
    let mut pairs = Vec::new();
    let mut seen = HashSet::new();
    for control in controls(document, form)? {
        if Some(control.node) == submitter || control.name == "_submit" {
            continue;
        }
        if !seen.insert(control.node.get()) {
            continue;
        }
        pairs.push((control.name, control.value));
    }
    let mut encoded = url::form_urlencoded::Serializer::new(String::new());
    for (name, value) in pairs {
        encoded.append_pair(&name, &value);
    }
    let data = encoded.finish().into_bytes();
    if data.len() > MAX_FORM_BYTES {
        return Err(FormError::TooLarge);
    }
    let (url, body, content_type) = match method {
        SubmitMethod::Get => {
            let mut target = url;
            if !data.is_empty() {
                let mut query = target.query().unwrap_or("").to_owned();
                if !query.is_empty() {
                    query.push('&');
                }
                query.push_str(std::str::from_utf8(&data).map_err(|_| FormError::Invalid)?);
                target.set_query(Some(&query));
            }
            (target, Vec::new(), None)
        }
        SubmitMethod::Post => (url, data, Some("application/x-www-form-urlencoded")),
    };
    if url.as_str().len() > 8 * 1024 {
        return Err(FormError::TooLarge);
    }
    Ok(FormSubmission {
        method,
        url,
        body,
        content_type,
    })
}

#[derive(Default)]
pub struct EventState {
    focused: Option<NodeId>,
}

impl EventState {
    pub fn focus(&mut self, node: NodeId) -> Option<(NodeId, FocusEvent)> {
        let previous = self.focused.replace(node);
        previous
            .filter(|old| *old != node)
            .map(|old| (old, FocusEvent::Blur))
    }
    pub fn blur(&mut self, node: NodeId) -> Option<(NodeId, FocusEvent)> {
        if self.focused == Some(node) {
            self.focused = None;
            Some((node, FocusEvent::Blur))
        } else {
            None
        }
    }
}
