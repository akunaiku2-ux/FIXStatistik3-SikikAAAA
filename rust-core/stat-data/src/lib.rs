//! Dataset engine: Polars-backed frames with StatForge metadata, undo/redo,
//! windowed reads, column profiles, and the embedded sample datasets.

mod error;
mod io;
mod samples;

pub use error::DataError;
pub use io::{open_dataset, save_dataset};
pub use samples::{list_samples, load_sample, SampleInfo};

use serde_json::{json, Value};
use polars::prelude::*;

/// Column semantics from A.7.3 (`measure`, labels, user-missing codes).
#[derive(Debug, Clone, Default)]
pub struct ColumnMeta {
    pub label: Option<String>,
    pub measure: String,
    pub value_labels: Vec<(String, String)>,
    pub user_missing: Vec<f64>,
}

/// A loaded dataset plus session state (revision, undo/redo, flags).
#[derive(Debug, Clone)]
pub struct Dataset {
    id: String,
    name: String,
    frame: DataFrame,
    columns: Vec<ColumnMeta>,
    revision: u64,
    history: Vec<DataFrame>,
    future: Vec<DataFrame>,
    filter_active: bool,
    weight_col: Option<String>,
    split_cols: Vec<String>,
}

fn dtype_label(dt: &DataType) -> &'static str {
    match dt {
        DataType::Float32 | DataType::Float64 => "f64",
        DataType::Int8
        | DataType::Int16
        | DataType::Int32
        | DataType::Int64
        | DataType::UInt8
        | DataType::UInt16
        | DataType::UInt32
        | DataType::UInt64 => "i64",
        DataType::Boolean => "bool",
        DataType::Date => "date",
        DataType::Datetime(_, _) => "datetime",
        _ => "str",
    }
}

