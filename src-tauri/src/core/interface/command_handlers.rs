pub fn get_app_version_inner() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub fn get_app_version() -> String {
    get_app_version_inner()
}
