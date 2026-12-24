//! Commands for the images of track products, scenery products and publications.

use super::command_handlers::{map_image_error, map_storage_error};
use crate::core::infrastructure::error::CommandError;
use crate::media::application::{
    DeleteProductImage, GetProductImage, MediaStoragePort, ProductImageError, UploadProductImage,
};
use crate::media::domain::ProductImageOwner;
use crate::media::infrastructure::FileStoragePortImpl;
use crate::state::AppState;
use garde::Validate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, specta::Type, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UploadProductImageBytesArgs {
    #[garde(skip)]
    pub owner: ProductImageOwner,

    #[garde(length(min = 1))]
    pub file_name: String,

    #[garde(length(min = 1))]
    pub file_data: Vec<u8>,
}

fn storage(state: &AppState) -> Result<FileStoragePortImpl, CommandError> {
    FileStoragePortImpl::new(state.models_dir().to_path_buf()).map_err(map_storage_error)
}

fn map_error(err: ProductImageError) -> CommandError {
    match err {
        ProductImageError::ProductNotFound(id) => CommandError::not_found(id),
        ProductImageError::Image(e) => map_image_error(e),
        ProductImageError::Storage(e) => map_storage_error(e),
        ProductImageError::Domain(e) => CommandError::from(e),
    }
}

pub async fn get_product_image_inner(
    state: &AppState,
    owner: ProductImageOwner,
) -> Result<Option<String>, CommandError> {
    let path = GetProductImage::execute(&owner, state.models_dir(), &storage(state)?)
        .await
        .map_err(map_error)?;
    Ok(path.map(|path| path.to_string_lossy().into_owned()))
}

/// The path of the image of a track product, scenery product or publication, if it has one.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_product_image(
    state: tauri::State<'_, AppState>,
    owner: ProductImageOwner,
) -> Result<Option<String>, CommandError> {
    get_product_image_inner(&state, owner).await
}

