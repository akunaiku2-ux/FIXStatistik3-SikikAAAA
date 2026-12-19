//! Human-facing errors (A.7.6): stable codes, message ids, suggested actions.

use serde_json::{json, Value};

use stat_data::DataError;

/// Suggested recovery action attached to an error.
#[derive(Debug, Clone)]
pub struct SuggestedAction {
    pub action_id: &'static str,
    pub label_id: &'static str,
    pub label_en: &'static str,
    pub payload: Value,
}

/// Engine error with the A.7.6 `error_json` shape.
#[derive(Debug, Clone)]
pub struct EngineError {
    pub code: &'static str,
    pub message_id: &'static str,
    pub message_en: String,
    pub suggested_actions: Vec<SuggestedAction>,
    pub details: Value,
    /// Diagnostic text for logs only; never shown by the UI by default.
    pub technical: String,
}

fn no_actions() -> Vec<SuggestedAction> {
    Vec::new()
}

impl EngineError {
    pub fn invalid_request(detail: impl Into<String>) -> Self {
        let detail = detail.into();
        Self {
            code: "E_INVALID_REQUEST",
            message_id: "error.invalid_request",
            message_en: format!("The request is invalid: {detail}"),
            suggested_actions: no_actions(),
            details: json!({}),
            technical: detail,
        }
    }

    pub fn unknown_method(method_id: &str) -> Self {
        Self {
            code: "E_UNKNOWN_METHOD",
            message_id: "error.unknown_method",
            message_en: format!("Unknown method id `{method_id}`."),
            suggested_actions: vec![SuggestedAction {
                action_id: "list_methods",
                label_id: "action.list_methods",
                label_en: "Show available methods",
                payload: json!({}),
            }],
            details: json!({ "method_id": method_id }),
            technical: format!("method_id={method_id} not present in catalog"),
        }
    }

    pub fn method_not_implemented(method_id: &str) -> Self {
        Self {
            code: "E_METHOD_NOT_IMPLEMENTED",
            message_id: "error.method_not_implemented",
            message_en: format!("Method `{method_id}` is planned and not implemented yet."),
            suggested_actions: vec![SuggestedAction {
                action_id: "list_methods",
                label_id: "action.list_methods",
                label_en: "Show available methods",
                payload: json!({}),
            }],
            details: json!({ "method_id": method_id }),
            technical: format!("catalog status of {method_id} is planned"),
        }
    }

    pub fn dataset_not_found(dataset_id: &str) -> Self {
        Self {
            code: "E_DATASET_NOT_FOUND",
            message_id: "error.dataset_not_found",
            message_en: "The requested dataset was not found in this session.".into(),
            suggested_actions: no_actions(),
            details: json!({ "dataset_id": dataset_id }),
            technical: format!("dataset_id={dataset_id} missing"),
        }
    }

    pub fn not_enough_obs(needed: usize, have: usize) -> Self {
        Self {
            code: "E_NOT_ENOUGH_OBS",
            message_id: "error.not_enough_obs",
            message_en: format!("Not enough observations: need at least {needed}, have {have}."),
            suggested_actions: no_actions(),
            details: json!({ "needed": needed, "have": have }),
            technical: format!("n={have} < required {needed}"),
        }
    }

    pub fn singular_matrix(detail: impl Into<String>) -> Self {
        let detail = detail.into();
        Self {
            code: "E_SINGULAR_MATRIX",
            message_id: "error.singular_matrix",
            message_en: "The design matrix is singular (collinear or constant columns).".into(),
            suggested_actions: vec![SuggestedAction {
                action_id: "drop_zero_variance_column",
                label_id: "action.drop_zero_variance_column",
                label_en: "Drop constant or collinear columns",
                payload: json!({}),
            }],
            details: json!({}),
            technical: detail,
        }
    }

    pub fn zero_variance(column: &str) -> Self {
        Self {
            code: "E_ZERO_VARIANCE",
            message_id: "error.zero_variance",
            message_en: format!("Column `{column}` has zero variance."),
            suggested_actions: vec![SuggestedAction {
                action_id: "drop_zero_variance_column",
                label_id: "action.drop_zero_variance_column",
                label_en: "Drop this column",
                payload: json!({ "column": column }),
            }],
            details: json!({ "column": column }),
            technical: format!("var({column}) == 0"),
        }
    }

    pub fn cancelled() -> Self {
        Self {
            code: "E_CANCELLED",
            message_id: "error.cancelled",
            message_en: "The operation was cancelled.".into(),
            suggested_actions: no_actions(),
            details: json!({}),
            technical: "job cancelled by user".into(),
        }
    }

    pub fn type_mismatch(column: &str, expected: &str) -> Self {
        Self {
            code: "E_TYPE_MISMATCH",
            message_id: "error.type_mismatch",
            message_en: format!("Column `{column}` does not have the required type ({expected})."),
            suggested_actions: vec![SuggestedAction {
                action_id: "change_measure",
                label_id: "action.change_measure",
                label_en: "Change the variable measure",
                payload: json!({ "column": column }),
            }],
            details: json!({ "column": column, "expected": expected }),
            technical: format!("column {column} incompatible with {expected}"),
        }
    }

    pub fn file_io(detail: impl Into<String>) -> Self {
        let detail = detail.into();
        Self {
            code: "E_FILE_IO",
            message_id: "error.file_io",
            message_en: "A file operation failed.".into(),
            suggested_actions: no_actions(),
            details: json!({}),
            technical: detail,
        }
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        let detail = detail.into();
        Self {
            code: "E_INTERNAL",
            message_id: "error.internal",
            message_en: "An internal error occurred. Please retry.".into(),
            suggested_actions: no_actions(),
            details: json!({}),
            technical: detail,
        }
    }

    /// The A.7.6 `error_json` payload.
    pub fn to_json(&self) -> Value {
        let actions: Vec<Value> = self
            .suggested_actions
            .iter()
            .map(|a| {
                json!({
                    "action_id": a.action_id,
                    "label_id": a.label_id,
                    "label_en": a.label_en,
                    "payload": a.payload,
                })
            })
            .collect();
        json!({
            "code": self.code,
            "message_id": self.message_id,
            "message_en": self.message_en,
            "suggested_actions": actions,
            "details": self.details,
            "technical": self.technical,
        })
    }
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message_en)
    }
}

impl std::error::Error for EngineError {}

impl From<DataError> for EngineError {
    fn from(e: DataError) -> Self {
        let technical = e.to_string();
        let details = match &e {
            DataError::UnsupportedFormat(fmt) => json!({ "format": fmt }),
            _ => json!({}),
        };
        let suggested = match &e {
            DataError::UnsupportedFormat(_) => vec![SuggestedAction {
                action_id: "choose_supported_format",
                label_id: "action.choose_supported_format",
                label_en: "Choose CSV, TSV, or Parquet",
                payload: json!({ "formats": ["csv", "tsv", "parquet"] }),
            }],
            _ => no_actions(),
        };
        Self {
            code: e.code(),
            message_id: match e.code() {
                "E_DATASET_NOT_FOUND" => "error.dataset_not_found",
                "E_FILE_FORMAT_UNSUPPORTED" => "error.file_format_unsupported",
                "E_FILE_IO" => "error.file_io",
                _ => "error.invalid_request",
            },
            message_en: e.message_en(),
            suggested_actions: suggested,
            details,
            technical,
        }
    }
}
