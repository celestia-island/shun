//! Errors surfaced by shun flows and backends.

use std::path::PathBuf;

/// Errors surfaced by shun flows and backends.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ShunError {
    /// The requested capability is not implemented on this platform yet.
    #[error("unsupported on this platform: {0}")]
    Unsupported(&'static str),

    /// The configuration document is invalid.
    #[error("invalid configuration: {0}")]
    Config(String),

    /// A payload entry is missing from the archive.
    #[error("payload entry not found: {0}")]
    MissingEntry(PathBuf),

    /// A JSON (de)serialization step failed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// Filesystem I/O failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display_formats_all_variants() {
        assert_eq!(
            ShunError::Unsupported("flash").to_string(),
            "unsupported on this platform: flash"
        );
        assert_eq!(
            ShunError::Config("bad manifest".into()).to_string(),
            "invalid configuration: bad manifest"
        );
        assert_eq!(
            ShunError::MissingEntry(PathBuf::from("bin/app")).to_string(),
            "payload entry not found: bin/app"
        );
        let io: ShunError = std::io::Error::new(std::io::ErrorKind::NotFound, "gone").into();
        assert!(io.to_string().starts_with("io error: "));
        let json: ShunError = serde_json::from_str::<u32>("bad").unwrap_err().into();
        assert!(json.to_string().starts_with("json error: "));
    }
}
