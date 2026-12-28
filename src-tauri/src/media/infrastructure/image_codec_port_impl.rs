use super::file_storage_port_impl::{copy_source, write_error};
use crate::media::application::{ImageCodecPort, ImageSource};
use crate::media::domain::{ImageValidator, StorageError, ValidationError};
use image::codecs::avif::AvifEncoder;
use image::{DynamicImage, ImageReader};
use std::io::{Cursor, ErrorKind};
use std::path::{Path, PathBuf};

/// From 1 to 100; the result looks like the original, and is smaller than a JPEG
const AVIF_QUALITY: u8 = 80;
/// From 1 to 10; the slower ones save little space
const AVIF_SPEED: u8 = 9;

/// Converts images with the `image` crate.
///
/// The previews are kept, under a name that depends on the content of the image, until the next
/// start. They are not in an `ImageFolder`, so that backups leave them out.
pub struct ImageCodecPortImpl {
    previews: PathBuf,
}

impl ImageCodecPortImpl {
    /// `media_root` is the folder that contains the folders of the images.
    pub fn new(media_root: &Path) -> Self {
        Self {
            previews: media_root.join("previews"),
        }
    }

    /// Removes the previews of images that may be gone, once at startup.
    pub async fn clear_previews(&self) -> Result<(), StorageError> {
        match tokio::fs::remove_dir_all(&self.previews).await {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(StorageError::DeleteFailed(format!(
                "{}: {e}",
                self.previews.display()
            ))),
            _ => Ok(()),
        }
    }
}

fn encode_blocking(content: Vec<u8>) -> Result<Vec<u8>, StorageError> {
    ImageValidator::validate_size(content.len() as u64)?;
    let image = ImageReader::new(Cursor::new(content))
        .with_guessed_format()
        .map_err(|_| ValidationError::CorruptedImage)?
        .decode()
        .map_err(|_| ValidationError::CorruptedImage)?;
    // Without alpha when there is nothing transparent, which makes a smaller file
    let image = match image.to_rgba8() {
        pixels if pixels.pixels().all(|pixel| pixel[3] == u8::MAX) => {
            DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(pixels).to_rgb8())
        }
        pixels => DynamicImage::ImageRgba8(pixels),
    };
    let mut encoded = Vec::new();
    image
        .write_with_encoder(AvifEncoder::new_with_speed_quality(
            &mut encoded,
            AVIF_SPEED,
            AVIF_QUALITY,
        ))
        .map_err(write_error)?;
    Ok(encoded)
}

#[async_trait::async_trait]
impl ImageCodecPort for ImageCodecPortImpl {
    #[cfg(not(target_os = "android"))]
    async fn preview(&self, source: ImageSource) -> Result<Option<PathBuf>, StorageError> {
        let folder = self.previews.clone();
        tokio::task::spawn_blocking(move || preview::create(&folder, source))
            .await
            .map_err(write_error)?
            .map(Some)
    }

    #[cfg(target_os = "android")]
    async fn preview(&self, _source: ImageSource) -> Result<Option<PathBuf>, StorageError> {
        Ok(None)
    }

    async fn encode_avif(&self, content: Vec<u8>) -> Result<Vec<u8>, StorageError> {
        tokio::task::spawn_blocking(move || encode_blocking(content))
            .await
            .map_err(write_error)?
    }
}

