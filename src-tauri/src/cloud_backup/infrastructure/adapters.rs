/// Infrastructure adapters that implement application ports.
///
/// These adapters wrap the existing infrastructure implementations
/// to provide clean port-based dependencies for the application layer.
use crate::cloud_backup::application::ports::*;
use crate::cloud_backup::domain::{CloudBackupError, GoogleConnection};
use crate::cloud_backup::infrastructure::{DriveClient, OAuthService, OAuthTokens, SecureStorage};
use crate::data_management::application::session_store::ImportSessionStore;
use crate::data_management::domain::ImportState;
use async_trait::async_trait;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;

type Result<T> = std::result::Result<T, CloudBackupError>;

/// OAuth port adapter for OAuthService
pub struct OAuthServiceAdapter {
    oauth_service: Arc<OAuthService>,
    storage: Arc<dyn SecureStorage>,
}

impl OAuthServiceAdapter {
    pub fn new(oauth_service: Arc<OAuthService>, storage: Arc<dyn SecureStorage>) -> Self {
        Self {
            oauth_service,
            storage,
        }
    }
}

#[async_trait]
impl GoogleOAuthPort for OAuthServiceAdapter {
    fn start_oauth_flow(&self, redirect_uri: &str) -> Result<(String, String, String)> {
        let (auth_url, pkce_verifier, csrf_token) =
            self.oauth_service.start_oauth_flow(redirect_uri)?;
        Ok((
            auth_url,
            pkce_verifier.secret().to_string(),
            csrf_token.secret().to_string(),
        ))
    }

    async fn complete_oauth_flow(
        &self,
        auth_code: String,
        pkce_verifier: String,
        redirect_uri: &str,
    ) -> Result<GoogleConnection> {
        self.oauth_service
            .complete_oauth_flow(
                auth_code,
                oauth2::PkceCodeVerifier::new(pkce_verifier),
                redirect_uri,
            )
            .await
    }

    async fn store_tokens(&self, tokens: &OAuthTokens) -> Result<()> {
        // Extract email from tokens or use a default key
        // In practice, the email is obtained from the connection data
        let key = "primary"; // Simplified for now
        self.storage.store_tokens(key, tokens).await
    }

    async fn retrieve_tokens(&self) -> Result<Option<OAuthTokens>> {
        let key = "primary";
        self.storage.retrieve_tokens(key).await
    }

    async fn clear_tokens(&self) -> Result<()> {
        let key = "primary";
        self.storage.delete_tokens(key).await
    }

    async fn has_valid_tokens(&self) -> Result<bool> {
        let key = "primary";
        let has = self.storage.has_tokens(key).await?;
        if has && let Ok(Some(tokens)) = self.storage.retrieve_tokens(key).await {
            return Ok(!tokens.is_expired());
        }
        Ok(false)
    }

    async fn refresh_token(&self, refresh_token: &str) -> Result<OAuthTokens> {
        let _ = refresh_token;
        Err(CloudBackupError::NotImplemented)
    }

    fn get_stored_email(&self) -> Result<Option<String>> {
        // This would need access to the actual stored email
        // For now, we'll return None; the commands layer should track this
        Ok(None)
    }
}

/// Adapter that handles transport-specific OAuth authorization flow for desktop.
pub struct TauriOAuthFlowAdapter;

impl TauriOAuthFlowAdapter {
    pub fn new() -> Self {
        Self
    }

    #[cfg(not(target_os = "android"))]
    fn extract_auth_code(url: &str) -> Option<String> {
        url::Url::parse(url).ok().and_then(|parsed| {
            parsed
                .query_pairs()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.to_string())
        })
    }
}

