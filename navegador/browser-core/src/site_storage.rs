//! In-memory cookies and key/value storage partitioned by top-level site.
use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant, SystemTime},
};
use url::Url;

const MAX_PARTITIONS: usize = 128;
const MAX_ITEMS_PER_PARTITION: usize = 256;
const MAX_TOTAL_ITEMS: usize = 4096;
const MAX_KEY_BYTES: usize = 1024;
const MAX_VALUE_BYTES: usize = 4096;
const MAX_COOKIE_BYTES: usize = 4096;
const MAX_PARTITION_BYTES: usize = 64 * 1024;
const MAX_TOTAL_BYTES: usize = 1024 * 1024;
const MAX_COOKIE_AGE: Duration = Duration::from_secs(400 * 24 * 60 * 60);

#[derive(Default)]
struct Partition {
    items: HashMap<String, String>,
    cookies: Vec<Cookie>,
}

struct Cookie {
    name: String,
    value: String,
    domain: String,
    host_only: bool,
    path: String,
    secure: bool,
    expires: Option<Instant>,
}

/// Bounded process-local storage. The top-level key uses scheme and host (and
/// non-default port), conservatively keeping sibling origins isolated too.
#[derive(Default)]
pub struct SiteStorage {
    partitions: Mutex<HashMap<String, Partition>>,
}

impl SiteStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_item(&self, top_level: &Url, key: &str) -> Option<String> {
        if !valid_key(key) {
            return None;
        }
        self.partitions
            .lock()
            .ok()?
            .get(&site_key(top_level))?
            .items
            .get(key)
            .cloned()
    }

    pub fn set_item(&self, top_level: &Url, key: &str, value: &str) -> bool {
        if !valid_key(key) || value.len() > MAX_VALUE_BYTES {
            return false;
        }
        let site = site_key(top_level);
        let Ok(mut all) = self.partitions.lock() else {
            return false;
        };
        prune(&mut all);
        if !all.contains_key(&site) && all.len() >= MAX_PARTITIONS {
            return false;
        }
        let total: usize = all.values().map(partition_bytes).sum();
        let current = all.get(&site).map(partition_bytes).unwrap_or(0);
        let old = all
            .get(&site)
            .and_then(|p| p.items.get(key))
            .map_or(0, |v| key.len() + v.len());
        let new = key.len() + value.len();
        let count: usize = all.values().map(partition_count).sum();
        let site_count = all.get(&site).map(partition_count).unwrap_or(0);
        if (old == 0 && (count >= MAX_TOTAL_ITEMS || site_count >= MAX_ITEMS_PER_PARTITION))
            || current.saturating_sub(old).saturating_add(new) > MAX_PARTITION_BYTES
            || total.saturating_sub(old).saturating_add(new) > MAX_TOTAL_BYTES
        {
            return false;
        }
        all.entry(site)
            .or_default()
            .items
            .insert(key.to_owned(), value.to_owned());
        true
    }

    pub fn remove_item(&self, top_level: &Url, key: &str) -> bool {
        self.partitions
            .lock()
            .ok()
            .and_then(|mut all| {
                all.get_mut(&site_key(top_level))
                    .map(|p| p.items.remove(key).is_some())
            })
            .unwrap_or(false)
    }

    pub fn clear_site(&self, top_level: &Url) {
        if let Ok(mut all) = self.partitions.lock() {
            all.remove(&site_key(top_level));
        }
    }

    pub fn clear_all(&self) {
        if let Ok(mut all) = self.partitions.lock() {
            all.clear();
        }
    }

    pub fn partition_count(&self) -> usize {
        self.partitions.lock().map(|all| all.len()).unwrap_or(0)
    }

    pub fn cookies_for_request(&self, top_level: &Url, request: &Url) -> Option<String> {
        let mut all = self.partitions.lock().ok()?;
        prune(&mut all);
        let partition = all.get(&site_key(top_level))?;
        let host = request.host_str()?.to_ascii_lowercase();
        let path = request.path();
        let pairs: Vec<_> = partition
            .cookies
            .iter()
            .filter(|c| {
                (if c.host_only {
                    host == c.domain
                } else {
                    host == c.domain || host.ends_with(&format!(".{}", c.domain))
                }) && path_matches(path, &c.path)
                    && (!c.secure || request.scheme() == "https")
            })
            .map(|c| format!("{}={}", c.name, c.value))
            .collect();
        if pairs.is_empty() {
            None
        } else {
            Some(pairs.join("; "))
        }
    }

    pub fn store_set_cookie(&self, top_level: &Url, response_url: &Url, raw: &str) {
        if raw.len() > MAX_COOKIE_BYTES || !raw.is_ascii() {
            return;
        }
        let Some(host) = response_url.host_str().map(str::to_ascii_lowercase) else {
            return;
        };
        let mut fields = raw.split(';');
        let Some((name, value)) = fields.next().and_then(|s| s.trim().split_once('=')) else {
            return;
        };
        let (name, value) = (name.trim(), value.trim());
        if name.is_empty()
            || !name.bytes().all(cookie_token)
            || value.bytes().any(|b| b < 0x20 || b == b';' || b == b',')
        {
            return;
        }
        let mut cookie = Cookie {
            name: name.to_owned(),
            value: value.to_owned(),
            domain: host.clone(),
            host_only: true,
            path: default_path(response_url.path()),
            secure: false,
            expires: None,
        };
        let mut remove = false;
        for attr in fields {
            let attr = attr.trim();
            let (key, val) = attr.split_once('=').unwrap_or((attr, ""));
            match key.trim().to_ascii_lowercase().as_str() {
                "secure" => cookie.secure = true,
                "domain" => {
                    let domain = val.trim().trim_start_matches('.').to_ascii_lowercase();
                    if domain.is_empty()
                        || !(host == domain || host.ends_with(&format!(".{domain}")))
                    {
                        return;
                    }
                    cookie.domain = domain;
                    cookie.host_only = false;
                }
                "path" if val.starts_with('/') && val.len() <= 1024 => cookie.path = val.to_owned(),
                "max-age" => {
                    if let Ok(seconds) = val.trim().parse::<i64>() {
                        if seconds <= 0 {
                            remove = true;
                        } else {
                            cookie.expires = Some(
                                Instant::now()
                                    + Duration::from_secs(seconds as u64).min(MAX_COOKIE_AGE),
                            );
                        }
                    }
                }
                "expires" if cookie.expires.is_none() => {
                    if let Ok(deadline) = httpdate::parse_http_date(val.trim()) {
                        let remaining = deadline
                            .duration_since(SystemTime::now())
                            .unwrap_or_default();
                        if remaining.is_zero() {
                            remove = true;
                        } else {
                            cookie.expires = Some(Instant::now() + remaining.min(MAX_COOKIE_AGE));
                        }
                    }
                }
                _ => {}
            }
        }
        let site = site_key(top_level);
        let Ok(mut all) = self.partitions.lock() else {
            return;
        };
        prune(&mut all);
        if !all.contains_key(&site) && all.len() >= MAX_PARTITIONS {
            return;
        }
        let total: usize = all.values().map(partition_bytes).sum();
        let existing = all.get(&site);
        let replaced = existing.is_some_and(|p| {
            p.cookies.iter().any(|old| {
                old.name == cookie.name && old.domain == cookie.domain && old.path == cookie.path
            })
        });
        let bytes = existing.map(partition_bytes).unwrap_or(0);
        let count = existing.map(partition_count).unwrap_or(0);
        if remove {
            if let Some(partition) = all.get_mut(&site) {
                partition.cookies.retain(|old| {
                    !(old.name == cookie.name
                        && old.domain == cookie.domain
                        && old.path == cookie.path)
                });
            }
            return;
        }
        if (!replaced && count >= MAX_ITEMS_PER_PARTITION)
            || (!replaced && count_total(&all) >= MAX_TOTAL_ITEMS)
        {
            return;
        }
        let size = cookie.name.len() + cookie.value.len() + cookie.domain.len() + cookie.path.len();
        let previous = existing
            .and_then(|p| {
                p.cookies.iter().find(|old| {
                    old.name == cookie.name
                        && old.domain == cookie.domain
                        && old.path == cookie.path
                })
            })
            .map_or(0, |old| {
                old.name.len() + old.value.len() + old.domain.len() + old.path.len()
            });
        if bytes.saturating_sub(previous).saturating_add(size) > MAX_PARTITION_BYTES
            || total.saturating_sub(previous).saturating_add(size) > MAX_TOTAL_BYTES
        {
            return;
        }
        let partition = all.entry(site).or_default();
        partition.cookies.retain(|old| {
            !(old.name == cookie.name && old.domain == cookie.domain && old.path == cookie.path)
        });
        partition.cookies.push(cookie);
    }
}

