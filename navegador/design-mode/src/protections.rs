//! Brave's network-filter engine; the local-project network policy stays independent.
use adblock::{
    Engine,
    lists::{FilterFormat, FilterSet, ParseOptions, RuleTypes},
    request::Request,
};
use serde::Serialize;
use std::collections::VecDeque;
use url::Url;

const HOSTS: &[&str] = &[
    include_str!("../../browser-core/data/stevenblack-hosts-01.txt"),
    include_str!("../../browser-core/data/stevenblack-hosts-02.txt"),
    include_str!("../../browser-core/data/stevenblack-hosts-03.txt"),
    include_str!("../../browser-core/data/stevenblack-hosts-04.txt"),
];
const MAX_RULE_BYTES: usize = 64 * 1024;
const MAX_RULE_LINES: usize = 1000;

#[derive(Clone, Serialize)]
pub struct BlockedHost {
    pub host: String,
    pub reason: String,
    pub count: u64,
}
#[derive(Clone, Serialize)]
pub struct ProtectionStatus {
    pub engine: &'static str,
    pub enabled: bool,
    pub checked: u64,
    pub adblock_blocked: u64,
    pub policy_blocked: u64,
    pub allowed: u64,
    pub custom_rules: String,
    pub hosts: Vec<BlockedHost>,
}
pub struct Protections {
    engine: Engine,
    enabled: bool,
    checked: u64,
    adblock_blocked: u64,
    policy_blocked: u64,
    allowed: u64,
    custom_rules: String,
    hosts: VecDeque<BlockedHost>,
}
fn engine(rules: &str) -> Engine {
    let mut filters = FilterSet::new(false);
    filters.add_filter_list(
        HOSTS.join("\n"),
        ParseOptions {
            format: FilterFormat::Hosts,
            rule_types: RuleTypes::NetworkOnly,
            ..ParseOptions::default()
        },
    );
    filters.add_filter_list(
        rules.to_owned(),
        ParseOptions {
            rule_types: RuleTypes::NetworkOnly,
            ..ParseOptions::default()
        },
    );
    Engine::new_with_filter_set(filters)
}
impl Default for Protections {
    fn default() -> Self {
        Self {
            engine: engine(""),
            enabled: true,
            checked: 0,
            adblock_blocked: 0,
            policy_blocked: 0,
            allowed: 0,
            custom_rules: String::new(),
            hosts: VecDeque::new(),
        }
    }
}
impl Protections {
    pub fn status(&self) -> ProtectionStatus {
        ProtectionStatus {
            engine: "Brave adblock-rust",
            enabled: self.enabled,
            checked: self.checked,
            adblock_blocked: self.adblock_blocked,
            policy_blocked: self.policy_blocked,
            allowed: self.allowed,
            custom_rules: self.custom_rules.clone(),
            hosts: self.hosts.iter().cloned().collect(),
        }
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    pub fn set_rules(&mut self, rules: String) -> Result<(), String> {
        if rules.len() > MAX_RULE_BYTES
            || rules.lines().count() > MAX_RULE_LINES
            || rules.contains('\0')
        {
            return Err("Filtros: máximo 64 KiB y 1000 líneas, sin caracteres nulos".into());
        }
        self.engine = engine(&rules);
        self.custom_rules = rules;
        Ok(())
    }
    pub fn reset_counts(&mut self) {
        self.checked = 0;
        self.adblock_blocked = 0;
        self.policy_blocked = 0;
        self.allowed = 0;
        self.hosts.clear();
    }
    pub fn allows(&mut self, raw: &str, source: &str, kind: &str, policy_allowed: bool) -> bool {
        let Ok(url) = Url::parse(raw) else {
            return false;
        };
        if !matches!(url.scheme(), "http" | "https") {
            return policy_allowed;
        }
        self.checked += 1;
        let kind = match kind {
            "XHR" | "Fetch" => "xmlhttprequest",
            "Document" => "document",
            "Script" => "script",
            "Image" => "image",
            "Stylesheet" => "stylesheet",
            "Font" => "font",
            "Media" => "media",
            _ => "other",
        };
        let matched = self.enabled
            && Request::new(raw, source, kind, "")
                .map(|r| self.engine.check_network_request(&r).should_block())
                .unwrap_or(false);
        let reason = if matched {
            self.adblock_blocked += 1;
            "adblock"
        } else if !policy_allowed {
            self.policy_blocked += 1;
            "policy"
        } else {
            self.allowed += 1;
            return true;
        };
        // Store hostnames only: no paths, queries, credentials or page contents.
        let host = url.host_str().unwrap_or("desconocido").to_owned();
        if let Some(entry) = self
            .hosts
            .iter_mut()
            .find(|e| e.host == host && e.reason == reason)
        {
            entry.count += 1;
        } else {
            if self.hosts.len() >= 30 {
                self.hosts.pop_front();
            }
            self.hosts.push_back(BlockedHost {
                host,
                reason: reason.into(),
                count: 1,
            });
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_real_engine_rules_and_preserves_policy_when_disabled() {
        let mut p = Protections::default();
        p.set_rules(
            "||ads.example.test^\n@@||ads.example.test/ok^\n/blocked-script.js$script".into(),
        )
        .unwrap();
        assert!(!p.allows(
            "https://ads.example.test/ad.js",
            "http://localhost/",
            "Script",
            true
        ));
        assert!(p.allows(
            "https://ads.example.test/ok",
            "http://localhost/",
            "Script",
            true
        ));
        assert!(!p.allows(
            "http://localhost/blocked-script.js",
            "http://localhost/",
            "Script",
            true
        ));
        p.set_enabled(false);
        assert!(p.allows(
            "http://localhost/blocked-script.js",
            "http://localhost/",
            "Script",
            true
        ));
        assert!(!p.allows(
            "https://ads.example.test/ad.js",
            "http://localhost/",
            "Script",
            false
        ));
        let s = p.status();
        assert_eq!(
            (s.checked, s.adblock_blocked, s.policy_blocked, s.allowed),
            (5, 2, 1, 2)
        );
    }
    #[test]
    fn embedded_list_is_used_and_exceptions_cannot_bypass_project_policy() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<Protections>();
        let mut p = Protections::default();
        assert!(!p.allows(
            "https://ad-assets.futurecdn.net/banner.jpg",
            "http://localhost/",
            "Image",
            true
        ));
        p.set_rules("@@||ads.example.test^".into()).unwrap();
        assert!(!p.allows(
            "https://ads.example.test/ad",
            "http://localhost/",
            "Image",
            false
        ));
        assert_eq!(p.status().policy_blocked, 1);
    }
    #[test]
    fn bounded_history_is_private_and_reset_does_not_change_rules() {
        let mut p = Protections::default();
        for n in 0..40 {
            assert!(!p.allows(
                &format!("https://h{n}.example.test/private?token=secret"),
                "http://localhost/",
                "Fetch",
                false
            ));
        }
        assert_eq!(p.status().hosts.len(), 30);
        assert!(
            !serde_json::to_string(&p.status())
                .unwrap()
                .contains("secret")
        );
        assert!(p.set_rules("x".repeat(MAX_RULE_BYTES + 1)).is_err());
        p.set_rules("||ads.example.test^".into()).unwrap();
        p.reset_counts();
        assert_eq!(p.status().checked, 0);
        assert!(!p.allows(
            "https://ads.example.test/a",
            "http://localhost/",
            "Image",
            true
        ));
    }
}
