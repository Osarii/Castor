use serde::{Deserialize, Serialize};

use crate::mission::VeredictoAuditoria;
use crate::mission_orchestration::HallazgoAuditor;
use crate::runner::diagnostic_text;

#[derive(Debug, Deserialize)]
pub(super) struct AuditorJson {
    pub verdict: String,
    #[serde(default)]
    pub findings: Vec<HallazgoAuditor>,
}

#[derive(Clone, Debug, Serialize)]
pub(super) struct DictamenAuditor {
    pub audit_findings: Vec<HallazgoAuditor>,
    pub audit_raw_verdict: Option<String>,
    pub audit_response_excerpt: String,
}

pub(super) fn resolver_veredicto_auditor(verdict: &str, findings: &[HallazgoAuditor]) -> Result<VeredictoAuditoria, String> {
    let estilo_solo = !findings.is_empty() && findings.iter().all(|f| f.severity.as_deref() == Some("low"));
    match verdict.trim().to_ascii_uppercase().as_str() {
        "PASS" => Ok(VeredictoAuditoria::Pass),
        "REPAIR" if estilo_solo => Ok(VeredictoAuditoria::Pass),
        "REPAIR" => Ok(VeredictoAuditoria::Repair),
        "BLOCK" => Ok(VeredictoAuditoria::Block),
        otro => Err(format!("AUDITOR_VERDICT_INVALID: {}", sanear_texto(otro, 200))),
    }
}

pub(super) fn sanear_hallazgos(findings: Vec<HallazgoAuditor>) -> Vec<HallazgoAuditor> {
    findings.into_iter().take(20).map(|f| HallazgoAuditor {
        file: sanear_texto(&f.file, 200),
        message: sanear_texto(&f.message, 600),
        severity: Some(match f.severity.as_deref().unwrap_or("").trim().to_ascii_lowercase().as_str() {
            "low" => "low",
            "medium" => "medium",
            "high" => "high",
            _ => "unknown",
        }.into()),
    }).collect()
}

pub(super) fn sanear_texto(texto: &str, limite: usize) -> String {
    let mut seguro = texto.to_string();
    for (nombre, valor) in std::env::vars() {
        let nombre = nombre.to_ascii_uppercase();
        if valor.len() >= 4 && ["KEY", "TOKEN", "SECRET", "PASSWORD", "CREDENTIAL", "AUTH"]
            .iter().any(|marca| nombre.contains(marca)) {
            seguro = seguro.replace(&valor, "[REDACTADO]");
        }
    }
    while let Some(inicio) = seguro.find("-----BEGIN ") {
        let fin = seguro[inicio..].find("-----END ").and_then(|pos| {
            let desde = inicio + pos + "-----END ".len();
            seguro[desde..].find("-----").map(|n| desde + n + 5)
        }).unwrap_or(seguro.len());
        seguro.replace_range(inicio..fin, "[REDACTADO]");
    }
    let mut i = 0;
    let mut salida = String::new();
    // Un solo recorrido: los prefijos solo cuentan al inicio de una palabra (`task-1` no es `sk-`).
    let mut previo_alfanumerico = false;
    while i < seguro.len() {
        let resto = &seguro[i..];
        let empieza = |p: &str| resto.get(..p.len()).is_some_and(|s| s.eq_ignore_ascii_case(p));
        let prefijo = ["sk-", "ghp_", "gho_", "ghu_", "ghs_", "ghr_", "api_key=", "api_key:"]
            .iter().find(|p| !previo_alfanumerico && empieza(p));
        if let Some(prefijo) = prefijo {
            let inicio = i + prefijo.len();
            let valor = &seguro[inicio..];
            let largo = if valor.starts_with('"') || valor.starts_with('\'') {
                valor[1..].find(&valor[..1]).map(|n| n + 2).unwrap_or(valor.len())
            } else {
                valor.bytes().take_while(|b| b.is_ascii_alphanumeric() || b"._-/+=|".contains(b)).count()
            };
            salida.push_str("[REDACTADO]");
            i = inicio + largo;
            previo_alfanumerico = false;
        } else if !previo_alfanumerico && empieza("bearer ") {
            let inicio = i + "bearer ".len();
            let largo = seguro[inicio..].bytes().take_while(|b| b.is_ascii_alphanumeric() || b"._-+/=".contains(b)).count();
            // "bearer token" en prosa no es una credencial.
            if largo >= 8 {
                salida.push_str("Bearer [REDACTADO]");
                i = inicio + largo;
            } else {
                salida.push_str(&seguro[i..inicio]);
                i = inicio;
            }
            previo_alfanumerico = false;
        } else if resto.as_bytes()[0].is_ascii_alphanumeric() {
            // La palabra se consume entera (hasta un separador) para no recorrerla una vez por carácter.
            let largo = resto.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'.').count();
            let largo_jwt = resto.bytes().take_while(|b| b.is_ascii_alphanumeric() || b"._-".contains(b)).count();
            let token = &resto[..largo_jwt];
            if token.starts_with("eyJ") && token.split('.').count() == 3 {
                salida.push_str("[REDACTADO]");
                i += largo_jwt;
            } else {
                salida.push_str(&resto[..largo]);
                i += largo;
            }
            previo_alfanumerico = true;
        } else {
            let c = resto.chars().next().unwrap_or_default();
            salida.push(c);
            i += c.len_utf8();
            previo_alfanumerico = false;
        }
    }
    diagnostic_text(&salida, limite)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanea_secretos_y_acota_hallazgos() {
        let secreto = "sk-valor-secreto-123";
        let hallazgos = sanear_hallazgos((0..25).map(|_| HallazgoAuditor {
            file: format!("src/{secreto}/{}", "a".repeat(250)),
            message: format!("Bearer abc.def.ghi api_key=oculto {secreto} {}", "x".repeat(700)),
            severity: Some("ALTA".into()),
        }).collect());
        assert_eq!(hallazgos.len(), 20);
        assert_eq!(hallazgos[0].severity.as_deref(), Some("unknown"));
        assert!(hallazgos[0].file.chars().count() <= 200);
        assert!(hallazgos[0].message.chars().count() <= 600);
        assert!(!format!("{hallazgos:?}").contains(secreto));
        assert!(!hallazgos[0].message.contains("oculto"));
        assert!(!hallazgos[0].message.contains("abc.def.ghi"));
        let texto = "jwt eyJhbGci.eyJzdWI.signature -----BEGIN PRIVATE KEY-----\nsecreto\n-----END PRIVATE KEY-----";
        let saneado = sanear_texto(texto, 2000);
        assert!(!saneado.contains("eyJhbGci"));
        assert!(!saneado.contains("secreto"));
        let normal = "task-list y mask-value; usa un bearer token en src/a.rs";
        assert_eq!(sanear_texto(normal, 2000), normal);
        assert!(!sanear_texto("OPENAI_API_KEY=oculto123", 2000).contains("oculto123"));
    }
}