fn valid_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= MAX_KEY_BYTES
}
fn cookie_token(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
}
fn site_key(url: &Url) -> String {
    format!(
        "{}://{}:{}",
        url.scheme(),
        url.host_str().unwrap_or("").to_ascii_lowercase(),
        url.port_or_known_default().unwrap_or(0)
    )
}
fn default_path(path: &str) -> String {
    path.rfind('/')
        .filter(|i| *i > 0)
        .map(|i| path[..i].to_owned())
        .unwrap_or_else(|| "/".into())
}
fn path_matches(request: &str, cookie: &str) -> bool {
    request == cookie
        || (request.starts_with(cookie)
            && (cookie.ends_with('/') || request.as_bytes().get(cookie.len()) == Some(&b'/')))
}
fn partition_count(p: &Partition) -> usize {
    p.items.len() + p.cookies.len()
}
fn count_total(all: &HashMap<String, Partition>) -> usize {
    all.values().map(partition_count).sum()
}
fn partition_bytes(p: &Partition) -> usize {
    p.items
        .iter()
        .map(|(k, v)| k.len() + v.len())
        .sum::<usize>()
        + p.cookies
            .iter()
            .map(|c| c.name.len() + c.value.len() + c.domain.len() + c.path.len())
            .sum::<usize>()
}
fn prune(all: &mut HashMap<String, Partition>) {
    for partition in all.values_mut() {
        partition
            .cookies
            .retain(|c| c.expires.is_none_or(|e| e > Instant::now()));
    }
    all.retain(|_, p| !p.items.is_empty() || !p.cookies.is_empty());
}
