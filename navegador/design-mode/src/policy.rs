//! Inspected projects cannot make the privileged bridge fetch arbitrary hosts.
use quimera_browser_core::network::{PolicyDecision, RequestContext, RequestPolicy};
pub struct LocalProject;
impl RequestPolicy for LocalProject {
    fn decide(&self, c: &RequestContext<'_>) -> PolicyDecision {
        if matches!(
            c.url.host_str(),
            Some("localhost" | "127.0.0.1" | "[::1]" | "::1")
        ) && c.url.username().is_empty()
            && c.url.password().is_none()
        {
            PolicyDecision::Allow
        } else {
            PolicyDecision::Block {
                reason: "Design Mode solo permite el servidor local del proyecto".into(),
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use quimera_browser_core::network::ResourceType;
    use url::Url;
    #[test]
    fn rejects_remote_destinations_credentials_and_deceptive_hosts() {
        for (url, allowed) in [
            ("http://localhost:5199/", true),
            ("http://127.0.0.1:5173/", true),
            ("http://[::1]:3000/", true),
            ("https://localhost.evil.test/", false),
            ("https://example.org/", false),
            ("http://user:secret@localhost/", false),
        ] {
            let url = Url::parse(url).unwrap();
            let decision = LocalProject.decide(&RequestContext {
                url: &url,
                top_level_url: &url,
                initiator: None,
                resource_type: ResourceType::Document,
            });
            assert_eq!(matches!(decision, PolicyDecision::Allow), allowed, "{url}");
        }
    }
}
