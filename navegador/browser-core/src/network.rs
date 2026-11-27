use std::time::Duration;

use crate::site_storage::SiteStorage;
use reqwest::{
    Client, StatusCode,
    header::{HeaderMap, HeaderName, HeaderValue, LOCATION},
    redirect::Policy,
};
use thiserror::Error;
use tokio_util::sync::CancellationToken;
use url::Url;

#[derive(Clone, Debug)]
pub struct NetworkLimits {
    pub max_redirects: usize,
    pub max_body_bytes: usize,
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
    pub total_timeout: Duration,
}

impl Default for NetworkLimits {
    fn default() -> Self {
        Self {
            max_redirects: 10,
            max_body_bytes: 8 * 1024 * 1024,
            connect_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(30),
            total_timeout: Duration::from_secs(60),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceType {
    Document,
    Image,
    Stylesheet,
}

pub struct RequestContext<'a> {
    pub url: &'a Url,
    pub top_level_url: &'a Url,
    pub initiator: Option<&'a Url>,
    pub resource_type: ResourceType,
}

pub enum PolicyDecision {
    Allow,
    Block { reason: String },
}

pub trait RequestPolicy: Send + Sync {
    fn decide(&self, context: &RequestContext<'_>) -> PolicyDecision;
}

pub struct AllowAll;

impl RequestPolicy for AllowAll {
    fn decide(&self, _context: &RequestContext<'_>) -> PolicyDecision {
        PolicyDecision::Allow
    }
}

#[derive(Debug)]
pub struct DocumentResponse {
    pub final_url: Url,
    pub status: StatusCode,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
    pub redirects: usize,
}

#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("URL inválida: {0}")]
    InvalidUrl(String),
    #[error("solo se permiten URLs HTTP(S)")]
    UnsupportedScheme,
    #[error("no se permiten credenciales en la URL")]
    UrlCredentials,
    #[error("la política bloqueó la solicitud: {0}")]
    Blocked(String),
    #[error("demasiados redirects")]
    TooManyRedirects,
    #[error("redirect sin Location")]
    MissingLocation,
    #[error("redirect de HTTPS a HTTP rechazado")]
    InsecureRedirect,
    #[error("Location del redirect no es texto válido")]
    InvalidLocation,
    #[error("respuesta supera el límite de {limit} bytes")]
    BodyTooLarge { limit: usize },
    #[error("navegación cancelada")]
    Cancelled,
    #[error("tiempo total agotado")]
    TimedOut,
    #[error("error de red: {0}")]
    Http(#[from] reqwest::Error),
}

pub fn parse_http_url(raw: &str) -> Result<Url, NetworkError> {
    let url = Url::parse(raw).map_err(|error| NetworkError::InvalidUrl(error.to_string()))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(NetworkError::UnsupportedScheme);
    }
    if url.host().is_none() {
        return Err(NetworkError::InvalidUrl("falta host".into()));
    }
    reject_url_credentials(&url)?;
    Ok(url)
}

fn reject_url_credentials(url: &Url) -> Result<(), NetworkError> {
    if !url.username().is_empty() || url.password().is_some() {
        return Err(NetworkError::UrlCredentials);
    }
    Ok(())
}

/// Address-bar input without a scheme is opened through HTTPS by default.
pub fn parse_navigation_input(raw: &str) -> Result<Url, NetworkError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(NetworkError::InvalidUrl("dirección vacía".into()));
    }
    if trimmed.contains("://")
        || trimmed.starts_with("data:")
        || trimmed.starts_with("file:")
        || trimmed.starts_with("javascript:")
    {
        return parse_http_url(trimmed);
    }
    parse_http_url(&format!("https://{trimmed}"))
}

fn resolve_redirect(current: &Url, location: &str) -> Result<Url, NetworkError> {
    let next = current
        .join(location)
        .map_err(|error| NetworkError::InvalidUrl(error.to_string()))?;
    if !matches!(next.scheme(), "http" | "https") {
        return Err(NetworkError::UnsupportedScheme);
    }
    if current.scheme() == "https" && next.scheme() == "http" {
        return Err(NetworkError::InsecureRedirect);
    }
    reject_url_credentials(&next)?;
    Ok(next)
}

