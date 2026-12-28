use crate::catalog::domain::railway_model::{RailwayModelId, RailwayModelUowExt};
use crate::core::domain::domain_error::DomainError;
use crate::media::application::{ImageSource, ImageUseCaseError, MediaStoragePort};
use crate::media::domain::{
    RailwayModelImageId, RailwayModelImages, RailwayModelImagesUowExt, StoredImage,
};
use std::path::PathBuf;

/// An image of a railway model with its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundRailwayModelImage {
    pub id: RailwayModelImageId,
    pub path: PathBuf,
    /// Whether it stands for the model. True for one image, when there are any.
    pub is_preferred: bool,
}

/// Finds the images of a railway model, in order.
pub struct GetRailwayModelImages;

impl GetRailwayModelImages {
    /// An image whose file is missing is left out, also when choosing the preferred one.
    pub async fn execute<U: RailwayModelImagesUowExt>(
        model_id: &RailwayModelId,
        storage: &dyn MediaStoragePort,
        session: &mut U,
    ) -> Result<Vec<FoundRailwayModelImage>, ImageUseCaseError> {
        let recorded = session
            .railway_model_images_repo()
            .find_by_model(model_id)
            .await?;
        let mut images = Vec::new();
        let mut paths = Vec::new();
        for image in recorded.iter() {
            match storage.find(&StoredImage::RailwayModel(image.id)).await {
                Ok(Some(path)) => {
                    images.push(image.clone());
                    paths.push(path);
                }
                Ok(None) => tracing::warn!("The file of the image {} is missing", image.id),
                Err(error) => tracing::warn!("Failed to find the image {}: {error}", image.id),
            }
        }

        let images = RailwayModelImages::new(images);
        let preferred = images.preferred();
        Ok(images
            .iter()
            .zip(paths)
            .map(|(image, path)| FoundRailwayModelImage {
                id: image.id,
                path,
                is_preferred: Some(image.id) == preferred,
            })
            .collect())
    }
}

/// Stores the file of a new image, which still has to be recorded.
///
/// It is a step of its own because checking a large image takes time, and the database must not
/// be locked meanwhile.
pub struct StoreRailwayModelImage;

impl StoreRailwayModelImage {
    pub async fn execute<U: RailwayModelUowExt>(
        model_id: &RailwayModelId,
        source: ImageSource,
        storage: &dyn MediaStoragePort,
        session: &mut U,
    ) -> Result<RailwayModelImageId, ImageUseCaseError> {
        ensure_model_exists(model_id, session).await?;
        let image_id = RailwayModelImageId::generate();
        storage
            .store(&StoredImage::RailwayModel(image_id), source)
            .await?;
        Ok(image_id)
    }
}

/// Adds a stored image to those of its railway model, as the last one.
pub struct RecordRailwayModelImage;

impl RecordRailwayModelImage {
    pub async fn execute<U: RailwayModelImagesUowExt>(
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
        unit_of_work: &mut U,
    ) -> Result<(), DomainError> {
        unit_of_work
            .railway_model_images_repo()
            .add(model_id, image_id)
            .await
    }
}

/// Chooses the image that stands for a railway model.
pub struct SetPreferredRailwayModelImage;

impl SetPreferredRailwayModelImage {
    pub async fn execute<U: RailwayModelImagesUowExt>(
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
        unit_of_work: &mut U,
    ) -> Result<(), DomainError> {
        unit_of_work
            .railway_model_images_repo()
            .set_preferred(model_id, image_id)
            .await
    }
}

/// Removes an image from those of a railway model. Its file has to go once this is committed.
///
/// When it was the preferred one, the first of the others takes its place.
pub struct DeleteRailwayModelImage;

impl DeleteRailwayModelImage {
    pub async fn execute<U: RailwayModelImagesUowExt>(
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
        unit_of_work: &mut U,
    ) -> Result<(), DomainError> {
        unit_of_work
            .railway_model_images_repo()
            .delete(model_id, image_id)
            .await
    }
}

async fn ensure_model_exists<U: RailwayModelUowExt>(
    model_id: &RailwayModelId,
    session: &mut U,
) -> Result<(), ImageUseCaseError> {
    let mut models = session.railway_model_repository();
    if models.exists_by_id(model_id).await? {
        Ok(())
    } else {
        Err(ImageUseCaseError::OwnerNotFound(model_id.to_string()))
    }
}
