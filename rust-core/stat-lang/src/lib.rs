//! Script front-end (A.7.1 `run_script`).
//!
//! C-002 establishes the contract behavior: language ids are validated, and
//! every recognized language currently returns an honest
//! `E_METHOD_NOT_IMPLEMENTED` error naming the pending capability. Command
//! subsets are transpiled to [`Ir`] in later tasks; there is no fake output
//! here (A.9 zero-stub rule).

use serde_json::{json, Value};

use stat_engine::error::EngineError;

/// Intermediate representation a transpiled script produces.
#[derive(Debug, Clone, PartialEq)]
pub enum Ir {
    /// No commands yet: the subset parser lands with the script task.
    Empty,
}

/// Languages accepted by `run_script` (A.7.1).
pub const LANGUAGES: &[&str] = &["stata", "spss", "eviews"];

/// Validate `language` and return the honest not-implemented error for the
/// current build. Unknown languages are `E_INVALID_REQUEST` with the accepted
/// list in `details`.
pub fn run_script(language: &str, _source: &str, _dataset_id_or_empty: &str) -> Result<Ir, EngineError> {
    if !LANGUAGES.contains(&language) {
        return Err(EngineError::invalid_request(format!(
            "unknown script language `{language}` (accepted: {})",
            LANGUAGES.join(", ")
        )));
    }
    Err(EngineError {
        code: "E_METHOD_NOT_IMPLEMENTED",
        message_id: "error.script_subset_pending",
        message_en: format!(
            "The `{language}` command subset is not implemented yet; script execution is planned."
        ),
        suggested_actions: vec![stat_engine::error::SuggestedAction {
            action_id: "list_methods",
            label_id: "action.list_methods",
            label_en: "Show available methods",
            payload: json!({}),
        }],
        details: json!({ "language": language }),
        technical: format!("stat-lang subset for {language} not implemented in this build"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_language_is_invalid_request() {
        let err = run_script("matlab", "x = 1", "").unwrap_err();
        assert_eq!(err.code, "E_INVALID_REQUEST");
        assert!(err.message_en.contains("matlab"));
    }

    #[test]
    fn known_languages_return_honest_pending_error() {
        for lang in LANGUAGES {
            let err = run_script(lang, "reg y x", "ds-1").unwrap_err();
            assert_eq!(err.code, "E_METHOD_NOT_IMPLEMENTED");
            assert!(err.message_en.contains(lang));
            let json = err.to_json();
            assert_eq!(json["code"], "E_METHOD_NOT_IMPLEMENTED");
            assert!(json["suggested_actions"].as_array().is_some());
        }
    }
}
