//! Fetches HTML for the text or static visual development views.
use reqwest::StatusCode;
use thiserror::Error;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::{
    dom::{DomError, DomLimits, parse_html},
    extraction::{ExtractionError, ExtractionLimits, Link, extract_html},
    layout::{Layout, LayoutError, LayoutLimits, layout_document},
    network::{DocumentResponse, NetworkClient, NetworkError, RequestPolicy},
    style::{StyleSheet, compute_styles},
    subresources::{SubresourceError, SubresourceLimits, load_dom_subresources},
};

#[derive(Debug)]
pub struct BasicPage {
    pub url: Url,
    pub title: String,
    pub text: String,
    pub links: Vec<Link>,
    pub had_decoding_errors: bool,
}

#[derive(Debug)]
pub struct StaticPage {
    pub basic: BasicPage,
    pub layout: Layout,
    pub document: crate::dom::Document,
    pub styles: Vec<crate::style::ComputedStyle>,
}

#[derive(Debug, Error)]
pub enum BasicPageError {
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error("respuesta HTTP {0}")]
    HttpStatus(StatusCode),
    #[error("tipo de contenido no HTML: {0}")]
    UnsupportedContentType(String),
    #[error(transparent)]
    Extraction(#[from] ExtractionError),
    #[error(transparent)]
    Dom(#[from] DomError),
    #[error(transparent)]
    Layout(#[from] LayoutError),
    #[error(transparent)]
    Subresource(#[from] SubresourceError),
}

pub async fn load_basic_page(
    client: &NetworkClient,
    raw_url: &str,
    policy: &impl RequestPolicy,
    cancellation: &CancellationToken,
    limits: &ExtractionLimits,
) -> Result<BasicPage, BasicPageError> {
    let response = fetch_html(client, raw_url, policy, cancellation).await?;
    basic_from_response(&response, limits)
}

pub async fn load_static_page(
    client: &NetworkClient,
    raw_url: &str,
    policy: &impl RequestPolicy,
    cancellation: &CancellationToken,
    viewport_width: f32,
) -> Result<StaticPage, BasicPageError> {
    let response = fetch_html(client, raw_url, policy, cancellation).await?;
    let basic = basic_from_response(&response, &ExtractionLimits::default())?;
    let document = parse_html(
        &response.body,
        response.content_type.as_deref(),
        response.final_url,
        &DomLimits::default(),
    )?;
    let subresources = load_dom_subresources(
        client,
        &document,
        policy,
        cancellation,
        &SubresourceLimits::default(),
    )
    .await?;
    let external_stylesheets: Vec<String> = subresources
        .iter()
        .filter(|resource| resource.resource_type == crate::network::ResourceType::Stylesheet)
        .filter_map(|resource| std::str::from_utf8(&resource.response.body).ok())
        .map(str::to_owned)
        .collect();
    let sheet =
        StyleSheet::from_document_and_external(&document, &external_stylesheets, 64 * 1024, 1_000);
    let styles = compute_styles(&document, &sheet);
    let layout = layout_document(&document, &styles, viewport_width, &LayoutLimits::default())?;
    Ok(StaticPage {
        basic,
        layout,
        document,
        styles,
    })
}

async fn fetch_html(
    client: &NetworkClient,
    raw_url: &str,
    policy: &impl RequestPolicy,
    cancellation: &CancellationToken,
) -> Result<DocumentResponse, BasicPageError> {
    let response = client.get_document(raw_url, policy, cancellation).await?;
    if !response.status.is_success() {
        return Err(BasicPageError::HttpStatus(response.status));
    }
    if let Some(content_type) = &response.content_type {
        let media_type = content_type.split(';').next().unwrap_or("").trim();
        if !media_type.eq_ignore_ascii_case("text/html") {
            return Err(BasicPageError::UnsupportedContentType(content_type.clone()));
        }
    }
    Ok(response)
}

fn basic_from_response(
    response: &DocumentResponse,
    limits: &ExtractionLimits,
) -> Result<BasicPage, BasicPageError> {
    let extracted = extract_html(
        &response.body,
        response.content_type.as_deref(),
        &response.final_url,
        limits,
    )?;
    Ok(BasicPage {
        url: response.final_url.clone(),
        title: extracted.title,
        text: extracted.text,
        links: extracted.links,
        had_decoding_errors: extracted.had_decoding_errors,
    })
}
