//! Copies of the archives to import that have no path, as it happens on Android.

use crate::backup::domain::BackupError;
use std::io::{ErrorKind, Read};
use std::path::Path;
use tempfile::TempPath;

/// Start of the address that Android gives to a chosen file, instead of its path.
const CONTENT_ADDRESS: &str = "content://";

const ZIP_SIGNATURE: [u8; 2] = *b"PK";
const GZIP_SIGNATURE: [u8; 2] = [0x1f, 0x8b];

/// `true` for the address of a file that only the system can open.
pub fn is_content_address(file_path: &str) -> bool {
    file_path.starts_with(CONTENT_ADDRESS)
}

/// Copies an archive to `folder`, in a file that is deleted when the returned path is dropped.
///
/// The address of an archive does not tell its format, so the extension of the copy comes from the
/// first bytes.
///
/// # Errors
/// Returns `BackupError::InvalidInput` when it is neither a ZIP nor a gzip file.
pub fn copy_archive(mut archive: impl Read, folder: &Path) -> Result<TempPath, BackupError> {
    let mut signature = [0; 2];
    match archive.read_exact(&mut signature) {
        Err(error) if error.kind() != ErrorKind::UnexpectedEof => return Err(io_error(error)),
        // A shorter file keeps the zeros, and has no known signature
        _ => {}
    }
    let extension = match signature {
        ZIP_SIGNATURE => ".zip",
        GZIP_SIGNATURE => ".tar.gz",
        _ => {
            return Err(BackupError::InvalidInput(
                "The file is not a ZIP or tar.gz archive".to_string(),
            ));
        }
    };

    std::fs::create_dir_all(folder).map_err(io_error)?;
    let mut copy = tempfile::Builder::new()
        .prefix("import-")
        .suffix(extension)
        .tempfile_in(folder)
        .map_err(io_error)?;
    std::io::copy(&mut signature.as_slice().chain(archive), &mut copy).map_err(io_error)?;
    Ok(copy.into_temp_path())
}

fn io_error(error: std::io::Error) -> BackupError {
    BackupError::IoError(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_tell_an_address_from_a_path() {
        assert!(is_content_address(
            "content://com.android.providers.downloads.documents/document/msf%3A36"
        ));
        assert!(!is_content_address("/home/user/export.zip"));
        assert!(!is_content_address("C:\\Users\\user\\export.zip"));
    }

    #[test]
    fn it_should_name_the_copy_after_the_format_of_its_content() {
        let folder = tempfile::tempdir().expect("folder");
        let cases: [(&[u8], &str); 2] = [
            (b"PK\x03\x04 archive", ".zip"),
            (b"\x1f\x8b\x08 archive", ".tar.gz"),
        ];

        for (content, extension) in cases {
            let copy = copy_archive(content, &folder.path().join("import")).expect("copy");
            assert!(copy.to_string_lossy().ends_with(extension));
            assert_eq!(std::fs::read(&copy).expect("read the copy"), content);
        }
    }

    #[test]
    fn it_should_delete_the_copy_when_its_path_is_dropped() {
        let folder = tempfile::tempdir().expect("folder");

        let copy = copy_archive(b"PK archive".as_slice(), folder.path()).expect("copy");
        assert!(copy.exists());
        drop(copy);

        assert_eq!(folder.path().read_dir().expect("list").count(), 0);
    }

    #[test]
    fn it_should_refuse_a_file_that_is_not_an_archive() {
        let folder = tempfile::tempdir().expect("folder");

        for content in [b"".as_slice(), b"P", b"%PDF-1.7"] {
            let result = copy_archive(content, folder.path());
            assert!(matches!(result, Err(BackupError::InvalidInput(_))));
        }
        assert_eq!(folder.path().read_dir().expect("list").count(), 0);
    }
}
