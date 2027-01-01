//! Access of the app to the network, which Android can deny even if the device is connected.
//!
//! The native side is in `NetworkPlugin.kt`.

use crate::core::infrastructure::error::CommandError;

#[cfg(target_os = "android")]
struct NetworkPlugin(tauri::plugin::PluginHandle<tauri::Wry>);

#[cfg(target_os = "android")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct NetworkAccess {
    has_access: bool,
}

/// Registers the native side of this module.
#[cfg(target_os = "android")]
pub fn init() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    use tauri::Manager;

    tauri::plugin::Builder::new("network")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("io.github.carlomicieli.rustyshed", "NetworkPlugin")?;
            app.manage(NetworkPlugin(handle));
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
pub async fn has_network_access(app: &tauri::AppHandle) -> Result<bool, CommandError> {
    use tauri::Manager;

    app.state::<NetworkPlugin>()
        .0
        .run_mobile_plugin_async::<NetworkAccess>("checkAccess", ())
        .await
        .map(|access| access.has_access)
        .map_err(|e| CommandError::unknown(e.to_string()))
}

/// Always true: only Android keeps an app off the network.
#[cfg(not(target_os = "android"))]
pub async fn has_network_access(_app: &tauri::AppHandle) -> Result<bool, CommandError> {
    Ok(true)
}

#[cfg(target_os = "android")]
pub async fn open_network_settings(app: &tauri::AppHandle) -> Result<(), CommandError> {
    use tauri::Manager;

    app.state::<NetworkPlugin>()
        .0
        .run_mobile_plugin_async("openSettings", ())
        .await
        .map_err(|e| CommandError::unknown(e.to_string()))
}

#[cfg(not(target_os = "android"))]
pub async fn open_network_settings(_app: &tauri::AppHandle) -> Result<(), CommandError> {
    Err(CommandError::unknown(
        "the network settings can be opened only on Android",
    ))
}
