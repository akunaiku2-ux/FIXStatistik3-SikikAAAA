//! UniFFI contract surface (A.7.1). Every exported entry point runs inside
//! `catch_unwind`; a panic becomes an `E_INTERNAL` `error_json` and never
//! crosses the FFI boundary.

use std::collections::HashMap;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use stat_data::{open_dataset, save_dataset, Dataset};
use stat_engine::error::EngineError;
use stat_engine::{engine_info as engine_info_inner, run_method as run_method_inner};

uniffi::setup_scaffolding!();

/// Error type crossing the FFI boundary (A.7.1, A.7.2 `EngineException`).
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BridgeError {
    #[error("{error_json}")]
    ErrorJson { error_json: String },
}

impl BridgeError {
    fn from_engine(e: EngineError) -> Self {
        Self::ErrorJson {
            error_json: e.to_json().to_string(),
        }
    }
}

fn guard<F>(body: F) -> Result<String, BridgeError>
where
    F: FnOnce() -> Result<String, EngineError>,
{
    match std::panic::catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(BridgeError::from_engine(e)),
        Err(panic) => {
            let technical = panic
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".into());
            Err(BridgeError::from_engine(EngineError::internal(technical)))
        }
    }
}

/// `engine_info()` (A.7.1); panics become an `E_INTERNAL` JSON payload.
#[uniffi::export]
pub fn engine_info() -> String {
    match std::panic::catch_unwind(engine_info_inner) {
        Ok(v) => v.to_string(),
        Err(_) => EngineError::internal("panic in engine_info").to_json().to_string(),
    }
}

/// `list_methods()` (A.7.4).
#[uniffi::export]
pub fn list_methods() -> String {
    match std::panic::catch_unwind(stat_engine::catalog::list_methods_json) {
        Ok(v) => v.to_string(),
        Err(_) => EngineError::internal("panic in list_methods").to_json().to_string(),
    }
}

/// `list_sample_datasets()` (A.7.1).
#[uniffi::export]
pub fn list_sample_datasets() -> String {
    match std::panic::catch_unwind(|| {
        let samples: Vec<Value> = stat_data::list_samples()
            .iter()
            .map(|s| {
                json!({
                    "id": s.id,
                    "title_id": s.title_id,
                    "title_en": s.title_en,
                    "description_id": s.description_id,
                    "description_en": s.description_en,
                    "suitable_for": s.suitable_for,
                })
            })
            .collect();
        Value::Array(samples)
    }) {
        Ok(v) => v.to_string(),
        Err(_) => EngineError::internal("panic in list_sample_datasets").to_json().to_string(),
    }
}

/// `new_session()` (A.7.1).
#[uniffi::export]
pub fn new_session() -> Arc<Session> {
    Arc::new(Session {
        inner: Mutex::new(SessionState {
            datasets: HashMap::new(),
            next_id: 1,
        }),
    })
}

struct SessionState {
    datasets: HashMap<String, Dataset>,
    next_id: u64,
}

/// Job handle (A.7.1): `poll()` / `cancel()`.
#[derive(Debug, uniffi::Object)]
pub struct Job {
    inner: stat_engine::Job,
}

#[uniffi::export]
impl Job {
    /// `poll()` payload: `{state, progress, stage, result?, error?}`.
    pub fn poll(&self) -> String {
        self.inner.poll_json().to_string()
    }

    /// Request cooperative cancellation (observed within one second).
    pub fn cancel(&self) {
        self.inner.cancel();
    }
}

/// Session (A.7.1): dataset lifecycle, validation, and method execution.
#[derive(uniffi::Object)]
pub struct Session {
    inner: Mutex<SessionState>,
}

fn engine_error_json(e: EngineError) -> BridgeError {
    BridgeError::from_engine(e)
}

