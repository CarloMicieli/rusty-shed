//! Image Error Types
//!
//! Domain-level errors for image operations.

use thiserror::Error;

/// Errors that can occur during image operations.
///
/// These errors represent domain-level failures when working with railway model images.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ImageError {
    /// Image file was not found in the filesystem.
    ///
    /// Contains the path that was checked.
    #[error("Image not found: {0}")]
    NotFound(String),

    /// Path validation failed (potential security issue).
    ///
    /// This error occurs when:
    /// - Path contains traversal attempts (..)
    /// - Path has non-normal components
    /// - Path is outside allowed directory
    #[error("Invalid path: {0}")]
    InvalidPath(String),

    /// I/O operation failed.
    ///
    /// Contains the error message from the underlying I/O operation.
    #[error("I/O error: {0}")]
    IoError(String),

    /// Model ID is invalid or malformed.
    ///
    /// This error occurs when the model ID doesn't match expected format.
    #[error("Invalid model ID: {0}")]
    InvalidModelId(String),
}

impl From<std::io::Error> for ImageError {
    fn from(err: std::io::Error) -> Self {
        ImageError::IoError(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_error_display() {
        assert_eq!(
            ImageError::NotFound("/path/to/image.png".to_string()).to_string(),
            "Image not found: /path/to/image.png"
        );

        assert_eq!(
            ImageError::InvalidPath("path traversal detected".to_string()).to_string(),
            "Invalid path: path traversal detected"
        );

        assert_eq!(
            ImageError::IoError("permission denied".to_string()).to_string(),
            "I/O error: permission denied"
        );

        assert_eq!(
            ImageError::InvalidModelId("missing namespace".to_string()).to_string(),
            "Invalid model ID: missing namespace"
        );
    }

    #[test]
    fn test_io_error_conversion() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "file not found");
        let img_err: ImageError = io_err.into();

        match img_err {
            ImageError::IoError(msg) => assert!(msg.contains("file not found")),
            _ => panic!("Expected IoError variant"),
        }
    }
}
