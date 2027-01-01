use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::network;
use crate::core::infrastructure::tracing::RecordTraceErrExt;
use serde::Serialize;
use specta::Type;

/// What the app tells about itself, as written in `Cargo.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    /// The names of the authors, without their email addresses
    pub authors: Vec<String>,
    /// In English only
    pub description: String,
    /// The SPDX identifier of the licence
    pub license: String,
}

pub fn get_app_version_inner() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub fn get_app_version() -> String {
    get_app_version_inner()
}

pub fn get_app_info_inner() -> AppInfo {
    AppInfo {
        version: get_app_version_inner(),
        authors: author_names(env!("CARGO_PKG_AUTHORS")),
        description: env!("CARGO_PKG_DESCRIPTION").to_string(),
        license: env!("CARGO_PKG_LICENSE").to_string(),
    }
}

/// Tells whether the system lets the app use the network. Always true on desktop.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn has_network_access(app: tauri::AppHandle) -> Result<bool, CommandError> {
    network::has_network_access(&app).await.record_trace_err()
}

/// Opens the settings where the user can connect the device, or let the app use the network.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn open_network_settings(app: tauri::AppHandle) -> Result<(), CommandError> {
    network::open_network_settings(&app)
        .await
        .record_trace_err()
}

/// Cargo separates the authors with colons, each as `Name <email>`.
fn author_names(authors: &str) -> Vec<String> {
    authors
        .split(':')
        .map(|author| author.split('<').next().unwrap_or_default().trim())
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

/// What the app tells about itself: version, authors, description and licence.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub fn get_app_info() -> AppInfo {
    get_app_info_inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_name_the_authors_without_their_addresses() {
        assert_eq!(
            author_names("Ada Lovelace <ada@example.com>:Charles Babbage"),
            ["Ada Lovelace", "Charles Babbage"]
        );
        assert!(author_names("").is_empty());
    }

    #[test]
    fn it_should_have_every_detail_of_the_app() {
        let info = get_app_info_inner();

        assert_eq!(info.version, get_app_version_inner());
        assert!(!info.authors.is_empty());
        assert!(!info.description.is_empty());
        assert!(!info.license.is_empty());
    }
}
