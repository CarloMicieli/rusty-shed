/// Infrastructure adapters that implement application ports.
///
/// These adapters wrap the existing infrastructure implementations
/// to provide clean port-based dependencies for the application layer.
use crate::cloud_backup::application::ports::*;
use crate::cloud_backup::domain::{CloudBackupError, ConnectionStatusResponse, GoogleConnection};
use crate::cloud_backup::infrastructure::{
    DriveClient, OAuthService, OAuthTokens, SecureStorage, check_connectivity,
};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;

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
        self.oauth_service.start_oauth_flow(redirect_uri)
    }

    async fn complete_oauth_flow(
        &self,
        auth_code: String,
        pkce_verifier: String,
        redirect_uri: &str,
    ) -> Result<GoogleConnection> {
        self.oauth_service
            .complete_oauth_flow(auth_code, pkce_verifier, redirect_uri)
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
        if has {
            if let Ok(Some(tokens)) = self.storage.retrieve_tokens(key).await {
                return Ok(!tokens.is_expired());
            }
        }
        Ok(false)
    }

    async fn refresh_token(&self, refresh_token: &str) -> Result<OAuthTokens> {
        // Email parameter can be obtained from storage or passed differently
        let key = "primary";
        self.oauth_service
            .refresh_token_with_refresh_token(refresh_token)
            .await
    }

    fn get_stored_email(&self) -> Result<Option<String>> {
        // This would need access to the actual stored email
        // For now, we'll return None; the commands layer should track this
        Ok(None)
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

#[async_trait]
impl ConnectivityCheckPort for ConnectivityCheckAdapter {
    async fn is_online(&self) -> Result<bool> {
        Ok(check_connectivity::is_online().await)
    }

    async fn watch_connectivity(&self) -> Result<tokio::sync::broadcast::Receiver<bool>> {
        // This requires starting the connectivity monitor in infrastructure
        // For now, return a dummy receiver that only sends initial state
        let (tx, rx) = tokio::sync::broadcast::channel(1);
        let _ = tx.send(check_connectivity::is_online().await);
        Ok(rx)
    }
}
