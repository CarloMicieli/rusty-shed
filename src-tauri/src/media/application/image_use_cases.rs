use crate::accessories::domain::railway_tracks::TracksInventoryUowExt;
use crate::accessories::domain::scenery_kits::SceneryInventoryUowExt;
use crate::catalog::domain::railway_model::RailwayModelUowExt;
use crate::core::domain::domain_error::DomainError;
use crate::media::application::{ImageCodecPort, ImageSource, MediaStoragePort};
use crate::media::domain::{ImageKind, StorageError};
use crate::publications::domain::PublicationsUowExt;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum ImageUseCaseError {
    /// There is nothing with this id that could have an image.
    #[error("Not found: {0}")]
    OwnerNotFound(String),

    #[error(transparent)]
    Storage(#[from] StorageError),

    #[error(transparent)]
    Domain(#[from] DomainError),
}

/// Finds the file of an image; `None` when there is none.
pub struct GetImage;

impl GetImage {
    pub async fn execute(
        image: &ImageKind,
        storage: &dyn MediaStoragePort,
    ) -> Result<Option<PathBuf>, ImageUseCaseError> {
        Ok(storage.find(image).await?)
    }
}

/// Makes an image that the web view can show; `None` when it can show the image as it is.
pub struct PreviewImage;

impl PreviewImage {
    pub async fn execute(
        source: ImageSource,
        codec: &dyn ImageCodecPort,
    ) -> Result<Option<PathBuf>, ImageUseCaseError> {
        Ok(codec.preview(source).await?)
    }
}

/// Converts an image to AVIF, as the web view cannot do it.
pub struct EncodeAvif;

impl EncodeAvif {
    pub async fn execute(
        content: Vec<u8>,
        codec: &dyn ImageCodecPort,
    ) -> Result<Vec<u8>, ImageUseCaseError> {
        Ok(codec.encode_avif(content).await?)
    }
}

/// Stores an image, in place of the one there may already be.
pub struct UploadImage;

impl UploadImage {
    pub async fn execute<U>(
        image: &ImageKind,
        source: ImageSource,
        storage: &dyn MediaStoragePort,
        session: &mut U,
    ) -> Result<(), ImageUseCaseError>
    where
        U: RailwayModelUowExt + TracksInventoryUowExt + SceneryInventoryUowExt + PublicationsUowExt,
    {
        ensure_owner_exists(image, session).await?;
        storage.store(image, source).await?;
        Ok(())
    }
}

/// Deletes an image; does nothing when there is none.
pub struct DeleteImage;

impl DeleteImage {
    pub async fn execute<U>(
        image: &ImageKind,
        storage: &dyn MediaStoragePort,
        session: &mut U,
    ) -> Result<(), ImageUseCaseError>
    where
        U: RailwayModelUowExt + TracksInventoryUowExt + SceneryInventoryUowExt + PublicationsUowExt,
    {
        ensure_owner_exists(image, session).await?;
        storage.delete(image).await?;
        Ok(())
    }
}

async fn ensure_owner_exists<U>(image: &ImageKind, session: &mut U) -> Result<(), ImageUseCaseError>
where
    U: RailwayModelUowExt + TracksInventoryUowExt + SceneryInventoryUowExt + PublicationsUowExt,
{
    let id = image.storage_id()?;
    let exists = match image {
        ImageKind::RailwayModel(id) => session.railway_model_repository().exists_by_id(id).await?,
        ImageKind::Track(id) => session
            .track_products_repo()
            .find_by_id(id)
            .await?
            .is_some(),
        ImageKind::Accessory(id) => session
            .scenery_products_repo()
            .find_by_id(id)
            .await?
            .is_some(),
        ImageKind::Publication(id) => session.publications_repo().find_by_id(id).await?.is_some(),
    };
    if exists {
        Ok(())
    } else {
        Err(ImageUseCaseError::OwnerNotFound(id.to_string()))
    }
}
