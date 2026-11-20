//! Límite de solo lectura para recibos del puente (`bridge/receipts/*.json`).
//! Port de `server/bridge-inbox.mjs`: los cuerpos son datos no confiables, nunca instrucciones.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::contracts::receipt_hash;

pub const BRIDGE_RECEIPT_SCHEMA: &str = "orchestor.bridge-receipt/v1";
const MAX_FILE_BYTES: u64 = 64 * 1024;
const MAX_RESULTS: usize = 100;

const PING_KEYS: &[&str] = &[
    "agent_invocations",
    "issue",
    "kind",
    "processed_at",
    "repository",
    "request_id",
    "schema",
    "status",
];

const TASK_PROPOSAL_KEYS: &[&str] = &[
    "agent_invocations",
    "issue",
    "kind",
    "objective",
    "processed_at",
    "project",
    "repository",
    "request_id",
    "requested_owner",
    "schema",
    "status",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BridgeReceipt {
    pub request_id: String,
    pub kind: String,
    pub status: String,
    pub issue: u64,
    pub repository: String,
    pub processed_at: String,
    pub agent_invocations: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_owner: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BridgeInboxResult {
    pub connection: String,
    pub receipts: Vec<BridgeReceipt>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BridgeReceiptConHash {
    pub receipt: BridgeReceipt,
    pub receipt_hash: String,
}

fn request_id_valido(id: &str) -> bool {
    let bytes = id.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 128
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn claves_exactas(obj: &serde_json::Map<String, Value>, esperadas: &[&str]) -> bool {
    let actuales: BTreeSet<&str> = obj.keys().map(String::as_str).collect();
    let req: BTreeSet<&str> = esperadas.iter().copied().collect();
    actuales == req
}

fn fecha_iso_valida(s: &str) -> bool {
    // Formato ISO-8601 UTC mínimo: YYYY-MM-DDTHH:MM:SS.sssZ
    s.len() >= 20 && s.ends_with('Z') && s.contains('T')
}

pub fn validar_recibo(valor: &Value) -> Option<BridgeReceipt> {
    let obj = valor.as_object()?;
    let schema = obj.get("schema")?.as_str()?;
    let request_id = obj.get("request_id")?.as_str()?;
    let kind = obj.get("kind")?.as_str()?;
    let status = obj.get("status")?.as_str()?;
    let issue = obj.get("issue")?.as_u64()?;
    let repository = obj.get("repository")?.as_str()?;
    let processed_at = obj.get("processed_at")?.as_str()?;
    let agent_invocations = obj.get("agent_invocations")?.as_u64()?;

    if schema != BRIDGE_RECEIPT_SCHEMA
        || !request_id_valido(request_id)
        || issue < 1
        || repository != "Osarii/orchestor-control"
        || agent_invocations != 0
        || !fecha_iso_valida(processed_at)
    {
        return None;
    }

    if kind == "PING" && claves_exactas(obj, PING_KEYS) && status == "RECEIVED_NO_EXECUTION" {
        return Some(BridgeReceipt {
            request_id: request_id.into(),
            kind: kind.into(),
            status: status.into(),
            issue,
            repository: repository.into(),
            processed_at: processed_at.into(),
            agent_invocations,
            project: None,
            objective: None,
            requested_owner: None,
        });
    }

    if kind != "TASK_PROPOSAL"
        || !claves_exactas(obj, TASK_PROPOSAL_KEYS)
        || status != "RECEIVED_PENDING_OPERATOR_REVIEW"
    {
        return None;
    }

    let project = obj.get("project")?.as_str()?;
    let objective = obj.get("objective")?.as_str()?;
    let requested_owner = obj.get("requested_owner")?.as_str()?;

    if project != "jcvh"
        || requested_owner != "codex"
        || objective.trim().is_empty()
        || objective.chars().count() > 1200
        || objective.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return None;
    }

    Some(BridgeReceipt {
        request_id: request_id.into(),
        kind: kind.into(),
        status: status.into(),
        issue,
        repository: repository.into(),
        processed_at: processed_at.into(),
        agent_invocations,
        project: Some(project.into()),
        objective: Some(objective.into()),
        requested_owner: Some(requested_owner.into()),
    })
}

/// Lee únicamente archivos JSON regulares dentro de `<data_dir>/bridge/receipts`.
pub fn read_bridge_inbox(data_dir: &Path) -> BridgeInboxResult {
    let dir = data_dir.join("bridge").join("receipts");
    let meta = match std::fs::symlink_metadata(&dir) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return BridgeInboxResult {
                connection: "NO_RECEIPTS".into(),
                receipts: vec![],
            };
        }
        Err(_) => {
            return BridgeInboxResult {
                connection: "UNAVAILABLE".into(),
                receipts: vec![],
            };
        }
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return BridgeInboxResult {
            connection: "UNAVAILABLE".into(),
            receipts: vec![],
        };
    }

    let mut nombres: Vec<String> = match std::fs::read_dir(&dir) {
        Ok(rd) => rd
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect(),
        Err(_) => {
            return BridgeInboxResult {
                connection: "UNAVAILABLE".into(),
                receipts: vec![],
            };
        }
    };
    nombres.sort();

    let mut receipts = Vec::new();
    for nombre in nombres {
        if receipts.len() >= MAX_RESULTS || !nombre.ends_with(".json") {
            continue;
        }
        let ruta = dir.join(&nombre);
        let Ok(st) = std::fs::symlink_metadata(&ruta) else { continue };
        if st.file_type().is_symlink() || !st.is_file() || st.len() > MAX_FILE_BYTES {
            continue;
        }
        if let Ok(texto) = std::fs::read_to_string(&ruta) {
            if let Ok(val) = serde_json::from_str::<Value>(&texto) {
                if let Some(rec) = validar_recibo(&val) {
                    receipts.push(rec);
                }
            }
        }
    }

    receipts.sort_by(|a, b| {
        b.processed_at
            .cmp(&a.processed_at)
            .then_with(|| a.request_id.cmp(&b.request_id))
    });

    BridgeInboxResult {
        connection: if receipts.is_empty() {
            "NO_RECEIPTS".into()
        } else {
            "OBSERVED".into()
        },
        receipts,
    }
}

/// Relee un recibo validado por `request_id` y devuelve su `receipt_hash`.
pub fn read_bridge_receipt(data_dir: &Path, request_id: &str) -> Option<BridgeReceiptConHash> {
    if !request_id_valido(request_id) {
        return None;
    }
    let inbox = read_bridge_inbox(data_dir);
    let receipt = inbox
        .receipts
        .into_iter()
        .find(|r| r.request_id == request_id)?;
    let mut val = serde_json::to_value(&receipt).ok()?;
    if let Some(obj) = val.as_object_mut() {
        obj.insert("schema".into(), json!(BRIDGE_RECEIPT_SCHEMA));
    }
    let hash = receipt_hash(&val);
    Some(BridgeReceiptConHash {
        receipt,
        receipt_hash: hash,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn lee_recibos_validos_e_ignora_corruptos_o_extra_keys() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-bi-{}", Uuid::new_v4()));
        let rec_dir = dir.join("bridge").join("receipts");
        std::fs::create_dir_all(&rec_dir).unwrap();

        let valido = json!({
            "schema": BRIDGE_RECEIPT_SCHEMA,
            "request_id": "req-001",
            "kind": "TASK_PROPOSAL",
            "status": "RECEIVED_PENDING_OPERATOR_REVIEW",
            "issue": 12,
            "repository": "Osarii/orchestor-control",
            "processed_at": "2026-11-19T12:00:00.000Z",
            "agent_invocations": 0,
            "project": "jcvh",
            "objective": "Corregir cierre diario",
            "requested_owner": "codex"
        });
        let invalido = json!({
            "schema": BRIDGE_RECEIPT_SCHEMA,
            "request_id": "req-bad",
            "kind": "PING",
            "status": "RECEIVED_NO_EXECUTION",
            "issue": 1,
            "repository": "Osarii/orchestor-control",
            "processed_at": "2026-11-19T12:00:00.000Z",
            "agent_invocations": 0,
            "clave_extra": true
        });
        std::fs::write(rec_dir.join("a.json"), valido.to_string()).unwrap();
        std::fs::write(rec_dir.join("b.json"), invalido.to_string()).unwrap();

        let inbox = read_bridge_inbox(&dir);
        assert_eq!(inbox.connection, "OBSERVED");
        assert_eq!(inbox.receipts.len(), 1);
        assert_eq!(inbox.receipts[0].request_id, "req-001");

        let con_hash = read_bridge_receipt(&dir, "req-001").unwrap();
        assert_eq!(con_hash.receipt_hash.len(), 64);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