impl Default for TauriOAuthFlowAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl OAuthAuthorizationFlowPort for TauriOAuthFlowAdapter {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    async fn complete_connection(
        &self,
        oauth_port: Arc<dyn GoogleOAuthPort>,
    ) -> Result<GoogleConnection> {
        #[cfg(not(target_os = "android"))]
        {
            let (tx, rx) = oneshot::channel::<Result<String>>();
            let tx_cell = Arc::new(Mutex::new(Some(tx)));
            let tx_for_closure = tx_cell.clone();

            let port = tauri_plugin_oauth::start(move |url| {
                let maybe_sender = match tx_for_closure.lock() {
                    Ok(mut sender) => sender.take(),
                    Err(_) => {
                        tracing::warn!("OAuth callback sender mutex is poisoned");
                        None
                    }
                };

                if let Some(sender) = maybe_sender {
                    let send_result = match Self::extract_auth_code(&url) {
                        Some(code) => sender.send(Ok(code)),
                        None => sender.send(Err(CloudBackupError::OAuthFailed(
                            "No authorization code in callback URL".to_string(),
                        ))),
                    };
                    if send_result.is_err() {
                        tracing::warn!("OAuth callback receiver dropped before completion");
                    }
                }
            })
            .map_err(|error| {
                CloudBackupError::OAuthFailed(format!("Failed to start OAuth server: {error}"))
            })?;

            let redirect_uri = format!("http://127.0.0.1:{port}");
            let (auth_url, pkce_verifier, _csrf_token) =
                oauth_port.start_oauth_flow(&redirect_uri)?;

            tauri_plugin_opener::open_url(&auth_url, None::<&str>).map_err(|error| {
                CloudBackupError::OAuthFailed(format!("Failed to open OAuth URL: {error}"))
            })?;

            let auth_code = tokio::select! {
                result = rx => result.map_err(|_| CloudBackupError::OAuthCancelled)??,
                _ = tokio::time::sleep(Duration::from_secs(300)) => return Err(CloudBackupError::OAuthTimeout),
            };

            return oauth_port
                .complete_oauth_flow(auth_code, pkce_verifier, &redirect_uri)
                .await;
        }

        #[cfg(target_os = "android")]
        {
            let _ = oauth_port;
            Err(CloudBackupError::NotImplemented)
        }
    }
}

/// CloudBackup storage port adapter
pub struct CloudBackupStorageAdapter {
    drive_client: Arc<dyn DriveClient>,
}

impl CloudBackupStorageAdapter {
    pub fn new(drive_client: Arc<dyn DriveClient>) -> Self {
        Self { drive_client }
    }
}

#[async_trait]
impl CloudBackupStoragePort for CloudBackupStorageAdapter {
    async fn get_or_create_backup_folder(&self) -> Result<String> {
        self.drive_client.get_or_create_backup_folder().await
    }

    async fn upload_file(
        &self,
        folder_id: &str,
        file_name: &str,
        file_data: Vec<u8>,
        metadata: Value,
    ) -> Result<crate::cloud_backup::infrastructure::UploadedFile> {
        self.drive_client
            .upload_file(folder_id, file_name, file_data, metadata)
            .await
    }

    async fn download_file(&self, file_id: &str) -> Result<Vec<u8>> {
        self.drive_client.download_file(file_id).await
    }

    async fn list_files(
        &self,
        folder_id: &str,
    ) -> Result<Vec<crate::cloud_backup::infrastructure::DriveFile>> {
        self.drive_client.list_files(folder_id).await
    }

    async fn delete_file(&self, file_id: &str) -> Result<()> {
        self.drive_client.delete_file(file_id).await
    }

    async fn rename_file(&self, file_id: &str, new_name: &str) -> Result<()> {
        self.drive_client.rename_file(file_id, new_name).await
    }
}

/// Connectivity check port adapter
pub struct ConnectivityCheckAdapter;

impl ConnectivityCheckAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ConnectivityCheckAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ConnectivityCheckPort for ConnectivityCheckAdapter {
    async fn is_online(&self) -> Result<bool> {
        Ok(crate::cloud_backup::infrastructure::is_online().await)
    }

    async fn watch_connectivity(&self) -> Result<tokio::sync::broadcast::Receiver<bool>> {
        // This requires starting the connectivity monitor in infrastructure
        // For now, return a dummy receiver that only sends initial state
        let (tx, rx) = tokio::sync::broadcast::channel(1);
        let _ = tx.send(crate::cloud_backup::infrastructure::is_online().await);
        Ok(rx)
    }
}

/// Import status port adapter backed by the application session store.
pub struct ImportStatusAdapter<'a> {
    store: &'a ImportSessionStore,
}

impl<'a> ImportStatusAdapter<'a> {
    pub fn new(store: &'a ImportSessionStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl ImportStatusPort for ImportStatusAdapter<'_> {
    async fn is_import_in_progress(&self) -> Result<bool> {
        Ok(self
            .store
            .any(|session| matches!(session.state, ImportState::Importing))
            .await)
    }
}
