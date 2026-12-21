use crate::media::domain::ImageError;
use crate::scenery_inventory::domain::SceneryId;
use crate::tracks_inventory::domain::TrackId;
use serde::{Deserialize, Serialize};

/// An accessory product that can have one image.
///
/// Images are stored by id next to those of the railway models; the prefixes
/// of the ids keep them apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", content = "id", rename_all = "camelCase")]
pub enum ProductImageOwner {
    Track(TrackId),
    Scenery(SceneryId),
}

impl AsRef<str> for ProductImageOwner {
    fn as_ref(&self) -> &str {
        match self {
            Self::Track(id) => id.as_ref(),
            Self::Scenery(id) => id.as_ref(),
        }
    }
}

impl ProductImageOwner {
    /// The id, provided that it can safely become a file name.
    ///
    /// Ids that come from the frontend are not validated when deserialized.
    pub fn storage_id(&self) -> Result<&str, ImageError> {
        let id = self.as_ref();
        let prefix = match self {
            Self::Track(_) => "trn:track:",
            Self::Scenery(_) => "trn:scenery:",
        };
        if !id.starts_with(prefix) || id.contains(['/', '\\']) || id.contains("..") {
            return Err(ImageError::InvalidPath(id.to_string()));
        }
        Ok(id)
    }
}
