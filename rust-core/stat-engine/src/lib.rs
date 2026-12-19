//! StatForge engine: catalog, contracts, jobs, and statistical procedures.

pub mod catalog;
pub mod error;
pub mod export;
pub mod job;
pub mod methods;
pub mod request;
pub mod result;
pub mod validate;

pub use error::EngineError;
pub use export::export_table;
pub use job::Job;
pub use request::{parse_request, Request};
pub use validate::validate_request_json;

use serde_json::{json, Value};

use stat_data::Dataset;

/// `engine_info()` payload (A.7.1).
pub fn engine_info() -> Value {
    let implemented: Vec<&str> = catalog::IMPLEMENTED.to_vec();
    let planned: Vec<&str> = catalog::REGISTRY
        .iter()
        .filter(|(id, _)| !catalog::is_implemented(id))
        .map(|(id, _)| *id)
        .collect();
    json!({
        "engine_version": env!("CARGO_PKG_VERSION"),
        "contract_version": catalog::CONTRACT,
        "git_sha": option_env!("STATFORGE_GIT_SHA").unwrap_or("unknown"),
        "methods_implemented": implemented,
        "methods_planned": planned,
    })
}

/// Pre-flight a `run_method` request and wrap execution in a [`Job`].
///
/// Pre-flight failures (malformed request, unknown id, planned method,
/// missing dataset) return `Err` immediately so the caller raises
/// `BridgeError` without creating a job. Computation failures surface through
/// `poll()` as `state: "failed"`; cancellation through `state: "cancelled"`.
pub fn run_method(
    request_json: &str,
    dataset: Option<&Dataset>,
) -> Result<Job, EngineError> {
    let req = parse_request(request_json)?;
    if catalog::registry_entry(&req.method_id).is_none() {
        return Err(EngineError::unknown_method(&req.method_id));
    }
    if !catalog::is_implemented(&req.method_id) {
        return Err(EngineError::method_not_implemented(&req.method_id));
    }
    if req.dataset_id.is_some() && dataset.is_none() {
        return Err(EngineError::dataset_not_found(
            req.dataset_id.as_deref().unwrap_or(""),
        ));
    }
    let owned = dataset.cloned();
    let req_for_job = req.clone();
    Ok(Job::spawn(move |cancel, report| {
        methods::execute(&req_for_job, owned.as_ref(), cancel, report)
    }))
}
