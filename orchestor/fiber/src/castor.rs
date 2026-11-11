use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use thiserror::Error;

use crate::live_runner::{CastorBridge, CastorConsultation};

pub use crate::config::DEFAULT_CASTOR_URL as FIBER_CASTOR_DEFAULT_URL;
pub const FIBER_CASTOR_DEFAULT_THRESHOLD: f64 = 3.0;
pub const FIBER_CASTOR_DEFAULT_MARGIN: f64 = 2.0;
pub const FIBER_CASTOR_DEFAULT_MAX: usize = 3;
pub const FIBER_CASTOR_DEFAULT_K: usize = 5;
pub const FIBER_CASTOR_DEFAULT_TIMEOUT_MS: u64 = 5000;

pub fn sanear_etiqueta_prueba(valor: &str) -> String {
    valor
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
        .take(64)
        .collect()
}

pub const TOOL_PHRASES: &[&str] = &[
    "cannot find module",
    "cannot find package",
    "require is not defined",
    "cannot use import statement outside a module",
    "does not provide an export named",
    "is not a function",
    "is not a constructor",
    "unexpected token",
    "is not defined",
    "module not found",
    "no such file or directory",
];

const RUNNER_CODES: &[&str] = &["ERR_TEST_FAILURE", "ERR_ASSERTION"];

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code}")]
pub struct CastorConfigError {
    pub code: String,
}