#[cfg(not(target_os = "android"))]
mod preview {
    use super::{ImageSource, StorageError, ValidationError, copy_source, write_error};
    use crate::media::infrastructure::file_storage_port_impl::directory_error;
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageError, ImageFormat, ImageReader};
    use mp4parse::{ImageMirror, ImageRotation, ParseStrictness};
    use sha2::{Digest, Sha256};
    use std::io::{BufWriter, Cursor};
    use std::path::{Path, PathBuf};
    use tempfile::NamedTempFile;

    fn image_error(error: ImageError) -> StorageError {
        match error {
            ImageError::Limits(_) => ValidationError::TooManyPixels,
            _ => ValidationError::CorruptedImage,
        }
        .into()
    }

    /// Turns an AVIF as its container says, which the decoder does not do.
    ///
    /// The rotation comes before the mirroring (MIAF, ISO/IEC 23000-22 § 7.3.6.7).
    fn upright(content: &[u8], image: DynamicImage) -> Result<DynamicImage, ValidationError> {
        let context = mp4parse::read_avif(&mut Cursor::new(content), ParseStrictness::Normal)
            .map_err(|_| ValidationError::CorruptedImage)?;
        // The angles of the file are anti-clockwise
        let image = match context.image_rotation() {
            Ok(ImageRotation::D0) => image,
            Ok(ImageRotation::D90) => image.rotate270(),
            Ok(ImageRotation::D180) => image.rotate180(),
            Ok(ImageRotation::D270) => image.rotate90(),
            Err(_) => return Err(ValidationError::CorruptedImage),
        };
        let mirror = context
            .image_mirror_ptr()
            .map_err(|_| ValidationError::CorruptedImage)?;
        // SAFETY: the pointer is null, or refers to a property of `context`, which is still here
        Ok(match unsafe { mirror.as_ref() } {
            None => image,
            Some(ImageMirror::TopBottom) => image.flipv(),
            Some(ImageMirror::LeftRight) => image.fliph(),
        })
    }

    pub fn create(folder: &Path, source: ImageSource) -> Result<PathBuf, StorageError> {
        let mut content = Vec::new();
        copy_source(source, &mut content)?;

        let name: String = Sha256::digest(&content)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let target = folder.join(format!("{name}.png"));
        if target.is_file() {
            return Ok(target);
        }

        let reader = ImageReader::new(Cursor::new(&content))
            .with_guessed_format()
            .map_err(|_| ValidationError::CorruptedImage)?;
        let format = reader.format();
        let mut decoder = reader.into_decoder().map_err(image_error)?;
        let color_profile = decoder.icc_profile().ok().flatten();
        let mut image = DynamicImage::from_decoder(decoder).map_err(image_error)?;
        if format == Some(ImageFormat::Avif) {
            image = upright(&content, image)?;
        }
        let image = image.to_rgba8();

        std::fs::create_dir_all(folder).map_err(|e| directory_error(folder, &e))?;
        // Not in place at once, as another task may be about to read the same preview
        let mut file = NamedTempFile::new_in(folder).map_err(write_error)?;
        let mut encoder = PngEncoder::new_with_quality(
            BufWriter::new(file.as_file_mut()),
            CompressionType::Fast,
            FilterType::Adaptive,
        );
        if let Some(profile) = color_profile.filter(|profile| !profile.is_empty()) {
            encoder.set_icc_profile(profile).map_err(write_error)?;
        }
        image.write_with_encoder(encoder).map_err(write_error)?;
        file.persist(&target).map_err(write_error)?;
        Ok(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::test_images::{avif, jpeg, png, webp};
    use image::{ImageFormat, Rgba, RgbaImage};
    use pretty_assertions::assert_eq;
    use tempfile::TempDir;

    const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);

    fn setup() -> (TempDir, ImageCodecPortImpl) {
        let dir = tempfile::tempdir().expect("tempdir");
        let codec = ImageCodecPortImpl::new(dir.path());
        (dir, codec)
    }

    async fn preview(codec: &ImageCodecPortImpl, content: &[u8]) -> RgbaImage {
        let source = ImageSource::Bytes(content.to_vec());
        let path = codec.preview(source).await.expect("preview");
        image::open(path.expect("path"))
            .expect("open the preview")
            .to_rgba8()
    }

    fn is_close(actual: Rgba<u8>, expected: Rgba<u8>) -> bool {
        std::iter::zip(actual.0, expected.0).all(|(a, b)| a.abs_diff(b) < 16)
    }

    /// Red and opaque on the left, transparent on the right
    fn half_transparent_png() -> Vec<u8> {
        let pixels = RgbaImage::from_fn(64, 32, |x, _| if x < 32 { RED } else { Rgba([0; 4]) });
        let mut content = Cursor::new(Vec::new());
        pixels
            .write_to(&mut content, ImageFormat::Png)
            .expect("encode");
        content.into_inner()
    }

    #[tokio::test]
    async fn it_should_keep_the_size_and_transparency_in_both_directions() {
        let (_dir, codec) = setup();
        let encoded = codec
            .encode_avif(half_transparent_png())
            .await
            .expect("encode");
        assert_eq!(image::guess_format(&encoded).unwrap(), ImageFormat::Avif);

        let decoded = preview(&codec, &encoded).await;
        assert_eq!(decoded.dimensions(), (64, 32));
        assert!(is_close(*decoded.get_pixel(8, 16), RED));
        assert!(decoded.get_pixel(56, 16)[3] < 16);
    }

    #[tokio::test]
    async fn it_should_turn_images_upright() {
        let (_dir, codec) = setup();
        // Both are 32 x 16 before they are turned, red on the left and blue on the right
        for (content, is_red_on_top) in [
            (&include_bytes!("../fixtures/rotated.avif")[..], false),
            (
                &include_bytes!("../fixtures/rotated_and_mirrored.avif")[..],
                true,
            ),
        ] {
            let image = preview(&codec, content).await;
            assert_eq!(image.dimensions(), (16, 32));
            let is_red = |y| {
                let pixel = image.get_pixel(8, y);
                pixel[0] > pixel[2]
            };
            assert_eq!((is_red(4), is_red(28)), (is_red_on_top, !is_red_on_top));
        }
    }

    #[tokio::test]
    async fn it_should_convert_every_supported_format() {
        let (_dir, codec) = setup();
        for content in [jpeg(), png(), webp(), avif()] {
            assert_eq!(preview(&codec, &content).await.dimensions(), (32, 16));
            let encoded = codec.encode_avif(content).await.expect("encode");
            assert_eq!(preview(&codec, &encoded).await.dimensions(), (32, 16));
        }
    }

    #[tokio::test]
    async fn it_should_make_one_preview_for_each_content_until_the_next_start() {
        let (dir, codec) = setup();
        codec.clear_previews().await.expect("nothing to clear");
        let chosen = dir.path().join("photo.avif");
        std::fs::write(&chosen, avif()).unwrap();

        let from_path = codec.preview(ImageSource::Path(chosen.clone())).await;
        let from_bytes = codec.preview(ImageSource::Bytes(avif())).await;
        assert_eq!(from_path, from_bytes);
        assert_eq!(std::fs::read_dir(&codec.previews).unwrap().count(), 1);

        codec.clear_previews().await.expect("clear");
        assert!(!codec.previews.exists());
        assert!(chosen.exists());
    }

    #[tokio::test]
    async fn it_should_reject_damaged_images() {
        let (dir, codec) = setup();
        let content = avif();
        for damaged in [&content[..content.len() / 2], b"not an image", b""] {
            let source = ImageSource::Bytes(damaged.to_vec());
            let corrupted = StorageError::from(ValidationError::CorruptedImage);
            assert_eq!(codec.preview(source).await, Err(corrupted.clone()));
            assert_eq!(codec.encode_avif(damaged.to_vec()).await, Err(corrupted));
        }
        let missing = ImageSource::Path(dir.path().join("missing.avif"));
        assert!(matches!(
            codec.preview(missing).await,
            Err(StorageError::FileNotFound(_))
        ));
    }
}
