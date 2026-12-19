//! Request envelope parsing (A.7.3).

use serde::Deserialize;
use serde_json::Value;

use crate::error::EngineError;

/// Parsed `run_method` / `validate_request` input.
#[derive(Debug, Clone, Deserialize)]
pub struct Request {
    pub contract: String,
    pub method_id: String,
    #[serde(default)]
    pub dataset_id: Option<String>,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub roles: serde_json::Map<String, Value>,
    #[serde(default)]
    pub options: serde_json::Map<String, Value>,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub model: Option<Value>,
    #[serde(default)]
    pub spatial: Option<Value>,
}

fn default_profile() -> String {
    "neutral".into()
}

/// Parse and contract-check a request JSON.
///
/// # Errors
///
/// [`EngineError`] with `E_INVALID_REQUEST` for malformed JSON, missing
/// `method_id`, or a contract version other than `1.0`.
pub fn parse_request(request_json: &str) -> Result<Request, EngineError> {
    let req: Request = serde_json::from_str(request_json)
        .map_err(|e| EngineError::invalid_request(format!("request JSON: {e}")))?;
    if req.contract != crate::catalog::CONTRACT {
        return Err(EngineError::invalid_request(format!(
            "unsupported contract `{}` (expected {})",
            req.contract,
            crate::catalog::CONTRACT
        )));
    }
    if req.method_id.is_empty() {
        return Err(EngineError::invalid_request("method_id is required"));
    }
    Ok(req)
}
