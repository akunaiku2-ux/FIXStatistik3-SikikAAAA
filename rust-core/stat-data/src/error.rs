//! Dataset-layer errors mapped to the A.7.6 error codes.

/// Failures from dataset operations. `code()` is the contract code the FFI
/// layer embeds in `error_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataError {
    /// Unknown dataset id (session scope).
    NotFound,
    /// Format outside the C-002 working set; carries the requested format.
    UnsupportedFormat(String),
    /// Filesystem or parse failure with a human-readable technical detail.
    Io(String),
    /// Malformed operation/index/column request.
    InvalidRequest(String),
}

impl DataError {
    /// A.7.6 contract code.
    pub fn code(&self) -> &'static str {
        match self {
            DataError::NotFound => "E_DATASET_NOT_FOUND",
            DataError::UnsupportedFormat(_) => "E_FILE_FORMAT_UNSUPPORTED",
            DataError::Io(_) => "E_FILE_IO",
            DataError::InvalidRequest(_) => "E_INVALID_REQUEST",
        }
    }

    /// English message for `message_en` (A.7.6).
    pub fn message_en(&self) -> String {
        match self {
            DataError::NotFound => "The requested dataset was not found in this session.".into(),
            DataError::UnsupportedFormat(f) => {
                format!("The file format `{f}` is not supported yet in this build.")
            }
            DataError::Io(detail) => format!("The file could not be read or written: {detail}"),
            DataError::InvalidRequest(detail) => format!("The request is invalid: {detail}"),
        }
    }
}

impl std::fmt::Display for DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code(), self.message_en())
    }
}

impl std::error::Error for DataError {}