impl Dataset {
    /// Wrap a frame; column metadata defaults to scale/numeric conventions.
    pub fn new(id: String, name: String, frame: DataFrame) -> Self {
        let columns = vec![ColumnMeta::default(); frame.columns().len()];
        Self {
            id,
            name,
            frame,
            columns,
            revision: 0,
            history: Vec::new(),
            future: Vec::new(),
            filter_active: false,
            weight_col: None,
            split_cols: Vec::new(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn frame(&self) -> &DataFrame {
        &self.frame
    }

    fn sync_meta_len(&mut self) {
        let n = self.frame.columns().len();
        self.columns.resize(n, ColumnMeta::default());
    }

    /// A.7.3 `DatasetInfo` JSON.
    pub fn info_json(&self) -> Value {
        let columns: Vec<Value> = self
            .frame
            .columns()
            .iter()
            .zip(&self.columns)
            .enumerate()
            .map(|(index, (col, meta))| {
                json!({
                    "index": index,
                    "name": col.name().to_string(),
                    "label": meta.label,
                    "dtype": dtype_label(col.dtype()),
                    "measure": meta.measure,
                    "value_labels": meta
                        .value_labels
                        .iter()
                        .cloned()
                        .map(|(k, v)| (k, Value::String(v)))
                        .collect::<serde_json::Map<String, Value>>(),
                    "user_missing": meta.user_missing,
                    "n_missing": col.null_count(),
                })
            })
            .collect();
        json!({
            "dataset_id": self.id,
            "name": self.name,
            "n_rows": self.frame.height(),
            "n_cols": self.frame.width(),
            "revision": self.revision,
            "can_undo": !self.history.is_empty(),
            "can_redo": !self.future.is_empty(),
            "filter_active": self.filter_active,
            "weight_col": self.weight_col,
            "split_cols": self.split_cols,
            "columns": columns,
        })
    }

    fn push_history(&mut self) {
        self.history.push(self.frame.clone());
        self.future.clear();
        self.revision += 1;
    }

    /// A.7.3 `Rows window`: `values` use JSON `null` for missing cells.
    pub fn rows_json(&self, offset: u64, limit: u32, cols: &[u32]) -> Result<Value, DataError> {
        let n_rows = self.frame.height() as u64;
        let offset = offset.min(n_rows);
        let end = (offset + limit as u64).min(n_rows);
        let selected: Vec<usize> = if cols.is_empty() {
            (0..self.frame.width()).collect()
        } else {
            for &c in cols {
                if c as usize >= self.frame.width() {
                    return Err(DataError::InvalidRequest(format!(
                        "column index {c} out of range ({} columns)",
                        self.frame.width()
                    )));
                }
            }
            cols.iter().map(|&c| c as usize).collect()
        };

        let mut columns_out = Vec::with_capacity(selected.len());
        for &ci in &selected {
            let col = &self.frame.columns()[ci];
            let mut values = Vec::with_capacity((end - offset) as usize);
            let mut flags = Vec::with_capacity((end - offset) as usize);
            for row in offset..end {
                let av = col.get(row as usize).map_err(|e| {
                    DataError::InvalidRequest(format!("row read failed: {e}"))
                })?;
                let (value, flag) = any_value_json(&av);
                values.push(value);
                flags.push(flag);
            }
            columns_out.push(json!({
                "index": ci,
                "name": col.name().to_string(),
                "values": values,
                "user_missing_flags": flags,
            }));
        }

        Ok(json!({
            "dataset_id": self.id,
            "revision": self.revision,
            "offset": offset,
            "row_count": end - offset,
            "columns": columns_out,
        }))
    }

    /// `missing_count`, `n_unique`, descriptive `stats`, and `sparkline_bins`
    /// for one column (A.7.1 `dataset_column_profile`).
    pub fn column_profile_json(&self, col: u32) -> Result<Value, DataError> {
        let ci = col as usize;
        let column = self
            .frame
            .columns()
            .get(ci)
            .ok_or_else(|| DataError::InvalidRequest(format!("column index {col} out of range")))?;
        let n_missing = column.null_count();
        let n_unique = column.n_unique().map_err(|e| {
            DataError::InvalidRequest(format!("n_unique failed: {e}"))
        })?;

        let numeric: Vec<f64> = column
            .as_materialized_series()
            .iter()
            .filter_map(|av| match av {
                AnyValue::Float64(v) => Some(v),
                AnyValue::Float32(v) => Some(v as f64),
                AnyValue::Int64(v) => Some(v as f64),
                AnyValue::Int32(v) => Some(v as f64),
                AnyValue::UInt32(v) => Some(v as f64),
                AnyValue::Int8(v) => Some(v as f64),
                AnyValue::Int16(v) => Some(v as f64),
                AnyValue::UInt8(v) => Some(v as f64),
                AnyValue::UInt16(v) => Some(v as f64),
                AnyValue::UInt64(v) => Some(v as f64),
                _ => None,
            })
            .collect();

        let stats = if numeric.is_empty() {
            Value::Null
        } else {
            let n = numeric.len() as f64;
            let mean = numeric.iter().sum::<f64>() / n;
            let var = numeric
                .iter()
                .map(|v| (v - mean) * (v - mean))
                .sum::<f64>()
                / (n - 1.0).max(1.0);
            json!({
                "min": numeric.iter().cloned().fold(f64::INFINITY, f64::min),
                "max": numeric.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                "mean": mean,
                "sd": var.sqrt(),
            })
        };

        // 10-bin histogram over the numeric range (empty for non-numeric).
        let sparkline_bins: Vec<u64> = if numeric.len() < 2 {
            Vec::new()
        } else {
            let min = numeric.iter().cloned().fold(f64::INFINITY, f64::min);
            let max = numeric.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            let width = (max - min) / 10.0;
            let mut bins = vec![0u64; 10];
            if width > 0.0 {
                for v in &numeric {
                    let b = (((v - min) / width) as usize).min(9);
                    bins[b] += 1;
                }
            } else {
                bins[0] = numeric.len() as u64;
            }
            bins
        };

        Ok(json!({
            "dataset_id": self.id,
            "column": col,
            "name": column.name().to_string(),
            "missing_count": n_missing,
            "n_unique": n_unique,
            "stats": stats,
            "sparkline_bins": sparkline_bins,
        }))
    }

    /// Undo/redo with monotonic revision (A.7.1).
    pub fn undo(&mut self) -> Result<Value, DataError> {
        match self.history.pop() {
            Some(prev) => {
                self.future.push(std::mem::replace(&mut self.frame, prev));
                self.sync_meta_len();
                self.revision += 1;
                Ok(self.info_json())
            }
            None => Err(DataError::InvalidRequest("nothing to undo".into())),
        }
    }

    pub fn redo(&mut self) -> Result<Value, DataError> {
        match self.future.pop() {
            Some(next) => {
                self.history.push(std::mem::replace(&mut self.frame, next));
                self.sync_meta_len();
                self.revision += 1;
                Ok(self.info_json())
            }
            None => Err(DataError::InvalidRequest("nothing to redo".into())),
        }
    }

    /// Apply one data operation. The C-002 subset is real: `rename_column`,
    /// `drop_column`, `sort`. Unknown operations are rejected honestly
    /// (C-006 extends this dispatch).
    pub fn apply(&mut self, op: &Value) -> Result<Value, DataError> {
        let op_name = op
            .get("op")
            .and_then(Value::as_str)
            .ok_or_else(|| DataError::InvalidRequest("op_json must contain string `op`".into()))?;
        match op_name {
            "rename_column" => {
                let index = op
                    .get("index")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| DataError::InvalidRequest("rename_column needs `index`".into()))?
                    as usize;
                let new = op
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| DataError::InvalidRequest("rename_column needs `name`".into()))?;
                let old = self
                    .frame
                    .columns()
                    .get(index)
                    .ok_or_else(|| {
                        DataError::InvalidRequest(format!("column index {index} out of range"))
                    })?
                    .name()
                    .to_string();
                self.push_history();
                self.frame
                    .rename(old.as_str(), new.into())
                    .map_err(|e| DataError::InvalidRequest(format!("rename failed: {e}")))?;
                Ok(self.info_json())
            }
            "drop_column" => {
                let index = op
                    .get("index")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| DataError::InvalidRequest("drop_column needs `index`".into()))?
                    as usize;
                let name = self
                    .frame
                    .columns()
                    .get(index)
                    .ok_or_else(|| {
                        DataError::InvalidRequest(format!("column index {index} out of range"))
                    })?
                    .name()
                    .to_string();
                self.push_history();
                self.frame
                    .drop_in_place(name.as_str())
                    .map_err(|e| DataError::InvalidRequest(format!("drop failed: {e}")))?;
                self.sync_meta_len();
                Ok(self.info_json())
            }
            "sort" => {
                let index = op
                    .get("index")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| DataError::InvalidRequest("sort needs `index`".into()))?
                    as usize;
                let descending = op.get("descending").and_then(Value::as_bool).unwrap_or(false);
                let name = self
                    .frame
                    .columns()
                    .get(index)
                    .ok_or_else(|| {
                        DataError::InvalidRequest(format!("column index {index} out of range"))
                    })?
                    .name()
                    .to_string();
                self.push_history();
                let mut opts = SortMultipleOptions::default().with_nulls_last(true);
                if descending {
                    opts = opts.with_order_descending(true);
                }
                self.frame
                    .sort_in_place([name.as_str()], opts)
                    .map_err(|e| DataError::InvalidRequest(format!("sort failed: {e}")))?;
                Ok(self.info_json())
            }
            other => Err(DataError::InvalidRequest(format!(
                "unknown data operation `{other}`"
            ))),
        }
    }
}

/// JSON cell encoding: missing -> `null`, plus the user-missing flag (A.7.3).
fn any_value_json(av: &AnyValue) -> (Value, bool) {
    match av {
        AnyValue::Null => (Value::Null, false),
        AnyValue::Float64(v) => (json!(v), false),
        AnyValue::Float32(v) => (json!(v), false),
        AnyValue::Int64(v) => (json!(v), false),
        AnyValue::Int32(v) => (json!(v), false),
        AnyValue::Int16(v) => (json!(v), false),
        AnyValue::Int8(v) => (json!(v), false),
        AnyValue::UInt64(v) => (json!(v), false),
        AnyValue::UInt32(v) => (json!(v), false),
        AnyValue::UInt16(v) => (json!(v), false),
        AnyValue::UInt8(v) => (json!(v), false),
        AnyValue::Boolean(v) => (json!(v), false),
        AnyValue::String(s) => (json!(s), false),
        other => (json!(other.to_string()), false),
    }
}
