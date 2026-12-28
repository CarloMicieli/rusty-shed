//! Where images are stored, and under which names.
//!
//! Shared by the storage and by the backups, which copy the files as they are.

use crate::media::domain::{ImageKind, StoredImage};
use std::path::{Path, PathBuf};

/// The extensions of the stored images; an import can also bring `.jpeg` files.
pub const EXTENSIONS: [&str; 5] = ["jpg", "jpeg", "png", "webp", "avif"];

/// The folder of the images of one kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFolder {
    Models,
    Tracks,
    Accessories,
    Publications,
}

impl From<&StoredImage> for ImageFolder {
    fn from(image: &StoredImage) -> Self {
        match image {
            StoredImage::RailwayModel(_) => Self::Models,
            StoredImage::Single(ImageKind::Track(_)) => Self::Tracks,
            StoredImage::Single(ImageKind::Accessory(_)) => Self::Accessories,
            StoredImage::Single(ImageKind::Publication(_)) => Self::Publications,
        }
    }
}

impl ImageFolder {
    pub const ALL: [Self; 4] = [
        Self::Models,
        Self::Tracks,
        Self::Accessories,
        Self::Publications,
    ];

    pub fn path(self, media_root: &Path) -> PathBuf {
        media_root.join(match self {
            Self::Models => "models",
            Self::Tracks => "tracks",
            Self::Accessories => "accessories",
            Self::Publications => "publications",
        })
    }

    /// Every file that can hold the image of `id`, whether it exists or not.
    pub fn candidates(self, media_root: &Path, id: &str) -> [PathBuf; EXTENSIONS.len()] {
        let folder = self.path(media_root);
        EXTENSIONS.map(|extension| folder.join(file_name(id, extension)))
    }
}

/// The file name of an image; colons are not allowed in the file names of every system.
pub fn file_name(id: &str, extension: &str) -> String {
    format!("{}.{extension}", id.replace([':', ' '], "_"))
}

pub fn has_image_extension(path: impl AsRef<Path>) -> bool {
    path.as_ref()
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| EXTENSIONS.contains(&extension.to_lowercase().as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_name_files_after_the_id() {
        assert_eq!(
            file_name("trn:track:my brand:1", "png"),
            "trn_track_my_brand_1.png"
        );
    }

    #[test]
    fn it_should_keep_a_folder_for_every_kind() {
        let root = Path::new("/data");
        let folders = ImageFolder::ALL.map(|folder| folder.path(root));
        assert_eq!(
            folders,
            ["models", "tracks", "accessories", "publications"].map(|name| root.join(name))
        );
        assert_eq!(
            ImageFolder::Tracks.candidates(root, "a:b"),
            ["jpg", "jpeg", "png", "webp", "avif"]
                .map(|ext| root.join(format!("tracks/a_b.{ext}")))
        );
    }

    #[test]
    fn it_should_recognise_image_files() {
        for name in ["a.png", "a.jpg", "b/a.JPEG", "a.webp", "a.AVIF"] {
            assert!(has_image_extension(name), "{name}");
        }
        for name in ["a.gif", "a", "png", ""] {
            assert!(!has_image_extension(name), "{name}");
        }
    }
}
