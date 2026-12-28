//! Commands for the images of railway models, tracks, scenery products and publications.

use crate::core::domain::domain_error::RefusalReason;
use crate::core::infrastructure::error::CommandError;
use crate::media::application::{
    DeleteImage, EncodeAvif, GetImage, ImageSource, ImageUseCaseError, PreviewImage, UploadImage,
};
use crate::media::domain::{ImageKind, StorageError};
use crate::state::AppState;
use garde::Validate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UploadImageBytesArgs {
    #[garde(skip)]
    pub image: ImageKind,

    /// The original name of the file, only for the log
    #[garde(length(min = 1))]
    pub file_name: String,

    #[garde(length(min = 1))]
    pub file_data: Vec<u8>,
}

/// The image to make a preview of
#[derive(Debug, Clone, Deserialize, Serialize, specta::Type, Validate)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum PreviewImageArgs {
    /// A file of the user, or a stored image
    Path(#[garde(length(min = 1))] String),
    /// An image that is not in a file yet
    Bytes(#[garde(length(min = 1))] Vec<u8>),
}

impl From<PreviewImageArgs> for ImageSource {
    fn from(args: PreviewImageArgs) -> Self {
        match args {
            PreviewImageArgs::Path(path) => Self::Path(path.into()),
            PreviewImageArgs::Bytes(bytes) => Self::Bytes(bytes),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct EncodeAvifArgs {
    /// An image in any supported format
    #[garde(length(min = 1))]
    pub file_data: Vec<u8>,
}

fn map_storage_error(err: StorageError) -> CommandError {
    let message = err.to_string();
    match err {
        StorageError::InvalidId(_) => CommandError::validation_field("id", message),
        StorageError::Validation(_) => {
            CommandError::business_rule(RefusalReason::InvalidImage, message)
        }
        StorageError::OutsideStorage(_) => {
            CommandError::business_rule(RefusalReason::Other, message)
        }
        StorageError::FileNotFound(_) => CommandError::not_found(message),
        StorageError::DirectoryCreation(_)
        | StorageError::ReadFailed(_)
        | StorageError::WriteFailed(_)
        | StorageError::DeleteFailed(_) => CommandError::unknown(message),
    }
}

fn map_error(err: ImageUseCaseError) -> CommandError {
    match err {
        ImageUseCaseError::OwnerNotFound(id) => CommandError::not_found(id),
        ImageUseCaseError::Storage(e) => map_storage_error(e),
        ImageUseCaseError::Domain(e) => CommandError::from(e),
    }
}

pub async fn get_image_inner(
    state: &AppState,
    image: ImageKind,
) -> Result<Option<String>, CommandError> {
    let path = GetImage::execute(&image, state.image_storage())
        .await
        .map_err(map_error)?;
    Ok(path.map(|path| path.to_string_lossy().into_owned()))
}

/// The absolute path of an image, if there is one.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_image(
    state: tauri::State<'_, AppState>,
    image: ImageKind,
) -> Result<Option<String>, CommandError> {
    get_image_inner(&state, image).await
}

async fn upload(
    state: &AppState,
    image: &ImageKind,
    source: ImageSource,
) -> Result<(), CommandError> {
    // The database is only read, to check what the image belongs to
    let mut session = state.read_session().await?;
    UploadImage::execute(image, source, state.image_storage(), &mut session)
        .await
        .map_err(map_error)
}

pub async fn upload_image_bytes_inner(
    state: &AppState,
    args: UploadImageBytesArgs,
) -> Result<(), CommandError> {
    args.validate().map_err(CommandError::from)?;
    upload(state, &args.image, ImageSource::Bytes(args.file_data))
        .await
        .inspect_err(|err| tracing::warn!("Failed to upload {}: {err}", args.file_name))
}

/// Adds or replaces an image with the given content.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn upload_image_bytes(
    state: tauri::State<'_, AppState>,
    args: UploadImageBytesArgs,
) -> Result<(), CommandError> {
    upload_image_bytes_inner(&state, args).await
}

pub async fn delete_image_inner(state: &AppState, image: ImageKind) -> Result<(), CommandError> {
    let mut session = state.read_session().await?;
    DeleteImage::execute(&image, state.image_storage(), &mut session)
        .await
        .map_err(map_error)
}

/// Deletes an image; does nothing when there is none.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_image(
    state: tauri::State<'_, AppState>,
    image: ImageKind,
) -> Result<(), CommandError> {
    delete_image_inner(&state, image).await
}

pub async fn preview_image_inner(
    state: &AppState,
    args: PreviewImageArgs,
) -> Result<Option<String>, CommandError> {
    args.validate().map_err(CommandError::from)?;
    let path = PreviewImage::execute(args.into(), state.image_codec())
        .await
        .map_err(map_error)?;
    Ok(path.map(|path| path.to_string_lossy().into_owned()))
}

/// The absolute path of a copy that the web view can show; nothing when it can show the original.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn preview_image(
    state: tauri::State<'_, AppState>,
    args: PreviewImageArgs,
) -> Result<Option<String>, CommandError> {
    preview_image_inner(&state, args).await
}

