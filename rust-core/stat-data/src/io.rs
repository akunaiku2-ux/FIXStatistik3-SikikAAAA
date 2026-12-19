//! Dataset file I/O. C-002 wires CSV, TSV, and Parquet through Polars; the
//! remaining A.7.1 formats return `E_FILE_FORMAT_UNSUPPORTED` until their
//! dedicated tasks (C-004, C-005, C-006) land.

use std::fs::File;
use std::io::{BufReader, BufWriter, Cursor};

use polars::prelude::*;

use crate::{DataError, Dataset};

fn read_delimited(text: &str, separator: u8) -> PolarsResult<DataFrame> {
    CsvReadOptions::default()
        .with_parse_options(CsvParseOptions::default().with_separator(separator))
        .into_reader_with_file_handle(Cursor::new(text.as_bytes()))
        .finish()
}

/// Open `path` as `format` (`csv|tsv|xlsx|parquet|sav|zsav|dta|sforge`).
///
/// The id is assigned by the session so callers control idempotency.
pub fn open_dataset(id: String, path: &str, format: &str) -> Result<Dataset, DataError> {
    match format {
        "csv" | "tsv" => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| DataError::Io(format!("{path}: {e}")))?;
            let sep = if format == "tsv" { b'\t' } else { b',' };
            let frame = read_delimited(&text, sep)
                .map_err(|e| DataError::Io(format!("{path}: {e}")))?;
            let name = file_stem(path);
            Ok(Dataset::new(id, name, frame))
        }
        "parquet" => {
            let file = File::open(path).map_err(|e| DataError::Io(format!("{path}: {e}")))?;
            let frame = ParquetReader::new(BufReader::new(file))
                .finish()
                .map_err(|e| DataError::Io(format!("{path}: {e}")))?;
            let name = file_stem(path);
            Ok(Dataset::new(id, name, frame))
        }
        other => Err(DataError::UnsupportedFormat(other.to_string())),
    }
}

/// Save a dataset. Same format support as [`open_dataset`].
pub fn save_dataset(frame: &mut DataFrame, path: &str, format: &str) -> Result<(), DataError> {
    match format {
        "csv" | "tsv" => {
            let file = File::create(path).map_err(|e| DataError::Io(format!("{path}: {e}")))?;
            let mut writer = CsvWriter::new(BufWriter::new(file));
            if format == "tsv" {
                writer = writer.with_separator(b'\t');
            }
            writer
                .finish(frame)
                .map_err(|e| DataError::Io(format!("{path}: {e}")))
        }
        "parquet" => {
            let file = File::create(path).map_err(|e| DataError::Io(format!("{path}: {e}")))?;
            ParquetWriter::new(BufWriter::new(file))
                .finish(frame)
                .map_err(|e| DataError::Io(format!("{path}: {e}")))
                .map(|_| ())
        }
        other => Err(DataError::UnsupportedFormat(other.to_string())),
    }
}

fn file_stem(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .map_or_else(|| path.to_string(), |s| s.to_string_lossy().into_owned())
}
