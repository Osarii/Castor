//! Bounded host-based protection for the experimental document loader.
use std::{
    collections::HashSet,
    sync::{
        RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

use thiserror::Error;
use url::Url;

use crate::network::{PolicyDecision, RequestContext, RequestPolicy};

const MAX_LIST_BYTES: usize = 200 * 1024;
const MAX_RULES: usize = 5_000;
const EMBEDDED_PARTS: &[&str] = &[
    include_str!("../data/stevenblack-hosts-01.txt"),
    include_str!("../data/stevenblack-hosts-02.txt"),
    include_str!("../data/stevenblack-hosts-03.txt"),
    include_str!("../data/stevenblack-hosts-04.txt"),
];

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ListError {
    #[error("lista excede el límite de bytes")]
    TooLarge,
    #[error("lista excede el límite de dominios")]
    TooManyRules,
    #[error("línea {0} inválida")]
    InvalidLine(usize),
    #[error("lista vacía")]
    Empty,
}

pub struct HostBlocklist {
    domains: HashSet<String>,
    exceptions: RwLock<HashSet<String>>,
    blocked: AtomicU64,
}

impl HostBlocklist {
    pub fn embedded() -> Result<Self, ListError> {
        Self::parse(&EMBEDDED_PARTS.join(""))
    }

    pub fn parse(input: &str) -> Result<Self, ListError> {
        if input.len() > MAX_LIST_BYTES {
            return Err(ListError::TooLarge);
        }
        let mut domains = HashSet::new();
        for (index, line) in input.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let mut parts = line.split_whitespace();
            let (Some(address), Some(host), None) = (parts.next(), parts.next(), parts.next())
            else {
                return Err(ListError::InvalidLine(index + 1));
            };
            if address != "0.0.0.0" || host.contains('/') || host.contains(':') {
                return Err(ListError::InvalidLine(index + 1));
            }
            let parsed = Url::parse(&format!("https://{host}/"))
                .map_err(|_| ListError::InvalidLine(index + 1))?;
            if parsed
                .host_str()
                .is_none_or(|value| !value.eq_ignore_ascii_case(host))
            {
                return Err(ListError::InvalidLine(index + 1));
            }
            domains.insert(host.to_ascii_lowercase());
            if domains.len() > MAX_RULES {
                return Err(ListError::TooManyRules);
            }
        }
        if domains.is_empty() {
            return Err(ListError::Empty);
        }
        Ok(Self {
            domains,
            exceptions: RwLock::new(HashSet::new()),
            blocked: AtomicU64::new(0),
        })
    }

    pub fn rule_count(&self) -> usize {
        self.domains.len()
    }
    pub fn blocked_count(&self) -> u64 {
        self.blocked.load(Ordering::Relaxed)
    }

    pub fn set_exception(&self, site: &Url, allowed: bool) {
        if let Some(host) = site.host_str() {
            let mut exceptions = self.exceptions.write().expect("exceptions lock poisoned");
            if allowed {
                exceptions.insert(host.to_ascii_lowercase());
            } else {
                exceptions.remove(&host.to_ascii_lowercase());
            }
        }
    }

    pub fn has_exception(&self, site: &Url) -> bool {
        site.host_str().is_some_and(|host| {
            self.exceptions
                .read()
                .expect("exceptions lock poisoned")
                .contains(&host.to_ascii_lowercase())
        })
    }

    /// Carga excepciones previamente validadas por `ExceptionProfile`.
    pub(crate) fn replace_exceptions(&self, hosts: HashSet<String>) {
        *self.exceptions.write().expect("exceptions lock poisoned") = hosts;
    }

    pub(crate) fn exception_hosts(&self) -> HashSet<String> {
        self.exceptions
            .read()
            .expect("exceptions lock poisoned")
            .clone()
    }
}

impl RequestPolicy for HostBlocklist {
    fn decide(&self, context: &RequestContext<'_>) -> PolicyDecision {
        if self.has_exception(context.top_level_url) {
            return PolicyDecision::Allow;
        }
        if let Some(host) = context.url.host_str()
            && self.domains.contains(&host.to_ascii_lowercase())
        {
            self.blocked.fetch_add(1, Ordering::Relaxed);
            return PolicyDecision::Block {
                reason: format!("dominio bloqueado por lista: {host}"),
            };
        }
        PolicyDecision::Allow
    }
}
