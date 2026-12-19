//! Smart Variable Type Guard (A.7.5).

use serde_json::{json, Value};

use stat_data::Dataset;

use crate::catalog;
use crate::request::parse_request;

fn issue(
    severity: &str,
    slot: Option<&str>,
    column: Option<&str>,
    code: &str,
    message_en: impl Into<String>,
    fix: Option<Value>,
) -> Value {
    let message_en = message_en.into();
    let message_id = format!("issue.{}", code.to_lowercase());
    json!({
        "severity": severity,
        "slot": slot,
        "column": column,
        "code": code,
        "message_id": message_id,
        "message_en": message_en,
        "fix": fix,
    })
}

fn numeric_dtype(dtype: &str) -> bool {
    matches!(dtype, "f64" | "i64")
}

/// Validate a request against the catalog and (optionally) a dataset.
///
/// Returns the A.7.5 `{ok, issues}` payload; `ok` is false when any issue has
/// severity `error`.
pub fn validate_request_json(request_json: &str, dataset: Option<&Dataset>) -> Value {
    let mut issues: Vec<Value> = Vec::new();

    let req = match parse_request(request_json) {
        Ok(r) => r,
        Err(e) => {
            issues.push(issue(
                "error",
                None,
                None,
                e.code,
                e.message_en.clone(),
                None,
            ));
            return json!({ "ok": false, "issues": issues });
        }
    };

    let Some((p2,)) = catalog::registry_entry(&req.method_id) else {
        issues.push(issue(
            "error",
            None,
            None,
            "E_UNKNOWN_METHOD",
            format!("Unknown method id `{}`.", req.method_id),
            None,
        ));
        return json!({ "ok": false, "issues": issues });
    };

    if !catalog::is_implemented(&req.method_id) {
        issues.push(issue(
            "info",
            None,
            None,
            "I_METHOD_PLANNED",
            format!(
                "Method `{}` is {} and not runnable yet.",
                req.method_id,
                if p2 { "priority P2" } else { "priority P1" }
            ),
            None,
        ));
    }

    // The referenced dataset must be open in the session (if the request
    // names one).
    if let Some(id) = req.dataset_id.as_deref() {
        let open = dataset.map(|ds| ds.id() == id).unwrap_or(false);
        if !open {
            issues.push(issue(
                "error",
                None,
                None,
                "E_DATASET_NOT_FOUND",
                format!("Dataset `{id}` is not open in this session."),
                None,
            ));
        }
    }

    // Slot presence and column existence for implemented methods.
    if catalog::is_implemented(&req.method_id) {
        let Some((slots, _)) = catalog::implemented_meta(&req.method_id) else {
            return json!({ "ok": true, "issues": issues });
        };
        for slot_def in &slots {
            let key = slot_def["key"].as_str().unwrap_or_default();
            let cols = req.roles.get(key).and_then(Value::as_array);
            let present = cols.map(|c| !c.is_empty()).unwrap_or(false);
            if slot_def["required"].as_bool().unwrap_or(false) && !present {
                issues.push(issue(
                    "error",
                    Some(key),
                    None,
                    "E_INVALID_REQUEST",
                    format!("Required slot `{key}` is empty."),
                    None,
                ));
                continue;
            }
            let Some(cols) = cols else { continue };
            let want_numeric = slot_def["accepts"]["dtypes"]
                .as_array()
                .map(|d| d.iter().any(|v| v == "f64" || v == "i64"))
                .unwrap_or(false);
            for col_value in cols {
                let Some(name) = col_value.as_str() else {
                    issues.push(issue(
                        "error",
                        Some(key),
                        None,
                        "E_INVALID_REQUEST",
                        "Slot entries must be column names.",
                        None,
                    ));
                    continue;
                };
                if let Some(ds) = dataset {
                    match ds.frame().column(name) {
                        Ok(col) => {
                            if want_numeric {
                                // Display prints short names ("f64"), so
                                // match the enum, not substrings.
                                let short = match col.dtype() {
                                    polars::prelude::DataType::Float32
                                    | polars::prelude::DataType::Float64 => "f64",
                                    polars::prelude::DataType::Int8
                                    | polars::prelude::DataType::Int16
                                    | polars::prelude::DataType::Int32
                                    | polars::prelude::DataType::Int64
                                    | polars::prelude::DataType::UInt8
                                    | polars::prelude::DataType::UInt16
                                    | polars::prelude::DataType::UInt32
                                    | polars::prelude::DataType::UInt64 => "i64",
                                    _ => "str",
                                };
                                if !numeric_dtype(short) {
                                    issues.push(issue(
                                        "error",
                                        Some(key),
                                        Some(name),
                                        "E_TYPE_MISMATCH",
                                        format!(
                                            "Column `{name}` is {short}; this slot needs numeric data."
                                        ),
                                        Some(json!({
                                            "action_id": "drop_column",
                                            "label_id": "action.drop_column",
                                            "label_en": "Drop this variable",
                                            "payload": { "column": name },
                                        })),
                                    ));
                                }
                            }
                        }
                        Err(_) => {
                            issues.push(issue(
                                "error",
                                Some(key),
                                Some(name),
                                "E_DATASET_NOT_FOUND",
                                format!("Column `{name}` does not exist in the dataset."),
                                None,
                            ));
                        }
                    }
                }
            }
        }
    }

    let ok = !issues
        .iter()
        .any(|i| i["severity"] == "error");
    json!({ "ok": ok, "issues": issues })
}



