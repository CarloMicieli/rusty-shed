use image::{ImageError, ImageReader};
use std::io::{BufRead, Seek};
use thiserror::Error;

/// Maximum file size for uploaded images (50 MB)
pub const MAX_FILE_SIZE_BYTES: u64 = 50 * 1024 * 1024;

/// Supported image formats
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Jpeg,
    Png,
    WebP,
    Avif,
}

impl ImageFormat {
    /// The extension of new files in this format
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::WebP => "webp",
            Self::Avif => "avif",
        }
    }
}

/// Reasons to reject an image
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ValidationError {
    #[error("File size ({size_mb} MB) exceeds maximum allowed size ({max_mb} MB)")]
    FileTooLarge { size_mb: u64, max_mb: u64 },

    #[error("Unsupported format: {format}. Supported formats: JPEG, PNG, WebP, AVIF")]
    UnsupportedFormat { format: String },

    #[error("Image file is corrupted or invalid")]
    CorruptedImage,

    #[error("The image has too many pixels")]
    TooManyPixels,
}

/// Domain service for image validation
pub struct ImageValidator;

impl ImageValidator {
    pub fn validate_size(bytes: u64) -> Result<(), ValidationError> {
        const MB: u64 = 1024 * 1024;
        if bytes > MAX_FILE_SIZE_BYTES {
            return Err(ValidationError::FileTooLarge {
                size_mb: bytes.div_ceil(MB),
                max_mb: MAX_FILE_SIZE_BYTES / MB,
            });
        }
        Ok(())
    }

    /// Detects the format from the content, whatever the name of the file says.
    ///
    /// The whole image is decoded, to find files that are damaged after a valid start. This
    /// takes a while: async code has to call it on a blocking thread.
    pub fn validate_content(content: impl BufRead + Seek) -> Result<ImageFormat, ValidationError> {
        let reader = ImageReader::new(content)
            .with_guessed_format()
            .map_err(|_| ValidationError::CorruptedImage)?;
        let format = match reader.format() {
            Some(image::ImageFormat::Jpeg) => ImageFormat::Jpeg,
            Some(image::ImageFormat::Png) => ImageFormat::Png,
            Some(image::ImageFormat::WebP) => ImageFormat::WebP,
            Some(image::ImageFormat::Avif) => ImageFormat::Avif,
            Some(other) => {
                return Err(ValidationError::UnsupportedFormat {
                    format: format!("{other:?}"),
                });
            }
            None => return Err(ValidationError::CorruptedImage),
        };
        // There is no decoder for it on Android, where the web view shows the image by itself
        if format == ImageFormat::Avif && cfg!(target_os = "android") {
            return Ok(format);
        }
        // The reader limits the memory that an image can ask for
        reader.decode().map_err(|error| match error {
            ImageError::Limits(_) => ValidationError::TooManyPixels,
            _ => ValidationError::CorruptedImage,
        })?;
        Ok(format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::test_images::{avif, jpeg, png, webp};
    use pretty_assertions::assert_eq;
    use std::io::Cursor;

    fn validate(bytes: &[u8]) -> Result<ImageFormat, ValidationError> {
        ImageValidator::validate_content(Cursor::new(bytes))
    }

    #[test]
    fn it_should_detect_the_supported_formats() {
        assert_eq!(validate(&jpeg()), Ok(ImageFormat::Jpeg));
        assert_eq!(validate(&png()), Ok(ImageFormat::Png));
        assert_eq!(validate(&webp()), Ok(ImageFormat::WebP));
        assert_eq!(validate(&avif()), Ok(ImageFormat::Avif));
    }

    #[test]
    fn it_should_reject_damaged_images() {
        for image in [jpeg(), png(), webp(), avif()] {
            let truncated = &image[..image.len() / 2];
            assert_eq!(validate(truncated), Err(ValidationError::CorruptedImage));
            assert_eq!(validate(&image[..4]), Err(ValidationError::CorruptedImage));
        }
        assert_eq!(validate(b""), Err(ValidationError::CorruptedImage));
    }

    #[test]
    fn it_should_reject_other_files() {
        for content in [&b"This is not an image"[..], b"%PDF-1.4\n"] {
            assert_eq!(validate(content), Err(ValidationError::CorruptedImage));
        }
        for content in [&b"GIF89a"[..], b"BM", &[0x49, 0x49, 0x2A, 0x00]] {
            assert!(matches!(
                validate(content),
                Err(ValidationError::UnsupportedFormat { .. })
            ));
        }
    }

    #[test]
    fn it_should_limit_the_file_size() {
        assert_eq!(ImageValidator::validate_size(MAX_FILE_SIZE_BYTES), Ok(()));
        assert_eq!(
            ImageValidator::validate_size(MAX_FILE_SIZE_BYTES + 1),
            Err(ValidationError::FileTooLarge {
                size_mb: 51,
                max_mb: 50
            })
        );
    }
}
