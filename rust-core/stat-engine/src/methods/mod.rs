//! Method execution dispatch. Only ids with real implementations reach this
//! module: `run_method` rejects unknown and planned ids in pre-flight.

use std::sync::atomic::AtomicBool;

use serde_json::Value;

use crate::error::EngineError;
use crate::job::ProgressFn;
use crate::request::Request;
use stat_data::Dataset;

mod ols;
mod summary;

/// Numeric dtypes the engine converts to `f64` (matches on the enum:
/// `DataType`'s Display prints short names like `f64`, not `Float64`).
fn is_numeric_dtype(dt: &polars::prelude::DataType) -> bool {
    matches!(
        dt,
        polars::prelude::DataType::Float32
            | polars::prelude::DataType::Float64
            | polars::prelude::DataType::Int8
            | polars::prelude::DataType::Int16
            | polars::prelude::DataType::Int32
            | polars::prelude::DataType::Int64
            | polars::prelude::DataType::UInt8
            | polars::prelude::DataType::UInt16
            | polars::prelude::DataType::UInt32
            | polars::prelude::DataType::UInt64
    )
}

/// Type gate for slots that require numeric data (row-wise reads happen
/// later; this fails fast before any worker loop).
pub(crate) fn ensure_numeric(ds: &Dataset, name: &str) -> Result<(), EngineError> {
    let col = ds
        .frame()
        .column(name)
        .map_err(|_| EngineError::dataset_not_found(name))?;
    if is_numeric_dtype(col.dtype()) {
        Ok(())
    } else {
        Err(EngineError::type_mismatch(name, "numeric (f64 or i64)"))
    }
}

/// Shared numeric extraction: returns non-null `f64` values and the null count.
pub(crate) fn numeric_values(ds: &Dataset, name: &str) -> Result<(Vec<f64>, usize), EngineError> {
    let col = ds
        .frame()
        .column(name)
        .map_err(|_| EngineError::dataset_not_found(name))?;
    if !is_numeric_dtype(col.dtype()) {
        return Err(EngineError::type_mismatch(name, "numeric (f64 or i64)"));
    }
    let mut values = Vec::with_capacity(col.len());
    let mut n_missing = 0usize;
    for av in col.as_materialized_series().iter() {
        let v = match av {
            polars::prelude::AnyValue::Null => {
                n_missing += 1;
                continue;
            }
            polars::prelude::AnyValue::Float64(v) => v,
            polars::prelude::AnyValue::Float32(v) => v as f64,
            polars::prelude::AnyValue::Int64(v) => v as f64,
            polars::prelude::AnyValue::Int32(v) => v as f64,
            polars::prelude::AnyValue::Int16(v) => v as f64,
            polars::prelude::AnyValue::Int8(v) => v as f64,
            polars::prelude::AnyValue::UInt64(v) => v as f64,
            polars::prelude::AnyValue::UInt32(v) => v as f64,
            polars::prelude::AnyValue::UInt16(v) => v as f64,
            polars::prelude::AnyValue::UInt8(v) => v as f64,
            other => {
                return Err(EngineError::type_mismatch(
                    name,
                    &format!("numeric, found {}", other.dtype()),
                ))
            }
        };
        values.push(v);
    }
    Ok((values, n_missing))
}

fn check_cancel(cancel: &AtomicBool) -> Result<(), EngineError> {
    if cancel.load(std::sync::atomic::Ordering::SeqCst) {
        Err(EngineError::cancelled())
    } else {
        Ok(())
    }
}

/// Execute an already pre-flighted request inside a job worker.
pub(crate) fn execute(
    req: &Request,
    dataset: Option<&Dataset>,
    cancel: &AtomicBool,
    report: ProgressFn<'_>,
) -> Result<Value, EngineError> {
    let ds = dataset.ok_or_else(|| {
        EngineError::dataset_not_found(req.dataset_id.as_deref().unwrap_or(""))
    })?;
    match req.method_id.as_str() {
        "general.descriptives.summary" => summary::run(req, ds, cancel, report),
        "general.reg.ols" => ols::run(req, ds, cancel, report),
        other => Err(EngineError::method_not_implemented(other)),
    }
}