#[uniffi::export]
impl Session {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        new_session()
    }

    /// `dataset_open(path, format, options_json)`; `options_json` may set
    /// `{"name": "..."}` and must be a JSON object when non-empty.
    pub fn dataset_open(
        &self,
        path: String,
        format: String,
        options_json: String,
    ) -> Result<String, BridgeError> {
        guard(|| {
            let options: Value = if options_json.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(&options_json)
                    .map_err(|e| EngineError::invalid_request(format!("options_json: {e}")))?
            };
            if !options.is_object() {
                return Err(EngineError::invalid_request("options_json must be an object"));
            }
            let mut state = self.inner.lock().expect("session lock");
            let id = format!("ds-{}", state.next_id);
            state.next_id += 1;
            let mut ds = open_dataset(id.clone(), &path, &format)?;
            if let Some(name) = options.get("name").and_then(Value::as_str) {
                ds = Dataset::new(ds.id().to_string(), name.to_string(), ds.frame().clone());
            }
            let info = ds.info_json();
            state.datasets.insert(id, ds);
            Ok(info.to_string())
        })
    }

    /// `load_sample_dataset(sample_id)` from the embedded samples.
    pub fn load_sample_dataset(&self, sample_id: String) -> Result<String, BridgeError> {
        guard(|| {
            let (info, frame) = stat_data::load_sample(&sample_id)?;
            let mut state = self.inner.lock().expect("session lock");
            let id = format!("ds-{}", state.next_id);
            state.next_id += 1;
            let ds = Dataset::new(id, info.title_en.to_string(), frame);
            let payload = ds.info_json();
            state.datasets.insert(ds.id().to_string(), ds);
            Ok(payload.to_string())
        })
    }

    /// `dataset_rows`: windowed read (A.7.3).
    pub fn dataset_rows(
        &self,
        dataset_id: String,
        offset: u64,
        limit: u32,
        cols: Vec<u32>,
    ) -> Result<String, BridgeError> {
        guard(|| {
            let state = self.inner.lock().expect("session lock");
            let ds = state
                .datasets
                .get(&dataset_id)
                .ok_or_else(|| EngineError::dataset_not_found(&dataset_id))?;
            Ok(ds.rows_json(offset, limit, &cols)?.to_string())
        })
    }

    /// `dataset_column_profile` (A.7.1).
    pub fn dataset_column_profile(
        &self,
        dataset_id: String,
        col: u32,
    ) -> Result<String, BridgeError> {
        guard(|| {
            let state = self.inner.lock().expect("session lock");
            let ds = state
                .datasets
                .get(&dataset_id)
                .ok_or_else(|| EngineError::dataset_not_found(&dataset_id))?;
            Ok(ds.column_profile_json(col)?.to_string())
        })
    }

    /// `dataset_apply`: one data operation (C-002 subset: rename/drop/sort).
    pub fn dataset_apply(&self, dataset_id: String, op_json: String) -> Result<String, BridgeError> {
        guard(|| {
            let op: Value = serde_json::from_str(&op_json)
                .map_err(|e| EngineError::invalid_request(format!("op_json: {e}")))?;
            let mut state = self.inner.lock().expect("session lock");
            let ds = state
                .datasets
                .get_mut(&dataset_id)
                .ok_or_else(|| EngineError::dataset_not_found(&dataset_id))?;
            Ok(ds.apply(&op)?.to_string())
        })
    }

    pub fn dataset_undo(&self, dataset_id: String) -> Result<String, BridgeError> {
        guard(|| {
            let mut state = self.inner.lock().expect("session lock");
            let ds = state
                .datasets
                .get_mut(&dataset_id)
                .ok_or_else(|| EngineError::dataset_not_found(&dataset_id))?;
            Ok(ds.undo()?.to_string())
        })
    }

    pub fn dataset_redo(&self, dataset_id: String) -> Result<String, BridgeError> {
        guard(|| {
            let mut state = self.inner.lock().expect("session lock");
            let ds = state
                .datasets
                .get_mut(&dataset_id)
                .ok_or_else(|| EngineError::dataset_not_found(&dataset_id))?;
            Ok(ds.redo()?.to_string())
        })
    }

    /// `dataset_save`: csv/tsv/parquet (other formats honest errors).
    pub fn dataset_save(
        &self,
        dataset_id: String,
        path: String,
        format: String,
    ) -> Result<String, BridgeError> {
        guard(|| {
            let mut state = self.inner.lock().expect("session lock");
            let ds = state
                .datasets
                .get_mut(&dataset_id)
                .ok_or_else(|| EngineError::dataset_not_found(&dataset_id))?;
            let mut frame = ds.frame().clone();
            save_dataset(&mut frame, &path, &format)?;
            Ok(json!({ "saved": true, "path": path, "format": format }).to_string())
        })
    }

    /// `validate_request` (A.7.5) against the catalog and the session's
    /// dataset when `dataset_id` names one.
    pub fn validate_request(&self, request_json: String) -> Result<String, BridgeError> {
        guard(|| {
            let req: Value = serde_json::from_str(&request_json)
                .map_err(|e| EngineError::invalid_request(format!("request JSON: {e}")))?;
            let dataset_id = req.get("dataset_id").and_then(Value::as_str);
            let state = self.inner.lock().expect("session lock");
            let ds = dataset_id.and_then(|id| state.datasets.get(id));
            Ok(stat_engine::validate_request_json(&request_json, ds).to_string())
        })
    }

    /// `run_method`: pre-flight errors throw `BridgeError`; execution runs in
    /// a [`Job`] observed through `poll()`/`cancel()`.
    pub fn run_method(&self, request_json: String) -> Result<Arc<Job>, BridgeError> {
        let req: Value = serde_json::from_str(&request_json)
            .map_err(|e| engine_error_json(EngineError::invalid_request(format!("request JSON: {e}"))))?;
        let dataset_id = req.get("dataset_id").and_then(Value::as_str).map(str::to_string);
        let dataset = {
            let state = self.inner.lock().expect("session lock");
            dataset_id
                .as_deref()
                .and_then(|id| state.datasets.get(id))
                .cloned()
        };
        let job = run_method_inner(&request_json, dataset.as_ref())
            .map_err(engine_error_json)?;
        Ok(Arc::new(Job { inner: job }))
    }

    /// `run_script`: validated language, honest pending-subset error today.
    pub fn run_script(
        &self,
        language: String,
        source: String,
        dataset_id_or_empty: String,
    ) -> Result<Arc<Job>, BridgeError> {
        match stat_lang::run_script(&language, &source, &dataset_id_or_empty) {
            Ok(_) => Err(engine_error_json(EngineError::internal(
                "stat-lang returned without error but no subset is implemented",
            ))),
            Err(e) => Err(engine_error_json(e)),
        }
    }

    /// `model_import`: informative unsupported-format error until the model
    /// import task lands.
    pub fn model_import(&self, path: String, format: String) -> Result<String, BridgeError> {
        guard(|| match format.as_str() {
            "splsm" | "wf1" => Err(EngineError {
                code: "E_FILE_FORMAT_UNSUPPORTED",
                message_id: "error.model_import_pending",
                message_en: format!(
                    "Model import for `{format}` is not implemented yet (path: {path})."
                ),
                suggested_actions: vec![],
                details: json!({ "format": format }),
                technical: format!("model_import {format} pending"),
            }),
            other => Err(EngineError::invalid_request(format!(
                "unknown model format `{other}` (accepted: splsm, wf1)"
            ))),
        })
    }

    /// `project_save`: `.sforge` lands with the project task.
    pub fn project_save(&self, path: String, project_json: String) -> Result<String, BridgeError> {
        guard(|| {
            serde_json::from_str::<Value>(&project_json)
                .map_err(|e| EngineError::invalid_request(format!("project_json: {e}")))?;
            Err(EngineError {
                code: "E_FILE_FORMAT_UNSUPPORTED",
                message_id: "error.project_format_pending",
                message_en: format!("The .sforge project format is not implemented yet (path: {path})."),
                suggested_actions: vec![],
                details: json!({ "format": "sforge" }),
                technical: "project_save pending".into(),
            })
        })
    }

    /// `project_open`: `.sforge` lands with the project task.
    pub fn project_open(&self, path: String) -> Result<String, BridgeError> {
        guard(|| {
            Err(EngineError {
                code: "E_FILE_FORMAT_UNSUPPORTED",
                message_id: "error.project_format_pending",
                message_en: format!("The .sforge project format is not implemented yet (path: {path})."),
                suggested_actions: vec![],
                details: json!({ "format": "sforge" }),
                technical: "project_open pending".into(),
            })
        })
    }

    /// `export_table` (A.7.1): latex_booktabs | csv | html.
    pub fn export_table(&self, table_json: String, format: String) -> Result<String, BridgeError> {
        guard(|| Ok(stat_engine::export_table(&table_json, &format)?))
    }
}

#[cfg(test)]
mod guard_tests {
    use super::*;

    #[test]
    fn panics_become_e_internal_json() {
        let out = guard(|| -> Result<String, EngineError> { panic!("boom") });
        let err = out.expect_err("panic must surface as BridgeError");
        let BridgeError::ErrorJson { error_json } = &err;
        let v: Value = serde_json::from_str(error_json).expect("valid JSON");
        assert_eq!(v["code"], "E_INTERNAL");
        assert_eq!(v["technical"], "boom");
        assert!(v["message_en"].as_str().unwrap().contains("internal"));
    }

    #[test]
    fn engine_errors_keep_their_code() {
        let out = guard(|| Err::<String, _>(EngineError::unknown_method("x.y.z")));
        let BridgeError::ErrorJson { error_json } = out.expect_err("engine error");
        let v: Value = serde_json::from_str(&error_json).unwrap();
        assert_eq!(v["code"], "E_UNKNOWN_METHOD");
    }
}
