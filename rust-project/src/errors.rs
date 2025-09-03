use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur during Unicode control character detection
#[derive(Error, Debug)]
pub enum UnicodeControlError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("UTF-8 encoding error in file {path}: {source}")]
    Utf8 {
        path: PathBuf,
        #[source]
        source: std::string::FromUtf8Error,
    },

    #[error("Invalid regex pattern: {0}")]
    Regex(#[from] regex::Error),

    #[error("Configuration error: {message}")]
    Config { message: String },

    #[error("File not found: {path}")]
    FileNotFound { path: PathBuf },

    #[error("Permission denied accessing {path}")]
    PermissionDenied { path: PathBuf },

    #[error("Invalid Unicode codepoint: {codepoint:#x}")]
    InvalidCodepoint { codepoint: u32 },
}

/// Result type for Unicode control operations
pub type Result<T> = std::result::Result<T, UnicodeControlError>;

/// Convenience methods for creating errors
impl UnicodeControlError {
    pub fn config<S: Into<String>>(message: S) -> Self {
        Self::Config {
            message: message.into(),
        }
    }

    pub fn file_not_found<P: Into<PathBuf>>(path: P) -> Self {
        Self::FileNotFound { path: path.into() }
    }

    pub fn permission_denied<P: Into<PathBuf>>(path: P) -> Self {
        Self::PermissionDenied { path: path.into() }
    }

    pub fn utf8_error<P: Into<PathBuf>>(path: P, source: std::string::FromUtf8Error) -> Self {
        Self::Utf8 {
            path: path.into(),
            source,
        }
    }

    pub fn invalid_codepoint(codepoint: u32) -> Self {
        Self::InvalidCodepoint { codepoint }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let config_err = UnicodeControlError::config("test message");
        assert!(matches!(config_err, UnicodeControlError::Config { .. }));

        let file_err = UnicodeControlError::file_not_found("/nonexistent");
        assert!(matches!(file_err, UnicodeControlError::FileNotFound { .. }));

        let perm_err = UnicodeControlError::permission_denied("/restricted");
        assert!(matches!(
            perm_err,
            UnicodeControlError::PermissionDenied { .. }
        ));

        let cp_err = UnicodeControlError::invalid_codepoint(0x110000);
        assert!(matches!(
            cp_err,
            UnicodeControlError::InvalidCodepoint { .. }
        ));
    }

    #[test]
    fn test_error_display() {
        let config_err = UnicodeControlError::config("test message");
        assert_eq!(config_err.to_string(), "Configuration error: test message");

        let file_err = UnicodeControlError::file_not_found("/nonexistent");
        assert_eq!(file_err.to_string(), "File not found: /nonexistent");
    }
}
