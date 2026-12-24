//! The image of a track product, scenery product or publication.

use crate::accessories::railway_tracks::domain::TracksInventoryUowExt;
use crate::accessories::scenery_kits::domain::SceneryInventoryUowExt;
use crate::core::domain::domain_error::DomainError;
use crate::media::application::MediaStoragePort;
use crate::media::domain::image_validation::StorageError;
use crate::media::domain::{ImageError, ProductImageOwner};
use crate::publications::domain::PublicationsUowExt;
use std::path::{Path, PathBuf};

/// Errors of the use cases on product images.
#[derive(Debug, thiserror::Error)]
pub enum ProductImageError {
    #[error("Product not found: {0}")]
    ProductNotFound(String),

    #[error(transparent)]
    Image(#[from] ImageError),

    #[error("Storage error: {0}")]
    Storage(#[from] StorageError),

    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),
}

/// Finds the image file of a product; `None` when it has no image.
pub struct GetProductImage;

impl GetProductImage {
    pub async fn execute<S: MediaStoragePort>(
        owner: &ProductImageOwner,
        models_dir: &Path,
        storage: &S,
    ) -> Result<Option<PathBuf>, ProductImageError> {
        match storage.find_image(owner.storage_id()?, models_dir).await {
            Ok(path) => Ok(Some(path)),
            Err(ImageError::NotFound(_)) => Ok(None),
            Err(err) => Err(err.into()),
        }
    }
}

/// Stores the image of a product, in place of the one it may already have.
pub struct UploadProductImage;

impl UploadProductImage {
    pub async fn execute<S, U>(
        owner: &ProductImageOwner,
        file_name: &str,
        file_data: Vec<u8>,
        storage: &S,
        unit_of_work: &mut U,
    ) -> Result<(), ProductImageError>
    where
        S: MediaStoragePort,
        U: TracksInventoryUowExt + SceneryInventoryUowExt + PublicationsUowExt,
    {
        let id = owner.storage_id()?;
        ensure_product_exists(owner, unit_of_work).await?;
        storage
            .store_image_from_bytes(id, file_name, file_data)
            .await?;
        Ok(())
    }
}

/// Deletes the image of a product; does nothing when it has none.
pub struct DeleteProductImage;

impl DeleteProductImage {
    pub async fn execute<S, U>(
        owner: &ProductImageOwner,
        storage: &S,
        unit_of_work: &mut U,
    ) -> Result<(), ProductImageError>
    where
        S: MediaStoragePort,
        U: TracksInventoryUowExt + SceneryInventoryUowExt + PublicationsUowExt,
    {
        let id = owner.storage_id()?;
        ensure_product_exists(owner, unit_of_work).await?;
        storage.delete_image(id).await?;
        Ok(())
    }
}

async fn ensure_product_exists<U>(
    owner: &ProductImageOwner,
    unit_of_work: &mut U,
) -> Result<(), ProductImageError>
where
    U: TracksInventoryUowExt + SceneryInventoryUowExt + PublicationsUowExt,
{
    let exists = match owner {
        ProductImageOwner::Track(id) => unit_of_work
            .track_products_repo()
            .find_by_id(id)
            .await?
            .is_some(),
        ProductImageOwner::Scenery(id) => unit_of_work
            .scenery_products_repo()
            .find_by_id(id)
            .await?
            .is_some(),
        ProductImageOwner::Publication(id) => unit_of_work
            .publications_repo()
            .find_by_id(id)
            .await?
            .is_some(),
    };
    if exists {
        Ok(())
    } else {
        Err(ProductImageError::ProductNotFound(
            owner.as_ref().to_string(),
        ))
    }
}