pub async fn upload_product_image_bytes_inner(
    state: &AppState,
    args: UploadProductImageBytesArgs,
) -> Result<(), CommandError> {
    args.validate().map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    UploadProductImage::execute(
        &args.owner,
        &args.file_name,
        args.file_data,
        &storage(state)?,
        &mut unit_of_work,
    )
    .await
    .map_err(map_error)?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Adds or replaces the image of a track product, scenery product or publication.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn upload_product_image_bytes(
    state: tauri::State<'_, AppState>,
    args: UploadProductImageBytesArgs,
) -> Result<(), CommandError> {
    upload_product_image_bytes_inner(&state, args).await
}

pub async fn delete_product_image_inner(
    state: &AppState,
    owner: ProductImageOwner,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    DeleteProductImage::execute(&owner, &storage(state)?, &mut unit_of_work)
        .await
        .map_err(map_error)?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Deletes the image of a track product, scenery product or publication.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_product_image(
    state: tauri::State<'_, AppState>,
    owner: ProductImageOwner,
) -> Result<(), CommandError> {
    delete_product_image_inner(&state, owner).await
}

/// Removes the image left behind by a product that was just deleted.
///
/// The product is already gone, so a failure is only logged.
pub async fn discard_product_image(state: &AppState, owner: &ProductImageOwner) {
    let result = async {
        let id = owner.storage_id().map_err(map_image_error)?;
        storage(state)?
            .delete_image(id)
            .await
            .map_err(map_storage_error)
    }
    .await;
    if let Err(err) = result {
        tracing::warn!("Failed to delete the image of {}: {err}", owner.as_ref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::railway_tracks::domain::TrackId;
    use crate::accessories::railway_tracks::interface::command_args::DeleteTrackProductArgs;
    use crate::accessories::railway_tracks::interface::command_handlers::delete_railway_track_product_inner;
    use crate::accessories::scenery_kits::domain::SceneryId;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;
    use std::path::{Path, PathBuf};

    const JPEG: &[u8] = &[
        0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00, 0x00,
        0x01, 0x00, 0x01, 0x00, 0x00, 0xFF, 0xD9,
    ];

    async fn setup(pool: &SqlitePool, dir: &Path) -> (AppState, [ProductImageOwner; 2]) {
        for sql in [
            "INSERT INTO manufacturers (id, name) VALUES ('trn:manufacturer:acme', 'ACME')",
            "INSERT INTO track_products (id, track_id, manufacturer_id, product_code) \
             VALUES ('tp', 'trn:track:acme:1', 'trn:manufacturer:acme', '1')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:acme:1', 'trn:manufacturer:acme', '1', 'H0')",
        ] {
            sqlx::query(sql).execute(pool).await.expect("seed");
        }
        let state = AppState::new(
            pool.clone(),
            dir.to_path_buf(),
            PathBuf::new(),
            PathBuf::new(),
        );
        (
            state,
            [track("trn:track:acme:1"), scenery("trn:scenery:acme:1")],
        )
    }

    fn track(id: &str) -> ProductImageOwner {
        ProductImageOwner::Track(TrackId(id.to_string()))
    }

    fn scenery(id: &str) -> ProductImageOwner {
        ProductImageOwner::Scenery(SceneryId::try_from(id).expect("valid id"))
    }

    fn upload(owner: &ProductImageOwner) -> UploadProductImageBytesArgs {
        UploadProductImageBytesArgs {
            owner: owner.clone(),
            file_name: "photo.jpg".to_string(),
            file_data: JPEG.to_vec(),
        }
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .expect("read dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .into_string()
                    .expect("name")
            })
            .collect();
        names.sort();
        names
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_store_replace_and_delete_images(pool: SqlitePool) {
        let dir = tempfile::tempdir().expect("tempdir");
        let (state, owners) = setup(&pool, dir.path()).await;
        for owner in &owners {
            let name = owner.as_ref().replace(':', "_");
            assert_eq!(
                get_product_image_inner(&state, owner.clone())
                    .await
                    .unwrap(),
                None
            );

            // An older image in another format has to go
            std::fs::write(dir.path().join(format!("{name}.png")), b"old").unwrap();
            upload_product_image_bytes_inner(&state, upload(owner))
                .await
                .expect("upload");
            assert_eq!(files(dir.path()), [format!("{name}.jpg")]);

            let path = get_product_image_inner(&state, owner.clone())
                .await
                .unwrap()
                .expect("image");
            assert_eq!(std::fs::read(path).unwrap(), JPEG);

            for _ in 0..2 {
                delete_product_image_inner(&state, owner.clone())
                    .await
                    .expect("delete");
            }
            assert!(files(dir.path()).is_empty());
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_unknown_products_and_unsafe_ids(pool: SqlitePool) {
        let dir = tempfile::tempdir().expect("tempdir");
        let (state, _) = setup(&pool, dir.path()).await;
        for owner in [track("trn:track:acme:9"), scenery("trn:scenery:acme:9")] {
            let result = upload_product_image_bytes_inner(&state, upload(&owner)).await;
            assert!(matches!(result, Err(CommandError::NotFound { .. })));
        }
        for owner in [
            track("trn:track:/../../secret"),
            track("trn:railway-model:acme:1"),
            scenery("trn:scenery:a\\b"),
        ] {
            assert!(
                get_product_image_inner(&state, owner.clone())
                    .await
                    .is_err()
            );
            assert!(
                upload_product_image_bytes_inner(&state, upload(&owner))
                    .await
                    .is_err()
            );
            assert!(delete_product_image_inner(&state, owner).await.is_err());
        }
        assert!(files(dir.path()).is_empty());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_delete_the_image_along_with_its_track(pool: SqlitePool) {
        let dir = tempfile::tempdir().expect("tempdir");
        let (state, [owner, _]) = setup(&pool, dir.path()).await;
        upload_product_image_bytes_inner(&state, upload(&owner))
            .await
            .expect("upload");

        let args = DeleteTrackProductArgs {
            track_id: TrackId("trn:track:acme:1".to_string()),
        };
        delete_railway_track_product_inner(&state, args)
            .await
            .expect("delete");

        assert!(files(dir.path()).is_empty());
    }
}
