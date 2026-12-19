//! Result envelope (A.7.3).

use serde_json::{json, Value};

use crate::catalog::CONTRACT;

/// Warning attached to a result block (`code` is additive, A.10).
#[derive(Debug, Clone)]
pub struct Warning {
    pub code: &'static str,
    pub message_id: &'static str,
    pub message_en: String,
}

impl Warning {
    pub fn new(code: &'static str, message_id: &'static str, message_en: impl Into<String>) -> Self {
        Self {
            code,
            message_id,
            message_en: message_en.into(),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "code": self.code,
            "message_id": self.message_id,
            "message_en": self.message_en,
        })
    }
}

/// Build the standard `result` payload for a finished method.
pub fn result_envelope(
    method_id: &str,
    profile: &str,
    seed: Option<u64>,
    options_effective: Value,
    warnings: Vec<Warning>,
    blocks: Vec<Value>,
    references: Vec<Value>,
) -> Value {
    let warnings: Vec<Value> = warnings.iter().map(Warning::to_json).collect();
    json!({
        "contract": CONTRACT,
        "method_id": method_id,
        "profile": profile,
        "seed": seed,
        "engine_version": env!("CARGO_PKG_VERSION"),
        "options_effective": options_effective,
        "warnings": warnings,
        "blocks": blocks,
        "references": references,
    })
}

/// A `table` block (A.7.3).
pub fn table_block(
    id: &str,
    title: &str,
    columns: Vec<Value>,
    rows: Vec<Value>,
    notes: Vec<String>,
) -> Value {
    json!({
        "type": "table",
        "id": id,
        "title": title,
        "columns": columns,
        "rows": rows,
        "notes": notes,
    })
}