pub async fn encode_avif_inner(
    state: &AppState,
    args: EncodeAvifArgs,
) -> Result<Vec<u8>, CommandError> {
    args.validate().map_err(CommandError::from)?;
    EncodeAvif::execute(args.file_data, state.image_codec())
        .await
        .map_err(map_error)
}

/// Converts an image to AVIF, without storing it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn encode_avif(
    state: tauri::State<'_, AppState>,
    args: EncodeAvifArgs,
) -> Result<Vec<u8>, CommandError> {
    encode_avif_inner(&state, args).await
}

/// Removes the image left behind by a product that was just deleted.
///
/// The product is already gone, so a failure is only logged.
pub async fn discard_product_image(state: &AppState, image: &ImageKind) {
    if let Err(err) = state.image_storage().delete(image).await {
        tracing::warn!("Failed to delete the image of {}: {err}", image.as_ref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::domain::ValidationError;
    use crate::media::test_images::{avif, jpeg, png};
    use pretty_assertions::assert_eq;
    use serde_json::json;
    use sqlx::SqlitePool;
    use std::path::Path;

    async fn setup(pool: &SqlitePool, dir: &Path) -> AppState {
        for sql in [
            "INSERT INTO manufacturers (id, name) VALUES ('trn:manufacturer:acme', 'ACME')",
            "INSERT INTO railway_models \
             (id, manufacturer_id, product_code, power_method, scale, epoch, category) \
             VALUES ('trn:railway-model:acme:1', 'trn:manufacturer:acme', '1', 'DC', 'H0', 'VI', \
                     'LOCOMOTIVES')",
            "INSERT INTO track_products (id, track_id, manufacturer_id, product_code) \
             VALUES ('tp', 'trn:track:acme:1', 'trn:manufacturer:acme', '1')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:acme:1', 'trn:manufacturer:acme', '1', 'H0')",
        ] {
            sqlx::query(sql).execute(pool).await.expect("seed");
        }
        AppState::for_test_with(pool.clone(), dir.to_path_buf())
    }

    fn kind(kind: &str, id: &str) -> ImageKind {
        serde_json::from_value(json!({ "kind": kind, "id": id })).expect("image kind")
    }

    fn bytes(image: &ImageKind) -> UploadImageBytesArgs {
        UploadImageBytesArgs {
            image: image.clone(),
            file_name: "photo.jpg".to_string(),
            file_data: jpeg(),
        }
    }

    // Covers of publications are tested with the publications
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_store_and_delete_images(pool: SqlitePool) {
        let dir = tempfile::tempdir().expect("tempdir");
        let state = setup(&pool, dir.path()).await;
        let chosen = dir.path().join("photo.png");
        std::fs::write(&chosen, png()).unwrap();
        for image in [
            kind("railwayModel", "trn:railway-model:acme:1"),
            kind("track", "trn:track:acme:1"),
            kind("accessory", "trn:scenery:acme:1"),
        ] {
            assert_eq!(get_image_inner(&state, image.clone()).await.unwrap(), None);

            upload_image_bytes_inner(&state, bytes(&image))
                .await
                .expect("upload bytes");
            let path = get_image_inner(&state, image.clone()).await.unwrap();
            assert_eq!(std::fs::read(path.expect("image")).unwrap(), jpeg());

            for _ in 0..2 {
                delete_image_inner(&state, image.clone())
                    .await
                    .expect("delete");
            }
            assert_eq!(get_image_inner(&state, image).await.unwrap(), None);
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_unknown_owners_and_unsafe_ids(pool: SqlitePool) {
        let dir = tempfile::tempdir().expect("tempdir");
        let state = setup(&pool, dir.path()).await;
        for image in [
            kind("railwayModel", "trn:railway-model:acme:9"),
            kind("track", "trn:track:acme:9"),
            kind("accessory", "trn:scenery:acme:9"),
            kind("publication", "trn:publication:unknown"),
        ] {
            let uploaded = upload_image_bytes_inner(&state, bytes(&image)).await;
            assert!(matches!(uploaded, Err(CommandError::NotFound { .. })));
            let deleted = delete_image_inner(&state, image).await;
            assert!(matches!(deleted, Err(CommandError::NotFound { .. })));
        }
        let image = kind("track", "trn:track:/../../secret");
        for error in [
            get_image_inner(&state, image.clone()).await.map(|_| ()),
            upload_image_bytes_inner(&state, bytes(&image)).await,
            delete_image_inner(&state, image).await,
        ] {
            assert!(matches!(error, Err(CommandError::ValidationError { .. })));
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_convert_images_from_and_to_avif(pool: SqlitePool) {
        let dir = tempfile::tempdir().expect("tempdir");
        let state = setup(&pool, dir.path()).await;
        let chosen = dir.path().join("photo.avif");
        std::fs::write(&chosen, avif()).unwrap();

        let path = chosen.to_string_lossy().into_owned();
        let from_path = preview_image_inner(&state, PreviewImageArgs::Path(path)).await;
        let from_bytes = preview_image_inner(&state, PreviewImageArgs::Bytes(avif())).await;
        let preview = from_path.expect("preview").expect("path");
        assert_eq!(from_bytes.expect("preview"), Some(preview.clone()));

        let file_data = std::fs::read(preview).unwrap();
        let encoded = encode_avif_inner(&state, EncodeAvifArgs { file_data })
            .await
            .expect("encode");
        assert_eq!(
            image::guess_format(&encoded).unwrap(),
            image::ImageFormat::Avif
        );

        let damaged = PreviewImageArgs::Bytes(vec![1]);
        assert!(matches!(
            preview_image_inner(&state, damaged).await,
            Err(CommandError::BusinessRule { .. })
        ));
        let empty = EncodeAvifArgs { file_data: vec![] };
        assert!(matches!(
            encode_avif_inner(&state, empty).await,
            Err(CommandError::ValidationError { .. })
        ));
    }

    #[test]
    fn it_should_tell_the_kinds_of_errors_apart() {
        let text = || "x".to_string();
        assert!(matches!(
            map_storage_error(StorageError::InvalidId(text())),
            CommandError::ValidationError { fields, .. } if fields.contains_key("id")
        ));
        for error in [
            StorageError::OutsideStorage(text()),
            ValidationError::CorruptedImage.into(),
            ValidationError::TooManyPixels.into(),
            ValidationError::UnsupportedFormat { format: text() }.into(),
            ValidationError::FileTooLarge {
                size_mb: 51,
                max_mb: 50,
            }
            .into(),
        ] {
            let mapped = map_storage_error(error);
            assert!(matches!(mapped, CommandError::BusinessRule { .. }));
        }
        assert!(matches!(
            map_storage_error(StorageError::FileNotFound(text())),
            CommandError::NotFound { .. }
        ));
        for error in [
            StorageError::DirectoryCreation(text()),
            StorageError::ReadFailed(text()),
            StorageError::WriteFailed(text()),
            StorageError::DeleteFailed(text()),
        ] {
            let mapped = map_storage_error(error);
            assert!(matches!(mapped, CommandError::Unknown { .. }));
        }
    }
}