pub struct NetworkClient {
    client: Client,
    limits: NetworkLimits,
    storage: SiteStorage,
}

struct ResourceRequest<'a> {
    top_level_url: &'a Url,
    initiator: Option<&'a Url>,
    resource_type: ResourceType,
    max_bytes: usize,
}

pub struct SubresourceRequest<'a> {
    pub raw_url: &'a str,
    pub top_level_url: &'a Url,
    pub initiator: &'a Url,
    pub resource_type: ResourceType,
    pub max_bytes: usize,
}

impl NetworkClient {
    pub fn new(limits: NetworkLimits) -> Result<Self, NetworkError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            HeaderName::from_static("sec-gpc"),
            HeaderValue::from_static("1"),
        );
        let client = Client::builder()
            .redirect(Policy::none())
            .user_agent("QuimeraBrowser/0.0 (experimental)")
            .default_headers(headers)
            .connect_timeout(limits.connect_timeout)
            .timeout(limits.request_timeout)
            .build()?;
        Ok(Self {
            client,
            limits,
            storage: SiteStorage::new(),
        })
    }

    /// Browser-owned partitioned cookies and key/value storage.
    pub fn site_storage(&self) -> &SiteStorage {
        &self.storage
    }

    pub async fn get_document(
        &self,
        raw_url: &str,
        policy: &impl RequestPolicy,
        cancellation: &CancellationToken,
    ) -> Result<DocumentResponse, NetworkError> {
        let initial_url = parse_http_url(raw_url)?;
        let operation = self.get_document_inner(initial_url, policy, cancellation);
        tokio::select! {
            _ = cancellation.cancelled() => Err(NetworkError::Cancelled),
            result = tokio::time::timeout(self.limits.total_timeout, operation) => {
                result.map_err(|_| NetworkError::TimedOut)?
            }
        }
    }

    /// Sends a prevalidated HTML form submission as a document request.
    pub async fn submit_form(
        &self,
        submission: crate::forms::FormSubmission,
        policy: &impl RequestPolicy,
        cancellation: &CancellationToken,
    ) -> Result<DocumentResponse, NetworkError> {
        if submission.body.len() > 64 * 1024 || submission.url.as_str().len() > 8 * 1024 {
            return Err(NetworkError::InvalidUrl(
                "envío de formulario demasiado grande".into(),
            ));
        }
        let operation = self.submit_form_inner(submission, policy, cancellation);
        tokio::select! {
            _ = cancellation.cancelled() => Err(NetworkError::Cancelled),
            result = tokio::time::timeout(self.limits.total_timeout, operation) => result.map_err(|_| NetworkError::TimedOut)?,
        }
    }

    async fn submit_form_inner(
        &self,
        submission: crate::forms::FormSubmission,
        policy: &impl RequestPolicy,
        cancellation: &CancellationToken,
    ) -> Result<DocumentResponse, NetworkError> {
        use crate::forms::SubmitMethod;
        let initial = submission.url;
        let mut current = initial.clone();
        let mut method = submission.method;
        let mut body = submission.body;
        for redirects in 0..=self.limits.max_redirects {
            let context = RequestContext {
                url: &current,
                top_level_url: &initial,
                initiator: Some(&initial),
                resource_type: ResourceType::Document,
            };
            match policy.decide(&context) {
                PolicyDecision::Allow => {}
                PolicyDecision::Block { reason } => return Err(NetworkError::Blocked(reason)),
            }
            let mut builder = match method {
                SubmitMethod::Get => self.client.get(current.clone()),
                SubmitMethod::Post => self.client.post(current.clone()).body(body.clone()),
            };
            if let Some(cookie) = self.storage.cookies_for_request(&initial, &current) {
                builder = builder.header(reqwest::header::COOKIE, cookie);
            }
            if method == SubmitMethod::Post
                && let Some(content_type) = submission.content_type
            {
                builder = builder.header(reqwest::header::CONTENT_TYPE, content_type);
            }
            let mut response = tokio::select! { _ = cancellation.cancelled() => return Err(NetworkError::Cancelled), result = builder.send() => result? };
            self.capture_cookies(&initial, &current, &response);
            if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                if redirects == self.limits.max_redirects {
                    return Err(NetworkError::TooManyRedirects);
                }
                let location = response
                    .headers()
                    .get(LOCATION)
                    .ok_or(NetworkError::MissingLocation)?
                    .to_str()
                    .map_err(|_| NetworkError::InvalidLocation)?;
                current = resolve_redirect(&current, location)?;
                if matches!(response.status().as_u16(), 301..=303) {
                    method = SubmitMethod::Get;
                    body.clear();
                }
                continue;
            }
            if response
                .content_length()
                .is_some_and(|len| len > self.limits.max_body_bytes as u64)
            {
                return Err(NetworkError::BodyTooLarge {
                    limit: self.limits.max_body_bytes,
                });
            }
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let status = response.status();
            let mut result_body = Vec::new();
            loop {
                let chunk = tokio::select! { _ = cancellation.cancelled() => return Err(NetworkError::Cancelled), result = response.chunk() => result? };
                let Some(chunk) = chunk else { break };
                if chunk.len() > self.limits.max_body_bytes.saturating_sub(result_body.len()) {
                    return Err(NetworkError::BodyTooLarge {
                        limit: self.limits.max_body_bytes,
                    });
                }
                result_body.extend_from_slice(&chunk);
            }
            return Ok(DocumentResponse {
                final_url: current,
                status,
                content_type,
                body: result_body,
                redirects,
            });
        }
        Err(NetworkError::TooManyRedirects)
    }

    /// Downloads one DOM-referenced image or stylesheet under the document's policy context.
    pub async fn get_subresource(
        &self,
        request: SubresourceRequest<'_>,
        policy: &impl RequestPolicy,
        cancellation: &CancellationToken,
    ) -> Result<DocumentResponse, NetworkError> {
        let SubresourceRequest {
            raw_url,
            top_level_url,
            initiator,
            resource_type,
            max_bytes,
        } = request;
        if !matches!(
            resource_type,
            ResourceType::Image | ResourceType::Stylesheet
        ) {
            return Err(NetworkError::InvalidUrl(
                "tipo de subrecurso inválido".into(),
            ));
        }
        let initial_url = parse_http_url(raw_url)?;
        let operation = self.get_resource_inner(
            initial_url,
            ResourceRequest {
                top_level_url,
                initiator: Some(initiator),
                resource_type,
                max_bytes: max_bytes.min(self.limits.max_body_bytes),
            },
            policy,
            cancellation,
        );
        tokio::select! {
            _ = cancellation.cancelled() => Err(NetworkError::Cancelled),
            result = tokio::time::timeout(self.limits.total_timeout, operation) => {
                result.map_err(|_| NetworkError::TimedOut)?
            }
        }
    }

    async fn get_resource_inner(
        &self,
        initial_url: Url,
        request: ResourceRequest<'_>,
        policy: &impl RequestPolicy,
        cancellation: &CancellationToken,
    ) -> Result<DocumentResponse, NetworkError> {
        let ResourceRequest {
            top_level_url,
            initiator,
            resource_type,
            max_bytes,
        } = request;
        let mut current = initial_url;
        for redirects in 0..=self.limits.max_redirects {
            let context = RequestContext {
                url: &current,
                top_level_url,
                initiator,
                resource_type,
            };
            match policy.decide(&context) {
                PolicyDecision::Allow => {}
                PolicyDecision::Block { reason } => return Err(NetworkError::Blocked(reason)),
            }
            let mut builder = self.client.get(current.clone());
            if let Some(cookie) = self.storage.cookies_for_request(top_level_url, &current) {
                builder = builder.header(reqwest::header::COOKIE, cookie);
            }
            let mut response = tokio::select! {
                _ = cancellation.cancelled() => return Err(NetworkError::Cancelled),
                result = builder.send() => result?,
            };
            self.capture_cookies(top_level_url, &current, &response);
            if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308)
                && redirects == self.limits.max_redirects
            {
                return Err(NetworkError::TooManyRedirects);
            }
            if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                let location = response
                    .headers()
                    .get(LOCATION)
                    .ok_or(NetworkError::MissingLocation)?
                    .to_str()
                    .map_err(|_| NetworkError::InvalidLocation)?;
                current = resolve_redirect(&current, location)?;
                continue;
            }
            if response
                .content_length()
                .is_some_and(|len| len > max_bytes as u64)
            {
                return Err(NetworkError::BodyTooLarge { limit: max_bytes });
            }
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let status = response.status();
            let mut body = Vec::new();
            loop {
                let chunk = tokio::select! {
                    _ = cancellation.cancelled() => return Err(NetworkError::Cancelled),
                    result = response.chunk() => result?,
                };
                let Some(chunk) = chunk else { break };
                if chunk.len() > max_bytes.saturating_sub(body.len()) {
                    return Err(NetworkError::BodyTooLarge { limit: max_bytes });
                }
                body.extend_from_slice(&chunk);
            }
            return Ok(DocumentResponse {
                final_url: current,
                status,
                content_type,
                body,
                redirects,
            });
        }
        Err(NetworkError::TooManyRedirects)
    }

    async fn get_document_inner(
        &self,
        initial_url: Url,
        policy: &impl RequestPolicy,
        cancellation: &CancellationToken,
    ) -> Result<DocumentResponse, NetworkError> {
        let mut current = initial_url.clone();
        let mut initiator: Option<Url> = None;
        for redirects in 0..=self.limits.max_redirects {
            let context = RequestContext {
                url: &current,
                top_level_url: &initial_url,
                initiator: initiator.as_ref(),
                resource_type: ResourceType::Document,
            };
            match policy.decide(&context) {
                PolicyDecision::Allow => {}
                PolicyDecision::Block { reason } => return Err(NetworkError::Blocked(reason)),
            }
            let mut builder = self.client.get(current.clone());
            if let Some(cookie) = self.storage.cookies_for_request(&initial_url, &current) {
                builder = builder.header(reqwest::header::COOKIE, cookie);
            }
            let request = builder.send();
            let mut response = tokio::select! {
                _ = cancellation.cancelled() => return Err(NetworkError::Cancelled),
                result = request => result?,
            };
            self.capture_cookies(&initial_url, &current, &response);
            if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
                if redirects == self.limits.max_redirects {
                    return Err(NetworkError::TooManyRedirects);
                }
                let location = response
                    .headers()
                    .get(LOCATION)
                    .ok_or(NetworkError::MissingLocation)?;
                let location = location
                    .to_str()
                    .map_err(|_| NetworkError::InvalidLocation)?;
                let next = resolve_redirect(&current, location)?;
                initiator = Some(current);
                current = next;
                continue;
            }
            if response
                .content_length()
                .is_some_and(|len| len > self.limits.max_body_bytes as u64)
            {
                return Err(NetworkError::BodyTooLarge {
                    limit: self.limits.max_body_bytes,
                });
            }
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let status = response.status();
            let mut body = Vec::new();
            loop {
                let chunk = tokio::select! {
                    _ = cancellation.cancelled() => return Err(NetworkError::Cancelled),
                    result = response.chunk() => result?,
                };
                let Some(chunk) = chunk else { break };
                if chunk.len() > self.limits.max_body_bytes.saturating_sub(body.len()) {
                    return Err(NetworkError::BodyTooLarge {
                        limit: self.limits.max_body_bytes,
                    });
                }
                body.extend_from_slice(&chunk);
            }
            return Ok(DocumentResponse {
                final_url: current,
                status,
                content_type,
                body,
                redirects,
            });
        }
        Err(NetworkError::TooManyRedirects)
    }

    fn capture_cookies(&self, top_level: &Url, response_url: &Url, response: &reqwest::Response) {
        for value in response.headers().get_all(reqwest::header::SET_COOKIE) {
            if let Ok(value) = value.to_str() {
                self.storage
                    .store_set_cookie(top_level, response_url, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{NetworkError, resolve_redirect};
    use url::Url;

    #[test]
    fn redirect_no_degrada_https() {
        let current = Url::parse("https://example.org/start").unwrap();
        assert!(matches!(
            resolve_redirect(&current, "http://example.org/end"),
            Err(NetworkError::InsecureRedirect)
        ));
        assert_eq!(
            resolve_redirect(&current, "/end").unwrap().as_str(),
            "https://example.org/end"
        );
    }
}
