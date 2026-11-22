//! Bounded loading of image and external stylesheet references from a parsed document.
use std::time::Duration;

use tokio_util::sync::CancellationToken;
use url::Url;

use crate::{
    dom::{Document, NodeKind},
    network::{
        DocumentResponse, NetworkClient, NetworkError, RequestPolicy, ResourceType,
        SubresourceRequest,
    },
};

#[derive(Clone, Debug)]
pub struct SubresourceLimits {
    pub max_resources: usize,
    pub max_bytes_per_resource: usize,
    pub max_total_bytes: usize,
    pub timeout: Duration,
}

impl Default for SubresourceLimits {
    fn default() -> Self {
        Self {
            max_resources: 64,
            max_bytes_per_resource: 2 * 1024 * 1024,
            max_total_bytes: 8 * 1024 * 1024,
            timeout: Duration::from_secs(60),
        }
    }
}

#[derive(Debug)]
pub struct LoadedSubresource {
    pub url: Url,
    pub resource_type: ResourceType,
    pub response: DocumentResponse,
}

#[derive(Debug, thiserror::Error)]
pub enum SubresourceError {
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error("cantidad de subrecursos supera el límite de {limit}")]
    TooMany { limit: usize },
    #[error("bytes totales de subrecursos superan el límite de {limit}")]
    TotalTooLarge { limit: usize },
    #[error("tiempo total de subrecursos agotado")]
    TimedOut,
}

/// Fetches external stylesheets and image URLs in DOM order, applying limits before each request.
pub async fn load_dom_subresources(
    client: &NetworkClient,
    document: &Document,
    policy: &impl RequestPolicy,
    cancellation: &CancellationToken,
    limits: &SubresourceLimits,
) -> Result<Vec<LoadedSubresource>, SubresourceError> {
    let work = async {
        let mut urls = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for node in document.nodes() {
            let NodeKind::Element { name, attributes } = &node.kind else {
                continue;
            };
            let attr = match name.as_str() {
                "img" => attributes
                    .iter()
                    .find(|(key, _)| key == "src")
                    .map(|(_, v)| (v, ResourceType::Image)),
                "link"
                    if attributes.iter().any(|(key, value)| {
                        key == "rel"
                            && value
                                .split_whitespace()
                                .any(|v| v.eq_ignore_ascii_case("stylesheet"))
                    }) =>
                {
                    attributes
                        .iter()
                        .find(|(key, _)| key == "href")
                        .map(|(_, v)| (v, ResourceType::Stylesheet))
                }
                _ => None,
            };
            let Some((raw, kind)) = attr else { continue };
            if let Ok(url) = document.url.join(raw)
                && matches!(url.scheme(), "http" | "https")
                && url.host().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && seen.insert((url.as_str().to_owned(), kind))
            {
                urls.push((url, kind));
                if urls.len() > limits.max_resources {
                    return Err(SubresourceError::TooMany {
                        limit: limits.max_resources,
                    });
                }
            }
        }
        let mut loaded = Vec::with_capacity(urls.len());
        let mut total = 0usize;
        for (url, kind) in urls {
            if cancellation.is_cancelled() {
                return Err(NetworkError::Cancelled.into());
            }
            let response = client
                .get_subresource(
                    SubresourceRequest {
                        raw_url: url.as_str(),
                        top_level_url: &document.url,
                        initiator: &document.url,
                        resource_type: kind,
                        max_bytes: limits.max_bytes_per_resource,
                    },
                    policy,
                    cancellation,
                )
                .await?;
            total = total.saturating_add(response.body.len());
            if total > limits.max_total_bytes {
                return Err(SubresourceError::TotalTooLarge {
                    limit: limits.max_total_bytes,
                });
            }
            loaded.push(LoadedSubresource {
                url,
                resource_type: kind,
                response,
            });
        }
        Ok(loaded)
    };
    tokio::select! {
        _ = cancellation.cancelled() => Err(NetworkError::Cancelled.into()),
        result = tokio::time::timeout(limits.timeout, work) => result.map_err(|_| SubresourceError::TimedOut)?,
    }
}
