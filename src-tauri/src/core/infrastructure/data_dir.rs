//! Where the application keeps its data.
//!
//! Release builds use the standard folders of Tauri. Debug builds can move all of them under one
//! folder with the [`DATA_DIR_VARIABLE`] environment variable, so that development instances do
//! not share a database.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use tauri::utils::config::AppDirectoriesOverride;
use tauri::{Manager, Runtime};

/// Environment variable with the data folder of a development instance.
pub const DATA_DIR_VARIABLE: &str = "RUSTY_SHED_DATA_DIR";

/// Relative folders start here. Tauri alone would start from the folder of the binary.
const PROJECT_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

const DATABASE_FILE: &str = "database.sqlite";

/// Moves the application folders where [`DATA_DIR_VARIABLE`] says, in debug builds only.
///
/// It must run before the application is built, as the plugins and the webview resolve their
/// folders from the configuration.
pub fn apply_data_dir_override(config: &mut tauri::Config) {
    let folder = data_dir_override(
        std::env::var_os(DATA_DIR_VARIABLE),
        Path::new(PROJECT_ROOT),
        cfg!(debug_assertions),
    );
    if let Some(folder) = folder {
        config.app.app_directories_override = Some(AppDirectoriesOverride::Root(folder));
    }
}

/// Returns the folder to use in place of the standard ones, if any.
///
/// An empty value counts as no value.
fn data_dir_override(
    value: Option<OsString>,
    project_root: &Path,
    debug_build: bool,
) -> Option<PathBuf> {
    let value = value.filter(|value| debug_build && !value.is_empty())?;
    // `join` keeps an absolute value as it is
    Some(without_parent_components(&project_root.join(value)))
}

/// Removes the `..` components. Tauri keeps them in the scope of the files that the page may load,
/// where they would match none.
fn without_parent_components(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                result.pop();
            }
            other => result.push(other),
        }
    }
    result
}

/// Returns the path of the SQLite database. Its WAL and SHM files are next to it.
///
/// # Errors
/// Fails when the data folder cannot be resolved.
pub fn database_path<R: Runtime>(app: &impl Manager<R>) -> tauri::Result<PathBuf> {
    Ok(app.path().app_data_dir()?.join(DATABASE_FILE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn root() -> PathBuf {
        std::env::temp_dir().join("project")
    }

    #[rstest]
    #[case::no_variable(None)]
    #[case::empty_variable(Some(""))]
    fn it_should_keep_the_default_folders(#[case] value: Option<&str>) {
        assert_eq!(
            None,
            data_dir_override(value.map(OsString::from), &root(), true)
        );
    }

    #[test]
    fn it_should_ignore_the_variable_in_release_builds() {
        let folder = std::env::temp_dir().join("agent-1");

        assert_eq!(None, data_dir_override(Some(folder.into()), &root(), false));
    }

    #[test]
    fn it_should_use_an_absolute_folder_as_it_is() {
        let folder = std::env::temp_dir().join("agent-1");

        assert_eq!(
            Some(folder.clone()),
            data_dir_override(Some(folder.into()), &root(), true)
        );
    }

    #[test]
    fn it_should_resolve_a_relative_folder_from_the_project_root() {
        assert_eq!(
            Some(root().join(".dev-data/agent-1")),
            data_dir_override(Some(".dev-data/agent-1".into()), &root(), true)
        );
    }

    #[test]
    fn it_should_leave_no_parent_component_in_the_folder() {
        assert_eq!(
            Some(std::env::temp_dir().join("shared")),
            data_dir_override(Some("../shared".into()), &root(), true)
        );
    }
}
