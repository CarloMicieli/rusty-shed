use crate::media::domain::{ImageKind, RailwayModelImageId, StorageError};

/// The address of one image file in the storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredImage {
    /// The only image of what it belongs to
    Single(ImageKind),
    /// One of the images of a railway model
    RailwayModel(RailwayModelImageId),
}

impl From<&ImageKind> for StoredImage {
    fn from(image: &ImageKind) -> Self {
        Self::Single(image.clone())
    }
}

impl StoredImage {
    /// The id to name the file after, provided that it can safely become a file name.
    pub fn storage_id(&self) -> Result<String, StorageError> {
        match self {
            Self::Single(image) => image.storage_id().map(ToString::to_string),
            // A UUID is always safe
            Self::RailwayModel(id) => Ok(id.to_string()),
        }
    }
}