impl CastorConfigError {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CastorConfig {
    pub url: String,
    pub reranker: Option<String>,
    pub threshold: f64,
    pub margin: f64,
    pub max: usize,
    pub k: usize,
    pub timeout_ms: u64,
}

impl Default for CastorConfig {
    fn default() -> Self {
        Self {
            url: FIBER_CASTOR_DEFAULT_URL.to_string(),
            reranker: None,
            threshold: FIBER_CASTOR_DEFAULT_THRESHOLD,
            margin: FIBER_CASTOR_DEFAULT_MARGIN,
            max: FIBER_CASTOR_DEFAULT_MAX,
            k: FIBER_CASTOR_DEFAULT_K,
            timeout_ms: FIBER_CASTOR_DEFAULT_TIMEOUT_MS,
        }
    }
}

fn is_http_url(value: &str) -> bool {
    let re = Regex::new(r"^https?://[^\s?#]+$").unwrap();
    re.is_match(value)
}

pub fn fiber_castor_from_env(
    env: &HashMap<String, String>,
) -> Result<Option<CastorConfig>, CastorConfigError> {
    if env.get("ORCHESTOR_FIBER_CASTOR").map(|s| s.as_str()) != Some("1") {
        return Ok(None);
    }

    let number =
        |name: &str, fallback: f64, min: f64, max: f64| -> Result<f64, CastorConfigError> {
            match env.get(name) {
                None => Ok(fallback),
                Some(v) if v.is_empty() => Ok(fallback),
                Some(v) => match v.parse::<f64>() {
                    Ok(val) if val.is_finite() && val >= min && val <= max => Ok(val),
                    _ => Err(CastorConfigError::new(format!("{name}_INVALID"))),
                },
            }
        };

    if let Some(raw) = env.get("ORCHESTOR_FIBER_CASTOR_URL") {
        if crate::config::validar_url_ollama(raw).is_err() {
            return Err(CastorConfigError::new("ORCHESTOR_FIBER_CASTOR_URL_INVALID"));
        }
    }
    let url = crate::config::resolver_castor_url_con_env(
        Some(&crate::real_backend::default_data_dir()),
        &|key| env.get(key).cloned(),
    )
    .0;

    let reranker_raw = env
        .get("ORCHESTOR_FIBER_CASTOR_RERANKER")
        .or_else(|| env.get("CASTOR_RERANKER"))
        .cloned();

    if !is_http_url(&url) {
        return Err(CastorConfigError::new("ORCHESTOR_FIBER_CASTOR_URL_INVALID"));
    }

    if let Some(ref r) = reranker_raw {
        if !is_http_url(r) {
            return Err(CastorConfigError::new(
                "ORCHESTOR_FIBER_CASTOR_RERANKER_INVALID",
            ));
        }
    }

    let threshold = number(
        "ORCHESTOR_FIBER_CASTOR_UMBRAL",
        FIBER_CASTOR_DEFAULT_THRESHOLD,
        -20.0,
        20.0,
    )?;
    let margin = number(
        "ORCHESTOR_FIBER_CASTOR_MARGEN",
        FIBER_CASTOR_DEFAULT_MARGIN,
        0.0,
        40.0,
    )?;
    let max = number(
        "ORCHESTOR_FIBER_CASTOR_MAX",
        FIBER_CASTOR_DEFAULT_MAX as f64,
        1.0,
        5.0,
    )? as usize;
    let timeout_ms = number(
        "ORCHESTOR_FIBER_CASTOR_TIMEOUT_MS",
        FIBER_CASTOR_DEFAULT_TIMEOUT_MS as f64,
        200.0,
        30000.0,
    )? as u64;

    Ok(Some(CastorConfig {
        url,
        reranker: reranker_raw,
        threshold,
        margin,
        max,
        k: FIBER_CASTOR_DEFAULT_K,
        timeout_ms,
    }))
}

pub fn fiber_castor_from_process_env() -> Result<Option<CastorConfig>, CastorConfigError> {
    let env: HashMap<String, String> = std::env::vars().collect();
    fiber_castor_from_env(&env)
}

/// Removes paths, file URLs and line:column positions: project details that only confuse the search.
pub fn normalize_error_line(line: &str) -> String {
    // 1. file://\S+
    let re_file = Regex::new(r"file://\S+").unwrap();
    let s1 = re_file.replace_all(line, "");

    // 2. Quoted file paths starting with optional ~ or . or .. followed by /
    let re_quoted_single = Regex::new(r"'([~.]|\.{2})?/[^'\s]*'").unwrap();
    let s2 = re_quoted_single.replace_all(&s1, "");
    let re_quoted_double = Regex::new(r#""([~.]|\.{2})?/[^"\s]*""#).unwrap();
    let s3 = re_quoted_double.replace_all(&s2, "");

    // 3. Unquoted file paths starting with optional ~ or . or .. followed by /
    let re_unquoted = Regex::new(r"(?:~|\.{1,2})?/[^\s'\x22]+").unwrap();
    let s4 = re_unquoted.replace_all(&s3, "");

    // 4. Line/column extensions like .js:1:2 or .mjs:3:4
    let re_line_col = Regex::new(r"(\.[cm]?[jt]sx?):\d+(?::\d+)?\b").unwrap();
    let s5 = re_line_col.replace_all(&s4, "$1");

    // 5. Whitespace collapsing and space before punctuation
    let re_spaces = Regex::new(r"\s+").unwrap();
    let s6 = re_spaces.replace_all(&s5, " ");
    let re_punct = Regex::new(r"\s+([,.)])").unwrap();
    let s7 = re_punct.replace_all(&s6, "$1");

    s7.trim().to_string()
}

/// Quoted names (packages, modules, exports) become '...', the placeholder Castor's cases use.
pub fn mask_quoted_names(line: &str) -> String {
    let re = Regex::new(r#"'[^'\s]{1,120}'|"[^"\s]{1,120}""#).unwrap();
    re.replace_all(line, "'...'").to_string()
}

/// The names a case must mention for errors about one identifier.
pub fn error_subjects(line: &str) -> Vec<String> {
    let mut subjects = Vec::new();
    let re1 = Regex::new(r"([\w$.]+) is not a (?:function|constructor)").unwrap();
    let re2 = Regex::new(r"\b([\w$]+) is not defined").unwrap();
    let re3 = Regex::new(r#"export named ['"]([\w$]+)['"]"#).unwrap();

    for cap in re1.captures_iter(line) {
        if let Some(m) = cap.get(1) {
            let last = m.as_str().split('.').next_back().unwrap_or("");
            if !subjects.iter().any(|s: &String| s == last) {
                subjects.push(last.to_string());
            }
        }
    }
    for cap in re2.captures_iter(line) {
        if let Some(m) = cap.get(1) {
            let s = m.as_str();
            if !subjects.iter().any(|sub: &String| sub == s) {
                subjects.push(s.to_string());
            }
        }
    }
    for cap in re3.captures_iter(line) {
        if let Some(m) = cap.get(1) {
            let s = m.as_str();
            if !subjects.iter().any(|sub: &String| sub == s) {
                subjects.push(s.to_string());
            }
        }
    }
    subjects
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorSignature {
    pub kind: String, // "tool" | "logic" | "none"
    pub query: Option<String>,
    pub codes: Vec<String>,
    pub phrases: Vec<String>,
    pub subjects: Vec<String>,
    pub lines: Vec<String>,
}

/// Extracts the tool error from a test output tail: { kind: 'tool' | 'logic' | 'none', query, codes, phrases, lines }.
pub fn extract_error_signature(output: &str) -> ErrorSignature {
    let raw: Vec<String> = output
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            let stripped = if let Some(rest) = trimmed.strip_prefix('#') {
                rest.trim_start()
            } else {
                trimmed
            };
            stripped.trim().to_string()
        })
        .filter(|line| !line.is_empty())
        .collect();

    let mut lines = Vec::new();
    let mut last_error: Option<String> = None;

    let re_yaml_error = Regex::new(r#"^error:\s*['"](.+)['"]$"#).unwrap();
    let re_yaml_name = Regex::new(r#"^name:\s*'(\w*Error)'$"#).unwrap();
    let re_yaml_code = Regex::new(r#"^code:\s*'([A-Z0-9_]+)'$"#).unwrap();
    let re_noise = Regex::new(r#"^(at |node:internal|Node\.js v\d|\^+$|throw |TAP version|Subtest:|duration_ms|type: |location: |failureType|exitCode|signal:|\.\.\.$|---$|\d+\.\.\d+$|(tests|suites|pass|fail|cancelled|skipped|todo|duration_ms) )"#).unwrap();
    let re_code = Regex::new(r#"\b(ERR_[A-Z0-9_]{3,}|TS\d{4}|E[A-Z]{3,})\b"#).unwrap();
    let re_logic = Regex::new(r#"(?i)AssertionError|ERR_ASSERTION|\bexpected\b|\bactual\b|!==|deepStrictEqual|strictEqual"#).unwrap();
    let re_tool_line = Regex::new(r#"\w+Error\b|\[\w+\]"#).unwrap();

    for line in &raw {
        if let Some(cap) = re_yaml_error.captures(line) {
            last_error = cap.get(1).map(|m| m.as_str().to_string());
            continue;
        }
        if let Some(cap) = re_yaml_name.captures(line) {
            if let Some(err) = &last_error {
                let name = cap.get(1).map(|m| m.as_str()).unwrap_or("");
                lines.push(format!("{name}: {err}"));
                last_error = None;
                continue;
            }
        }
        if let Some(cap) = re_yaml_code.captures(line) {
            let code = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            if !RUNNER_CODES.contains(&code) {
                lines.push(code.to_string());
            }
            continue;
        }
        if re_noise.is_match(line) {
            continue;
        }
        lines.push(line.clone());
    }

    let mut codes: Vec<String> = Vec::new();
    let mut phrases: Vec<String> = Vec::new();
    let mut tool_lines: Vec<String> = Vec::new();

    for line in &lines {
        let lower = line.to_lowercase();
        let line_codes: Vec<String> = re_code
            .captures_iter(line)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
            .filter(|code| !RUNNER_CODES.contains(&code.as_str()))
            .collect();
        let line_phrases: Vec<String> = TOOL_PHRASES
            .iter()
            .filter(|phrase| lower.contains(*phrase))
            .map(|p| p.to_string())
            .collect();

        // "x is not defined" inside an assertion message is still a logic failure.
        if line_codes.is_empty() && (line_phrases.is_empty() || re_logic.is_match(line)) {
            continue;
        }

        for code in &line_codes {
            if !codes.contains(code) {
                codes.push(code.clone());
            }
        }
        for phrase in &line_phrases {
            if !phrases.contains(phrase) {
                phrases.push(phrase.clone());
            }
        }
        if !line_phrases.is_empty() || re_tool_line.is_match(line) {
            tool_lines.push(line.clone());
        }
    }

    // A more specific phrase makes the generic one redundant ("require is not defined" ⊃ "is not defined").
    let phrases_clone = phrases.clone();
    phrases.retain(|phrase| {
        !phrases_clone
            .iter()
            .any(|other| other != phrase && other.contains(phrase))
    });

    if codes.is_empty() && phrases.is_empty() {
        let is_logic = lines.iter().any(|line| re_logic.is_match(line));
        return ErrorSignature {
            kind: if is_logic { "logic" } else { "none" }.to_string(),
            query: None,
            codes: Vec::new(),
            phrases: Vec::new(),
            subjects: Vec::new(),
            lines: lines.into_iter().take(5).collect(),
        };
    }

    let first = tool_lines
        .first()
        .cloned()
        .or_else(|| codes.first().cloned())
        .unwrap_or_default();
    let main = mask_quoted_names(&normalize_error_line(&first));
    let missing: Vec<String> = codes
        .iter()
        .filter(|code| !main.contains(code.as_str()))
        .cloned()
        .collect();
    let mut query_parts = vec![main.clone()];
    query_parts.extend(missing);
    let full_query = query_parts.join(" ");
    let query: String = full_query.chars().take(400).collect();

    ErrorSignature {
        kind: "tool".to_string(),
        query: Some(query),
        codes,
        phrases,
        subjects: error_subjects(&first),
        lines: tool_lines.into_iter().take(5).collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CastorSolution {
    #[serde(default)]
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CastorCase {
    #[serde(default)]
    pub id: Option<Value>,
    #[serde(default)]
    pub fingerprint: Option<String>,
    #[serde(default)]
    pub tool: Option<String>,
    #[serde(default)]
    pub error_code: Option<String>,
    #[serde(default)]
    pub mensaje: Option<String>,
    #[serde(default)]
    pub soluciones: Vec<CastorSolution>,
    #[serde(default)]
    pub puntaje_reranker: Option<f64>,
    #[serde(default)]
    pub score: Option<f64>,
}

/// Same document text Castor gives its reranker (internal/search/rerank.go), so the scores match.
pub fn rerank_document(item: &CastorCase) -> String {
    let tool = item.tool.as_deref().unwrap_or("");
    let code = item.error_code.as_deref().unwrap_or("");
    let msg = item.mensaje.as_deref().unwrap_or("");
    let summary = item
        .soluciones
        .first()
        .map(|s| s.summary.as_str())
        .unwrap_or("");
    let doc = format!("{tool} {code} {msg} {summary}");
    doc.chars().take(700).collect()
}

/// Why a case does not share the error's identity, or null when it does.
pub fn identity_mismatch(item: &CastorCase, signature: &ErrorSignature) -> Option<&'static str> {
    let err_code = item.error_code.as_deref().unwrap_or("");
    let msg = item.mensaje.as_deref().unwrap_or("");
    let text = format!("{err_code} {msg}");
    let lower = text.to_lowercase();

    if !signature.codes.is_empty()
        && !signature
            .codes
            .iter()
            .any(|code| item.error_code.as_deref() == Some(code) || text.contains(code))
    {
        return Some("codigo_distinto");
    }

    if !signature.phrases.is_empty()
        && !signature
            .phrases
            .iter()
            .any(|phrase| lower.contains(phrase.as_str()))
    {
        return Some("frase_distinta");
    }

    if !signature.subjects.is_empty()
        && !signature
            .subjects
            .iter()
            .any(|subject| text.contains(subject.as_str()))
    {
        return Some("nombre_distinto");
    }

    // A TypeScript compiler case never explains a Node runtime error.
    let re_ts = Regex::new(r"\bTS\d{4}\b").unwrap();
    let re_ts_exact = Regex::new(r"^TS\d{4}$").unwrap();
    if re_ts.is_match(&text) && !signature.codes.iter().any(|c| re_ts_exact.is_match(c)) {
        return Some("herramienta_distinta");
    }

    None
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CastorResult {
    pub id: Option<Value>,
    pub fingerprint: Option<String>,
    pub tool: Option<String>,
    pub error_code: Option<String>,
    pub mensaje: String,
    pub solution: String,
    pub score: f64,
    pub accepted: bool,
    pub rejection: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastorLatency {
    pub search: Option<u64>,
    pub rerank: Option<u64>,
    pub total: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastorSignatureRecord {
    pub kind: String,
    pub codes: Vec<String>,
    pub phrases: Vec<String>,
    pub subjects: Vec<String>,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CastorRecord {
    pub consulted: bool,
    pub reason: String,
    pub signature: CastorSignatureRecord,
    pub query: Option<String>,
    pub search_url: String,
    pub score_source: Option<String>,
    pub threshold: f64,
    pub margin: f64,
    pub max: usize,
    pub latency_ms: CastorLatency,
    pub results: Vec<CastorResult>,
    pub accepted: Vec<CastorResult>,
    pub added_to_prompt: bool,
    pub error: Option<String>,
    #[serde(default)]
    pub cycle: Option<usize>,
    #[serde(default)]
    pub agents: Vec<String>,
    #[serde(default)]
    pub guide: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchReply {
    #[serde(default)]
    casos: Vec<CastorCase>,
}

#[derive(Debug, Deserialize)]
struct RerankItem {
    index: usize,
    relevance_score: f64,
}

#[derive(Debug, Deserialize)]
struct RerankReply {
    #[serde(default)]
    results: Vec<RerankItem>,
}

/// One consultation. Never panics: every outcome is a record for the evidence.
pub fn consult_castor(output: &str, config: &CastorConfig) -> CastorRecord {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_millis(config.timeout_ms))
        .build()
        .unwrap_or_else(|_| reqwest::blocking::Client::new());
    consult_castor_with_client(output, config, &client)
}

pub fn consult_castor_with_client(
    output: &str,
    config: &CastorConfig,
    client: &reqwest::blocking::Client,
) -> CastorRecord {
    consult_castor_with_client_etiqueta(output, config, client, None)
}

fn consult_castor_with_client_etiqueta(
    output: &str,
    config: &CastorConfig,
    client: &reqwest::blocking::Client,
    etiqueta: Option<&str>,
) -> CastorRecord {
    let started = Instant::now();
    let signature = extract_error_signature(output);
    let search_url = format!("{}/search", config.url);

    let mut record = CastorRecord {
        consulted: false,
        reason: String::new(),
        signature: CastorSignatureRecord {
            kind: signature.kind.clone(),
            codes: signature.codes.clone(),
            phrases: signature.phrases.clone(),
            subjects: signature.subjects.clone(),
            lines: signature
                .lines
                .iter()
                .map(|line| line.chars().take(300).collect())
                .collect(),
        },
        query: signature.query.clone(),
        search_url: search_url.clone(),
        score_source: None,
        threshold: config.threshold,
        margin: config.margin,
        max: config.max,
        latency_ms: CastorLatency::default(),
        results: Vec::new(),
        accepted: Vec::new(),
        added_to_prompt: false,
        error: None,
        cycle: None,
        agents: Vec::new(),
        guide: None,
    };

    let done = |rec: &mut CastorRecord, reason: &str| {
        rec.reason = reason.to_string();
        rec.latency_ms.total = Some(started.elapsed().as_millis() as u64);
    };

    if signature.kind == "logic" {
        done(&mut record, "falla_de_logica");
        return record;
    }
    if signature.kind != "tool" {
        done(&mut record, "sin_firma_de_herramienta");
        return record;
    }

    record.consulted = true;
    let query_text = signature.query.as_deref().unwrap_or("");

    // 1. Search in Castor
    let search_start = Instant::now();
    let mut request = client.post(&search_url);
    if let Some(token) =
        crate::config::resolver_castor_token(Some(&crate::real_backend::default_data_dir())).0
    {
        request = request.bearer_auth(token);
    }
    if let Some(etiqueta) = etiqueta
        .map(sanear_etiqueta_prueba)
        .filter(|s| !s.is_empty())
    {
        request = request.header("X-Weir-Prueba", etiqueta);
    }
    let search_res = request
        .json(&json!({
            "texto": query_text,
            "k": config.k,
        }))
        .send();

    record.latency_ms.search = Some(search_start.elapsed().as_millis() as u64);

    let mut cases = match search_res {
        Ok(resp) => {
            if !resp.status().is_success() {
                let status = resp.status().as_u16();
                record.error = Some(format!("HTTP_{status}"));
                done(
                    &mut record,
                    match status {
                        401 => "castor_pide_cuenta",
                        403 => "cuenta_revocada",
                        _ => "castor_no_responde",
                    },
                );
                return record;
            }
            match resp.json::<SearchReply>() {
                Ok(reply) => {
                    let mut cs = reply.casos;
                    if cs.len() > config.k {
                        cs.truncate(config.k);
                    }
                    cs
                }
                Err(e) => {
                    record.error = Some(e.to_string().chars().take(200).collect());
                    done(&mut record, "castor_no_responde");
                    return record;
                }
            }
        }
        Err(e) => {
            if e.is_timeout() {
                record.error = Some("TIMEOUT".to_string());
            } else {
                record.error = Some(e.to_string().chars().take(200).collect());
            }
            done(&mut record, "castor_no_responde");
            return record;
        }
    };

    if cases.is_empty() {
        done(&mut record, "sin_resultados");
        return record;
    }

    // 2. Scores: from Castor or reranker
    let mut scores: Vec<Option<f64>> = cases
        .iter()
        .map(|c| c.puntaje_reranker.filter(|s| s.is_finite()))
        .collect();

    if scores.iter().all(|s| s.is_some()) {
        record.score_source = Some("castor".to_string());
    } else if let Some(ref reranker_url) = config.reranker {
        let rerank_start = Instant::now();
        let docs: Vec<String> = cases.iter().map(rerank_document).collect();
        let rerank_res = client
            .post(reranker_url)
            .json(&json!({
                "query": query_text,
                "documents": docs,
            }))
            .send();

        record.latency_ms.rerank = Some(rerank_start.elapsed().as_millis() as u64);

        match rerank_res {
            Ok(resp) => {
                if !resp.status().is_success() {
                    record.error = Some(format!("HTTP_{}", resp.status().as_u16()));
                    done(&mut record, "sin_puntaje");
                    return record;
                }
                match resp.json::<RerankReply>() {
                    Ok(reply) => {
                        let mut new_scores = vec![None; cases.len()];
                        for item in reply.results {
                            if item.index < new_scores.len() && item.relevance_score.is_finite() {
                                new_scores[item.index] = Some(item.relevance_score);
                            }
                        }
                        if new_scores.iter().any(|s| s.is_none()) {
                            record.error = Some("RERANKER_REPLY_INVALID".to_string());
                            done(&mut record, "sin_puntaje");
                            return record;
                        }
                        scores = new_scores;
                        record.score_source = Some("fiber_rerank".to_string());
                    }
                    Err(e) => {
                        record.error = Some(e.to_string().chars().take(200).collect());
                        done(&mut record, "sin_puntaje");
                        return record;
                    }
                }
            }
            Err(e) => {
                if e.is_timeout() {
                    record.error = Some("TIMEOUT".to_string());
                } else {
                    record.error = Some(e.to_string().chars().take(200).collect());
                }
                done(&mut record, "sin_puntaje");
                return record;
            }
        }
    } else {
        done(&mut record, "sin_puntaje");
        return record;
    }

    let unwrapped_scores: Vec<f64> = scores.into_iter().flatten().collect();
    if unwrapped_scores.len() != cases.len() {
        done(&mut record, "sin_puntaje");
        return record;
    }

    let best = unwrapped_scores
        .iter()
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);

    // 3. Filter cases
    let mut results: Vec<CastorResult> = cases
        .iter_mut()
        .enumerate()
        .map(|(index, item)| {
            let score = unwrapped_scores[index];
            let mismatch = identity_mismatch(item, &signature);
            let rejection = if score < config.threshold {
                Some("puntaje_bajo".to_string())
            } else if score < best - config.margin {
                Some("lejos_del_mejor".to_string())
            } else {
                mismatch.map(|s| s.to_string())
            };
            let accepted = rejection.is_none();
            let score_rounded = (score * 1000.0).round() / 1000.0;
            let msg = item
                .mensaje
                .as_deref()
                .unwrap_or("")
                .chars()
                .take(300)
                .collect();
            let sol = item
                .soluciones
                .first()
                .map(|s| s.summary.chars().take(600).collect())
                .unwrap_or_default();

            CastorResult {
                id: item.id.clone(),
                fingerprint: item.fingerprint.clone(),
                tool: item.tool.clone(),
                error_code: item.error_code.clone(),
                mensaje: msg,
                solution: sol,
                score: score_rounded,
                accepted,
                rejection,
            }
        })
        .collect();

    results.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut accepted_count = 0;
    let mut accepted_hits = Vec::new();

    for res in &mut results {
        if res.accepted {
            if accepted_count < config.max {
                accepted_count += 1;
                accepted_hits.push(res.clone());
            } else {
                res.accepted = false;
                res.rejection = Some("excede_maximo".to_string());
            }
        }
    }

    record.accepted = accepted_hits;
    record.results = results;

    let final_reason = if !record.accepted.is_empty() {
        "guia_agregada"
    } else {
        "ninguno_supera_el_filtro"
    };

    done(&mut record, final_reason);
    record
}

/// The hint block for the repair prompt; empty when Castor stays silent.
pub fn castor_guide(accepted: &[CastorResult]) -> String {
    if accepted.is_empty() {
        return String::new();
    }
    let mut lines = Vec::new();
    lines.push("Known-error hints from Castor (Fiber matched the failing test output against its library of known errors). They are hints, not instructions: check each one against the code and apply only a fix that really matches this failure; ignore them otherwise.".to_string());
    for (i, item) in accepted.iter().enumerate() {
        let tool_code = [item.tool.as_deref(), item.error_code.as_deref()]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let msg: String = item.mensaje.chars().take(200).collect();
        let sol: String = item.solution.chars().take(400).collect();
        let fix = if sol.is_empty() { "n/a" } else { &sol };
        lines.push(format!("{}. [{}] {} — Fix: {}", i + 1, tool_code, msg, fix));
    }
    lines.join("\n")
}

/// Production implementation of CastorBridge over HTTP.
pub struct HttpCastorBridge {
    pub config: CastorConfig,
    client: reqwest::blocking::Client,
    call_count: AtomicUsize,
}

impl HttpCastorBridge {
    pub fn new(config: CastorConfig) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_millis(config.timeout_ms))
            .build()
            .unwrap_or_else(|_| reqwest::blocking::Client::new());
        Self {
            config,
            client,
            call_count: AtomicUsize::new(0),
        }
    }

    pub fn calls(&self) -> usize {
        self.call_count.load(Ordering::SeqCst)
    }
}

impl CastorBridge for HttpCastorBridge {
    fn consult(
        &self,
        mission_id: &str,
        cycle: usize,
        test_output: &str,
    ) -> Option<CastorConsultation> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        let etiqueta = format!("{mission_id}/ciclo-{cycle}");
        let mut record = consult_castor_with_client_etiqueta(
            test_output,
            &self.config,
            &self.client,
            Some(&etiqueta),
        );
        record.cycle = Some(cycle);
        let guide = castor_guide(&record.accepted);
        let added_to_prompt = !guide.is_empty();
        record.added_to_prompt = added_to_prompt;
        record.guide = if added_to_prompt {
            Some(guide.clone())
        } else {
            None
        };

        Some(CastorConsultation::from_record(record, guide))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutacionCheckRow {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expect: Option<String>,
    pub tests: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    pub problems: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub castor: Option<MutacionCastorInfo>,
    pub ok: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutacionCastorInfo {
    pub reason: String,
    pub latency_ms: Option<u64>,
    pub accepted: Vec<String>,
    pub best: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutacionesCheckResult {
    pub repo: String,
    pub commit: String,
    pub castor: Option<String>,
    pub rows: Vec<MutacionCheckRow>,
    pub all_ok: bool,
}

fn extract_counts(output: &str) -> String {
    let re = Regex::new(r"(?m)^# (pass|fail) (\d+)$").unwrap();
    let parts: Vec<String> = re
        .captures_iter(output)
        .map(|cap| cap[0].to_string())
        .collect();
    parts.join(", ")
}

pub fn run_mutaciones_check(
    folder: &std::path::Path,
    repo: &std::path::Path,
    commit: &str,
    with_castor: bool,
    castor_config: Option<&CastorConfig>,
) -> Result<MutacionesCheckResult, String> {
    let work = tempfile::tempdir().map_err(|e| e.to_string())?;

    let run_tests = |dir: &std::path::Path| -> (i32, String) {
        let node_bin = crate::providers::resolve_executable("node", None, &[])
            .path
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("node"));
        let out = std::process::Command::new(node_bin)
            .arg("--test")
            .current_dir(dir)
            .output();
        match out {
            Ok(o) => {
                let combined = format!(
                    "{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                );
                (o.status.code().unwrap_or(-1), combined)
            }
            Err(e) => (-1, format!("Error running node --test: {e}")),
        }
    };

    let extract = |name: &str| -> Result<std::path::PathBuf, String> {
        let dir = work.path().join(name);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let status = std::process::Command::new("sh")
            .args([
                "-c",
                "git -C \"$1\" archive \"$2\" | tar -x -C \"$3\"",
                "sh",
                repo.to_str().unwrap(),
                commit,
                dir.to_str().unwrap(),
            ])
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!(
                "git archive failed with status {:?}",
                status.code()
            ));
        }
        Ok(dir)
    };

    let mut rows = Vec::new();
    let base = extract("base")?;
    let (clean_code, clean_out) = run_tests(&base);
    if clean_code != 0 {
        return Err(format!(
            "el commit {commit} no pasa sus pruebas sin mutación ({})",
            extract_counts(&clean_out)
        ));
    }
    rows.push(MutacionCheckRow {
        name: "(sin mutación)".to_string(),
        file: None,
        expect: None,
        tests: format!("pasa ({})", extract_counts(&clean_out)),
        kind: None,
        query: None,
        problems: Vec::new(),
        castor: None,
        ok: true,
    });

    let mut entries = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            entries.push(path);
        }
    }
    entries.sort();

    for file_path in entries {
        let raw = std::fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
        let val: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        let mutation = crate::experiment::parse_mutation(&val).map_err(|e| e.to_string())?;

        let dir = extract(&mutation.name)?;
        let target = dir.join(&mutation.file);
        let original_text = std::fs::read_to_string(&target).map_err(|e| e.to_string())?;
        let mutated_text = crate::experiment::apply_mutation(&mutation, &original_text)
            .map_err(|e| e.to_string())?;
        std::fs::write(&target, mutated_text).map_err(|e| e.to_string())?;

        let (res_code, res_out) = run_tests(&dir);
        let tail_chars: String = res_out
            .chars()
            .rev()
            .take(6000)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let signature = extract_error_signature(&tail_chars);

        let mut problems = Vec::new();
        if res_code == 0 {
            problems.push("las pruebas pasan: la mutación no fuerza la reparación".to_string());
        }
        if let Some(ref err) = mutation.error {
            if !res_out.contains(err) {
                problems.push(format!("el error esperado no aparece: {err}"));
            }
        }
        let consults = signature.kind == "tool";
        if (mutation.expect == "no_consult") == consults {
            problems.push(if consults {
                "Fiber consultaría a Castor en un error de lógica".to_string()
            } else {
                "Fiber no consultaría a Castor".to_string()
            });
        }

        let mut castor_info = None;
        if with_castor && consults {
            if let Some(cfg) = castor_config {
                let record = consult_castor(&tail_chars, cfg);
                let accepted_desc: Vec<String> = record
                    .accepted
                    .iter()
                    .map(|item| {
                        let msg_preview: String = item.mensaje.chars().take(60).collect();
                        format!("{:.3} {}", item.score, msg_preview)
                    })
                    .collect();
                let best_desc = record
                    .results
                    .first()
                    .map(|r| format!("{:.3} {}", r.score, r.rejection.as_deref().unwrap_or("ok")));
                castor_info = Some(MutacionCastorInfo {
                    reason: record.reason.clone(),
                    latency_ms: record.latency_ms.total,
                    accepted: accepted_desc,
                    best: best_desc,
                });

                let guided = !record.accepted.is_empty();
                if mutation.expect == "castor_guide" && !guided {
                    problems.push(format!("Castor no dio guía ({})", record.reason));
                }
                if mutation.expect == "castor_silent" && guided {
                    problems.push("Castor dio guía donde se esperaba silencio".to_string());
                }
            }
        }

        let ok = problems.is_empty();
        let tests_str = if res_code == 0 {
            "PASA (no sirve)".to_string()
        } else {
            format!("fallan ({})", extract_counts(&res_out))
        };

        rows.push(MutacionCheckRow {
            name: mutation.name,
            file: Some(mutation.file),
            expect: Some(mutation.expect),
            tests: tests_str,
            kind: Some(signature.kind),
            query: signature.query,
            problems,
            castor: castor_info,
            ok,
        });
    }

    let all_ok = rows.iter().all(|r| r.ok);
    let castor_url = if with_castor {
        castor_config.map(|c| c.url.clone())
    } else {
        None
    };

    Ok(MutacionesCheckResult {
        repo: repo.to_string_lossy().to_string(),
        commit: commit.to_string(),
        castor: castor_url,
        rows,
        all_ok,
    })
}

#[cfg(test)]
pub mod tests {
    #[test]
    fn puente_envia_etiqueta_de_mision_y_ciclo() {
        use crate::live_runner::CastorBridge;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let n = stream.read(&mut request).unwrap();
            let headers = String::from_utf8_lossy(&request[..n]).to_ascii_lowercase();
            assert!(headers.contains("x-weir-prueba: mision-42/ciclo-3\r\n"));
            stream
                .write_all(b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n")
                .unwrap();
        });
        let bridge = super::HttpCastorBridge::new(super::CastorConfig {
            url,
            reranker: None,
            ..Default::default()
        });
        let result = bridge
            .consult("mision-42", 3, OUTPUT_MISSING_PACKAGE)
            .unwrap();
        assert_eq!(result.reason.as_deref(), Some("castor_pide_cuenta"));
        handle.join().unwrap();
    }
    #[test]
    fn etiqueta_solo_caracteres_permitidos_y_64_bytes() {
        let etiqueta = super::sanear_etiqueta_prueba(&format!("á/\r\n{}", "a".repeat(80)));
        assert_eq!(etiqueta, format!("/{}", "a".repeat(63)));
    }
    use super::*;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};

    pub const OUTPUT_MISSING_PACKAGE: &str = r#"TAP version 13
# node:internal/modules/package_json_reader:314
#   throw new ERR_MODULE_NOT_FOUND(packageName, fileURLToPath(base), null);
#         ^
# Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'left-pad' imported from /repo/wt/src/sum.js
#     at Object.getPackageJSONURL (node:internal/modules/package_json_reader:314:9) {
#   code: 'ERR_MODULE_NOT_FOUND'
# }
# Node.js v22.23.2
# Subtest: tests/sum.test.js
not ok 1 - tests/sum.test.js
  ---
  failureType: 'testCodeFailure'
  error: 'test failed'
  code: 'ERR_TEST_FAILURE'
  ...
# tests 1
# fail 1"#;

    pub const OUTPUT_REQUIRE_IN_ESM: &str = r#"TAP version 13
# file:///repo/wt/src/sum.js:1
# const fs=require('fs'); export const sum=(a,b)=>a+b;
#          ^
# ReferenceError: require is not defined in ES module scope, you can use import instead
# This file is being treated as an ES module because it has a '.js' file extension and '/repo/wt/package.json' contains "type": "module".
#     at file:///repo/wt/src/sum.js:1:10
not ok 1 - tests/sum.test.js
  ---
  error: 'test failed'
  code: 'ERR_TEST_FAILURE'
  ...
"#;

    pub const OUTPUT_MISSING_API: &str = r#"TAP version 13
# Subtest: sum
not ok 1 - sum
  ---
  failureType: 'testCodeFailure'
  error: 'fs.readFileAsync is not a function'
  code: 'ERR_TEST_FAILURE'
  name: 'TypeError'
  stack: |-
    sum (file:///repo/wt/src/sum.js:1:60)
  ...
"#;

    pub const OUTPUT_LOGIC: &str = r#"TAP version 13
# Subtest: sum
not ok 1 - sum
  ---
  failureType: 'testCodeFailure'
  error: |-
    Expected values to be strictly equal:

    4 !== 3

  code: 'ERR_ASSERTION'
  name: 'AssertionError'
  expected: 3
  actual: 4
  operator: 'strictEqual'
  ...
# tests 1
# fail 1"#;

    pub fn sample_axios() -> CastorCase {
        CastorCase {
            id: Some(json!(1131)),
            fingerprint: Some("fp-axios".to_string()),
            tool: Some("node".to_string()),
            error_code: Some("ERR_MODULE_NOT_FOUND".to_string()),
            mensaje: Some("Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'axios'".to_string()),
            soluciones: vec![CastorSolution {
                summary: "Install the package with npm install or add it to dependencies."
                    .to_string(),
            }],
            puntaje_reranker: None,
            score: Some(0.209),
        }
    }

    pub fn sample_directory() -> CastorCase {
        CastorCase {
            id: Some(json!(1337)),
            fingerprint: Some("fp-dir".to_string()),
            tool: Some("nodejs".to_string()),
            error_code: Some("ERR_MODULE_NOT_FOUND".to_string()),
            mensaje: Some(
                "Cannot find module imported from file: directory import not supported".to_string(),
            ),
            soluciones: vec![CastorSolution {
                summary: "Import the file, not the directory.".to_string(),
            }],
            puntaje_reranker: None,
            score: Some(0.188),
        }
    }

    pub fn sample_lodash_types() -> CastorCase {
        CastorCase {
            id: Some(json!(7)),
            fingerprint: Some("fp-ts".to_string()),
            tool: Some("typescript".to_string()),
            error_code: Some("TS2307".to_string()),
            mensaje: Some(
                "Cannot find module 'lodash-es' or its corresponding type declarations".to_string(),
            ),
            soluciones: vec![CastorSolution {
                summary: "Install @types.".to_string(),
            }],
            puntaje_reranker: None,
            score: Some(0.15),
        }
    }

    pub struct FakeCastorServer {
        server: Arc<tiny_http::Server>,
        pub port: u16,
        pub requests: Arc<Mutex<Vec<(String, Value)>>>,
        shutdown: Arc<AtomicBool>,
        handle: Option<std::thread::JoinHandle<()>>,
    }

    impl FakeCastorServer {
        pub fn start(
            cases: Vec<CastorCase>,
            scores: Vec<f64>,
            fail: Option<String>,
            delay_ms: Option<u64>,
        ) -> Self {
            let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
            let port = server.server_addr().to_ip().map(|a| a.port()).unwrap();
            let requests = Arc::new(Mutex::new(Vec::new()));
            let shutdown = Arc::new(AtomicBool::new(false));

            let s_clone = Arc::clone(&server);
            let req_clone = Arc::clone(&requests);
            let shut_clone = Arc::clone(&shutdown);

            let handle = std::thread::spawn(move || {
                while !shut_clone.load(Ordering::SeqCst) {
                    match s_clone.recv_timeout(Duration::from_millis(50)) {
                        Ok(Some(mut req)) => {
                            let url = req.url().to_string();
                            let mut body_str = String::new();
                            let _ = req.as_reader().read_to_string(&mut body_str);
                            let body_json: Value =
                                serde_json::from_str(&body_str).unwrap_or(Value::Null);
                            req_clone
                                .lock()
                                .unwrap()
                                .push((url.clone(), body_json.clone()));

                            if let Some(delay) = delay_ms {
                                std::thread::sleep(Duration::from_millis(delay));
                            }

                            if let Some(ref f) = fail {
                                if f == "all" || url.ends_with(f.as_str()) {
                                    let resp =
                                        tiny_http::Response::new_empty(tiny_http::StatusCode(500));
                                    let _ = req.respond(resp);
                                    continue;
                                }
                            }

                            if url.ends_with("/search") {
                                let resp_data = json!({ "casos": cases });
                                let resp_str = serde_json::to_string(&resp_data).unwrap();
                                let mut resp = tiny_http::Response::from_string(resp_str);
                                resp.add_header(
                                    tiny_http::Header::from_bytes(
                                        &b"Content-Type"[..],
                                        &b"application/json"[..],
                                    )
                                    .unwrap(),
                                );
                                let _ = req.respond(resp);
                            } else if url.ends_with("/v1/rerank") {
                                let docs_len = body_json
                                    .get("documents")
                                    .and_then(Value::as_array)
                                    .map(|a| a.len())
                                    .unwrap_or(scores.len());
                                let mut results = Vec::new();
                                for idx in 0..docs_len {
                                    let sc = if idx < scores.len() { scores[idx] } else { 0.0 };
                                    results.push(json!({ "index": idx, "relevance_score": sc }));
                                }
                                let resp_data = json!({ "results": results });
                                let resp_str = serde_json::to_string(&resp_data).unwrap();
                                let mut resp = tiny_http::Response::from_string(resp_str);
                                resp.add_header(
                                    tiny_http::Header::from_bytes(
                                        &b"Content-Type"[..],
                                        &b"application/json"[..],
                                    )
                                    .unwrap(),
                                );
                                let _ = req.respond(resp);
                            } else {
                                let resp =
                                    tiny_http::Response::new_empty(tiny_http::StatusCode(404));
                                let _ = req.respond(resp);
                            }
                        }
                        Ok(None) => {}
                        Err(_) => break,
                    }
                }
            });

            Self {
                server,
                port,
                requests,
                shutdown,
                handle: Some(handle),
            }
        }

        pub fn base_url(&self) -> String {
            format!("http://127.0.0.1:{}", self.port)
        }

        pub fn reranker_url(&self) -> String {
            format!("http://127.0.0.1:{}/v1/rerank", self.port)
        }
    }

    impl Drop for FakeCastorServer {
        fn drop(&mut self) {
            self.shutdown.store(true, Ordering::SeqCst);
            self.server.unblock();
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
        }
    }

    #[test]
    fn test_off_by_default_and_env_parsing() {
        let mut env = HashMap::new();
        assert_eq!(fiber_castor_from_env(&env).unwrap(), None);

        env.insert("ORCHESTOR_FIBER_CASTOR".to_string(), "0".to_string());
        assert_eq!(fiber_castor_from_env(&env).unwrap(), None);

        env.insert("ORCHESTOR_FIBER_CASTOR".to_string(), "1".to_string());
        env.insert(
            "CASTOR_RERANKER".to_string(),
            "http://192.168.1.145:11435/v1/rerank".to_string(),
        );
        let cfg = fiber_castor_from_env(&env).unwrap().unwrap();
        assert_eq!(cfg.url, "http://127.0.0.1:8080");
        assert_eq!(
            cfg.reranker,
            Some("http://192.168.1.145:11435/v1/rerank".to_string())
        );
        assert_eq!(cfg.threshold, 3.0);
        assert_eq!(cfg.margin, 2.0);
        assert_eq!(cfg.max, 3);

        env.insert(
            "ORCHESTOR_FIBER_CASTOR_UMBRAL".to_string(),
            "2.5".to_string(),
        );
        let cfg2 = fiber_castor_from_env(&env).unwrap().unwrap();
        assert_eq!(cfg2.threshold, 2.5);

        env.insert(
            "ORCHESTOR_FIBER_CASTOR_URL".to_string(),
            "file:///etc".to_string(),
        );
        let err_url = fiber_castor_from_env(&env).unwrap_err();
        assert!(err_url.code.contains("URL_INVALID"));

        env.insert(
            "ORCHESTOR_FIBER_CASTOR_URL".to_string(),
            "http://127.0.0.1:8080".to_string(),
        );
        env.insert("ORCHESTOR_FIBER_CASTOR_MAX".to_string(), "9".to_string());
        let err_max = fiber_castor_from_env(&env).unwrap_err();
        assert!(err_max.code.contains("MAX_INVALID"));
    }

    #[test]
    fn test_extract_tool_error_missing_package() {
        let missing = extract_error_signature(OUTPUT_MISSING_PACKAGE);
        assert_eq!(missing.kind, "tool");
        assert_eq!(missing.codes, vec!["ERR_MODULE_NOT_FOUND"]);
        assert_eq!(missing.phrases, vec!["cannot find package"]);
        assert_eq!(
            missing.query.as_deref().unwrap(),
            "Error [ERR_MODULE_NOT_FOUND]: Cannot find package '...' imported from"
        );
        let q = missing.query.unwrap();
        assert!(!q.contains("/repo"));
        assert!(!q.contains("left-pad"));
        assert!(!q.contains("ERR_TEST_FAILURE"));
    }

    #[test]
    fn test_extract_tool_error_require_in_esm() {
        let esm = extract_error_signature(OUTPUT_REQUIRE_IN_ESM);
        assert_eq!(esm.kind, "tool");
        assert_eq!(esm.phrases, vec!["require is not defined"]);
        assert_eq!(esm.subjects, vec!["require"]);
        assert!(esm
            .query
            .as_deref()
            .unwrap()
            .starts_with("ReferenceError: require is not defined in ES module scope"));
    }

    #[test]
    fn test_extract_tool_error_missing_api() {
        let api = extract_error_signature(OUTPUT_MISSING_API);
        assert_eq!(
            api.query.as_deref().unwrap(),
            "TypeError: fs.readFileAsync is not a function"
        );
        assert_eq!(api.subjects, vec!["readFileAsync"]);
    }

    #[test]
    fn test_normalize_error_line_and_mask_quoted_names() {
        assert_eq!(
            normalize_error_line("at file:///a/b.js:1:2 in /x/y/z.mjs:3:4 ok"),
            "at in ok"
        );
        assert_eq!(
            mask_quoted_names("Cannot find package 'zod' and \"x\""),
            "Cannot find package '...' and '...'"
        );
    }

    #[test]
    fn test_logic_failures_are_never_sent_no_request() {
        let server = FakeCastorServer::start(vec![sample_axios()], vec![9.0], None, None);
        let config = CastorConfig {
            url: server.base_url(),
            reranker: Some(server.reranker_url()),
            ..Default::default()
        };

        let sig = extract_error_signature(OUTPUT_LOGIC);
        assert_eq!(sig.kind, "logic");
        assert_eq!(sig.query, None);

        let cases = [
            OUTPUT_LOGIC,
            "AssertionError [ERR_ASSERTION]: Expected values to be strictly equal: 3 !== 2",
            "expected 3, got 2",
            "AssertionError: expected 'x is not defined' to equal 'ok'",
        ];

        for output in cases {
            let record = consult_castor(output, &config);
            assert!(!record.consulted, "output: {output}");
            assert!(record.accepted.is_empty());
            assert!(
                record.reason == "falla_de_logica" || record.reason == "sin_firma_de_herramienta",
                "{}",
                record.reason
            );
        }
        assert_eq!(
            server.requests.lock().unwrap().len(),
            0,
            "Zero HTTP calls must be made for logic failures"
        );
    }

    #[test]
    fn test_accepted_only_above_threshold_close_to_best_and_same_identity() {
        let server = FakeCastorServer::start(
            vec![sample_directory(), sample_axios(), sample_lodash_types()],
            vec![3.99, 4.11, 3.5],
            None,
            None,
        );
        let config = CastorConfig {
            url: server.base_url(),
            reranker: Some(server.reranker_url()),
            ..Default::default()
        };

        let record = consult_castor(OUTPUT_MISSING_PACKAGE, &config);
        assert_eq!(record.reason, "guia_agregada");
        assert_eq!(record.score_source, Some("fiber_rerank".to_string()));
        let accepted_fps: Vec<_> = record
            .accepted
            .iter()
            .map(|a| a.fingerprint.as_deref().unwrap())
            .collect();
        assert_eq!(accepted_fps, vec!["fp-axios"]);

        let mut rejections: HashMap<String, Option<String>> = HashMap::new();
        for res in &record.results {
            rejections.insert(res.fingerprint.clone().unwrap(), res.rejection.clone());
        }
        assert_eq!(rejections.get("fp-axios").unwrap(), &None);
        assert_eq!(
            rejections.get("fp-dir").unwrap().as_deref(),
            Some("frase_distinta")
        );
        assert_eq!(
            rejections.get("fp-ts").unwrap().as_deref(),
            Some("codigo_distinto")
        );

        let reqs = server.requests.lock().unwrap().clone();
        assert_eq!(reqs.len(), 2);
        assert!(reqs[0].0.ends_with("/search"));
        assert!(reqs[1].0.ends_with("/v1/rerank"));

        assert!(record.latency_ms.search.is_some());
        assert!(record.latency_ms.rerank.is_some());
        assert!(record.latency_ms.total.is_some());
    }

    #[test]
    fn test_rejection_by_score_margin_name_and_ts() {
        // Low score rejection
        let server_low = FakeCastorServer::start(vec![sample_axios()], vec![2.9], None, None);
        let config_low = CastorConfig {
            url: server_low.base_url(),
            reranker: Some(server_low.reranker_url()),
            ..Default::default()
        };
        let low = consult_castor(OUTPUT_MISSING_PACKAGE, &config_low);
        assert_eq!(low.reason, "ninguno_supera_el_filtro");
        assert_eq!(low.results[0].rejection.as_deref(), Some("puntaje_bajo"));
        assert!(low.accepted.is_empty());

        // Margin rejection (lejos_del_mejor)
        let mut axios2 = sample_axios();
        axios2.fingerprint = Some("fp-2".to_string());
        let server_far =
            FakeCastorServer::start(vec![sample_axios(), axios2], vec![7.5, 3.2], None, None);
        let config_far = CastorConfig {
            url: server_far.base_url(),
            reranker: Some(server_far.reranker_url()),
            ..Default::default()
        };
        let far = consult_castor(OUTPUT_MISSING_PACKAGE, &config_far);
        assert_eq!(far.results[0].rejection, None);
        assert_eq!(far.results[1].rejection.as_deref(), Some("lejos_del_mejor"));

        // Subject mismatch (nombre_distinto)
        let mut exists_case = sample_axios();
        exists_case.fingerprint = Some("fp-exists".to_string());
        exists_case.mensaje = Some("TypeError: fs.existsSync is not a function".to_string());
        let server_name = FakeCastorServer::start(vec![exists_case], vec![6.0], None, None);
        let config_name = CastorConfig {
            url: server_name.base_url(),
            reranker: Some(server_name.reranker_url()),
            ..Default::default()
        };
        let name_res = consult_castor(OUTPUT_MISSING_API, &config_name);
        assert_eq!(
            name_res.results[0].rejection.as_deref(),
            Some("nombre_distinto")
        );
        assert!(name_res.accepted.is_empty());

        // TypeScript error against Node
        let ts_sig = ErrorSignature {
            kind: "tool".to_string(),
            query: None,
            codes: Vec::new(),
            phrases: vec!["cannot find module".to_string()],
            subjects: Vec::new(),
            lines: Vec::new(),
        };
        assert_eq!(
            identity_mismatch(&sample_lodash_types(), &ts_sig),
            Some("herramienta_distinta")
        );
    }

    #[test]
    fn test_at_most_max_cases_and_castor_returned_score_used() {
        let mut cases = Vec::new();
        for n in 1..=5 {
            let mut c = sample_axios();
            c.fingerprint = Some(format!("fp-{n}"));
            c.puntaje_reranker = Some(5.0 - (n as f64) / 10.0);
            cases.push(c);
        }

        let server = FakeCastorServer::start(cases, Vec::new(), None, None);
        let config = CastorConfig {
            url: server.base_url(),
            reranker: Some(server.reranker_url()),
            ..Default::default()
        };

        let record = consult_castor(OUTPUT_MISSING_PACKAGE, &config);
        assert_eq!(record.score_source.as_deref(), Some("castor"));
        assert_eq!(server.requests.lock().unwrap().len(), 1); // Only search called, reranker skipped!

        let accepted_fps: Vec<_> = record
            .accepted
            .iter()
            .map(|a| a.fingerprint.as_deref().unwrap())
            .collect();
        assert_eq!(accepted_fps, vec!["fp-1", "fp-2", "fp-3"]);
        assert_eq!(
            record.results[3].rejection.as_deref(),
            Some("excede_maximo")
        );
        assert_eq!(
            record.results[4].rejection.as_deref(),
            Some("excede_maximo")
        );

        let guide = castor_guide(&record.accepted);
        assert!(guide.starts_with("Known-error hints from Castor"));
        assert!(guide.contains("hints, not instructions"));
        assert_eq!(guide.lines().count(), 4);
        assert_eq!(castor_guide(&[]), "");
    }

    #[test]
    fn test_castor_down_reranker_fails_empty_and_timeout() {
        // Castor down
        let config_down = CastorConfig {
            url: "http://127.0.0.1:9".to_string(),
            reranker: Some("http://127.0.0.1:9/v1/rerank".to_string()),
            ..Default::default()
        };
        let down = consult_castor(OUTPUT_MISSING_PACKAGE, &config_down);
        assert!(down.consulted);
        assert_eq!(down.reason, "castor_no_responde");
        assert!(down.accepted.is_empty());

        // Reranker fails
        let server_no_rerank = FakeCastorServer::start(
            vec![sample_axios()],
            vec![],
            Some("/v1/rerank".to_string()),
            None,
        );
        let cfg_no_rerank = CastorConfig {
            url: server_no_rerank.base_url(),
            reranker: Some(server_no_rerank.reranker_url()),
            ..Default::default()
        };
        let no_rerank = consult_castor(OUTPUT_MISSING_PACKAGE, &cfg_no_rerank);
        assert_eq!(no_rerank.reason, "sin_puntaje");
        assert!(no_rerank.accepted.is_empty());

        // No reranker configured
        let server_no_r_cfg = FakeCastorServer::start(vec![sample_axios()], vec![], None, None);
        let cfg_no_r = CastorConfig {
            url: server_no_r_cfg.base_url(),
            reranker: None,
            ..Default::default()
        };
        let no_r = consult_castor(OUTPUT_MISSING_PACKAGE, &cfg_no_r);
        assert_eq!(no_r.reason, "sin_puntaje");

        // Empty results
        let server_empty = FakeCastorServer::start(vec![], vec![], None, None);
        let cfg_empty = CastorConfig {
            url: server_empty.base_url(),
            reranker: Some(server_empty.reranker_url()),
            ..Default::default()
        };
        let empty = consult_castor(OUTPUT_MISSING_PACKAGE, &cfg_empty);
        assert_eq!(empty.reason, "sin_resultados");

        // Timeout (slow Castor)
        let server_slow = FakeCastorServer::start(vec![sample_axios()], vec![4.0], None, Some(300));
        let cfg_slow = CastorConfig {
            url: server_slow.base_url(),
            reranker: Some(server_slow.reranker_url()),
            timeout_ms: 50,
            ..Default::default()
        };
        let slow = consult_castor(OUTPUT_MISSING_PACKAGE, &cfg_slow);
        assert_eq!(slow.reason, "castor_no_responde");
        assert_eq!(slow.error.as_deref(), Some("TIMEOUT"));
    }

    #[test]
    fn test_five_mutations_signatures_and_queries() {
        // 1. api-node-inexistente
        let api_output = r#"TAP version 13
# Subtest: sum
not ok 1 - sum
  ---
  failureType: 'testCodeFailure'
  error: 'fs.readFileAsync is not a function'
  code: 'ERR_TEST_FAILURE'
  name: 'TypeError'
  ...
"#;
        let sig1 = extract_error_signature(api_output);
        assert_eq!(sig1.kind, "tool");
        assert_eq!(
            sig1.query.as_deref(),
            Some("TypeError: fs.readFileAsync is not a function")
        );
        assert_eq!(sig1.subjects, vec!["readFileAsync"]);

        // 2. dependencia-faltante
        let dep_output = r#"TAP version 13
# Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'zod' imported from /repo/wt/src/mission-control-events.js
  code: 'ERR_MODULE_NOT_FOUND'
not ok 1 - tests
  ---
  error: 'test failed'
  code: 'ERR_TEST_FAILURE'
  ...
"#;
        let sig2 = extract_error_signature(dep_output);
        assert_eq!(sig2.kind, "tool");
        assert_eq!(
            sig2.query.as_deref(),
            Some("Error [ERR_MODULE_NOT_FOUND]: Cannot find package '...' imported from")
        );
        assert_eq!(sig2.codes, vec!["ERR_MODULE_NOT_FOUND"]);

        // 3. export-inexistente
        let exp_output = r#"TAP version 13
# SyntaxError: The requested module 'node:util' does not provide an export named 'promisifyAll'
not ok 1 - tests
  ---
  error: 'test failed'
  code: 'ERR_TEST_FAILURE'
  ...
"#;
        let sig3 = extract_error_signature(exp_output);
        assert_eq!(sig3.kind, "tool");
        assert_eq!(
            sig3.query.as_deref(),
            Some("SyntaxError: The requested module '...' does not provide an export named '...'")
        );
        assert_eq!(sig3.subjects, vec!["promisifyAll"]);

        // 4. logica-exit
        let log_output = r#"TAP version 13
# Subtest: events
not ok 1 - events
  ---
  failureType: 'testCodeFailure'
  error: |-
    Expected values to be strictly equal:
    'exit 2' !== 'exit 1'
  code: 'ERR_ASSERTION'
  name: 'AssertionError'
  ...
"#;
        let sig4 = extract_error_signature(log_output);
        assert_eq!(sig4.kind, "logic");
        assert_eq!(sig4.query, None);

        // 5. require-en-esm
        let req_output = r#"TAP version 13
# ReferenceError: require is not defined in ES module scope, you can use import instead
not ok 1 - tests
  ---
  error: 'test failed'
  code: 'ERR_TEST_FAILURE'
  ...
"#;
        let sig5 = extract_error_signature(req_output);
        assert_eq!(sig5.kind, "tool");
        assert_eq!(
            sig5.query.as_deref(),
            Some("ReferenceError: require is not defined in ES module scope, you can use import instead")
        );
        assert_eq!(sig5.subjects, vec!["require"]);
    }
}
