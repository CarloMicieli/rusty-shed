use crate::accessories::domain::railway_tracks::TrackId;
use crate::accessories::domain::scenery_kits::SceneryId;
use crate::catalog::domain::railway_model::RailwayModelId;
use crate::media::domain::StorageError;
use crate::publications::domain::PublicationId;
use serde::{Deserialize, Serialize};

/// What an image belongs to: each of these can have one image.
///
/// The image of a publication is its cover.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", content = "id", rename_all = "camelCase")]
pub enum ImageKind {
    RailwayModel(RailwayModelId),
    Track(TrackId),
    /// A scenery product
    Accessory(SceneryId),
    Publication(PublicationId),
}

impl AsRef<str> for ImageKind {
    fn as_ref(&self) -> &str {
        match self {
            Self::RailwayModel(id) => id.as_ref(),
            Self::Track(id) => id.as_ref(),
            Self::Accessory(id) => id.as_ref(),
            Self::Publication(id) => id.as_ref(),
        }
    }
}

impl ImageKind {
    /// The id, provided that it can safely become a file name.
    ///
    /// Ids that come from the frontend are not validated when deserialized.
    pub fn storage_id(&self) -> Result<&str, StorageError> {
        let id = self.as_ref();
        let prefix = match self {
            // An import can keep models with ids in another format
            Self::RailwayModel(_) => "",
            Self::Track(_) => "trn:track:",
            Self::Accessory(_) => "trn:scenery:",
            Self::Publication(_) => "trn:publication:",
        };
        let is_safe = !id.is_empty() && !id.contains(['/', '\\', '\0']) && !id.contains("..");
        if is_safe && id.starts_with(prefix) {
            Ok(id)
        } else {
            Err(StorageError::InvalidId(id.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    fn kind(kind: &str, id: &str) -> ImageKind {
        serde_json::from_value(json!({ "kind": kind, "id": id })).expect("image kind")
    }

    #[test]
    fn it_should_accept_the_ids_of_every_kind() {
        for (name, id) in [
            ("railwayModel", "trn:railway-model:roco:43210"),
            ("railwayModel", "local:model"),
            ("track", "trn:track:roco:42410"),
            ("accessory", "trn:scenery:faller:110"),
            ("publication", "trn:publication:steam"),
        ] {
            let image = kind(name, id);
            assert_eq!(image.storage_id().expect("valid id"), id);
            assert_eq!(
                serde_json::to_value(&image).unwrap(),
                json!({ "kind": name, "id": id })
            );
        }
    }

    #[test]
    fn it_should_reject_ids_that_are_unsafe_or_of_another_kind() {
        for (name, id) in [
            ("railwayModel", ""),
            ("railwayModel", "trn:railway-model:../secret:1"),
            ("track", "trn:track:/etc/passwd"),
            ("track", "trn:scenery:faller:110"),
            ("accessory", "trn:scenery:a\\b"),
            ("publication", "trn:publication:.."),
        ] {
            assert!(
                matches!(kind(name, id).storage_id(), Err(StorageError::InvalidId(_))),
                "{name} {id}"
            );
        }
    }
}
