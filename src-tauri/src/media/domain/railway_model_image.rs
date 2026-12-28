use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::domain_error::DomainError;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The id of one image of a railway model, which is also the name of its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, specta::Type)]
#[serde(transparent)]
#[specta(transparent)]
pub struct RailwayModelImageId(#[specta(type = String)] Uuid);

impl RailwayModelImageId {
    /// A new id, different from any other.
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
}

impl std::fmt::Display for RailwayModelImageId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::str::FromStr for RailwayModelImageId {
    type Err = uuid::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(value).map(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailwayModelImage {
    pub id: RailwayModelImageId,
    /// Whether the user chose it to stand for the model
    pub is_preferred: bool,
}

/// The images of one railway model, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RailwayModelImages(Vec<RailwayModelImage>);

impl RailwayModelImages {
    pub fn new(images: Vec<RailwayModelImage>) -> Self {
        Self(images)
    }

    pub fn iter(&self) -> impl Iterator<Item = &RailwayModelImage> {
        self.0.iter()
    }

    /// The image that stands for the model: the one the user chose, or else the first.
    pub fn preferred(&self) -> Option<RailwayModelImageId> {
        self.0
            .iter()
            .find(|image| image.is_preferred)
            .or(self.0.first())
            .map(|image| image.id)
    }
}

/// The records of the images of the railway models. Their files are in the storage.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait RailwayModelImageRepository: Send {
    async fn find_by_model(
        &mut self,
        model_id: &RailwayModelId,
    ) -> Result<RailwayModelImages, DomainError>;

    /// Adds an image after the others.
    async fn add(
        &mut self,
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
    ) -> Result<(), DomainError>;

    /// Makes an image the preferred one, in place of any other.
    ///
    /// Fails with [`DomainError::NotFound`] when the model has no such image.
    async fn set_preferred(
        &mut self,
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
    ) -> Result<(), DomainError>;

    /// Fails with [`DomainError::NotFound`] when the model has no such image.
    async fn delete(
        &mut self,
        model_id: &RailwayModelId,
        image_id: RailwayModelImageId,
    ) -> Result<(), DomainError>;
}

pub trait RailwayModelImagesUowExt: Send {
    fn railway_model_images_repo(&mut self) -> Box<dyn RailwayModelImageRepository + '_>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn image(is_preferred: bool) -> RailwayModelImage {
        RailwayModelImage {
            id: RailwayModelImageId::generate(),
            is_preferred,
        }
    }

    #[test]
    fn it_should_prefer_the_chosen_image_or_else_the_first() {
        let (first, second, chosen) = (image(false), image(false), image(true));
        let images = RailwayModelImages::new(vec![first.clone(), second.clone(), chosen.clone()]);
        assert_eq!(images.preferred(), Some(chosen.id));
        let images = RailwayModelImages::new(vec![first.clone(), second]);
        assert_eq!(images.preferred(), Some(first.id));
        assert_eq!(RailwayModelImages::default().preferred(), None);
    }

    #[test]
    fn it_should_accept_only_uuids_as_ids() {
        let id = RailwayModelImageId::generate();
        let json = serde_json::to_value(id).expect("serialize");
        assert_eq!(json, serde_json::json!(id.to_string()));
        assert_eq!(serde_json::from_value(json).ok(), Some(id));
        for id in ["", "../secret", "trn:railway-model:roco:1"] {
            assert!(serde_json::from_value::<RailwayModelImageId>(id.into()).is_err());
        }
    }
}
