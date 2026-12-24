use crate::accessories::railway_tracks::domain::TrackId;
use crate::accessories::scenery_kits::domain::SceneryId;
use crate::media::domain::ImageError;
use crate::publications::domain::PublicationId;
use serde::{Deserialize, Serialize};

/// A product, other than a railway model, that can have one image.
///
/// The image of a publication is its cover.
///
/// Images are stored by id next to those of the railway models; the prefixes
/// of the ids keep them apart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "type", content = "id", rename_all = "camelCase")]
pub enum ProductImageOwner {
    Track(TrackId),
    Scenery(SceneryId),
    Publication(PublicationId),
}

impl AsRef<str> for ProductImageOwner {
    fn as_ref(&self) -> &str {
        match self {
            Self::Track(id) => id.as_ref(),
            Self::Scenery(id) => id.as_ref(),
            Self::Publication(id) => id.as_ref(),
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
            Self::Publication(_) => "trn:publication:",
        };
        if !id.starts_with(prefix) || id.contains(['/', '\\']) || id.contains("..") {
            return Err(ImageError::InvalidPath(id.to_string()));
        }
        Ok(id)
    }
}
