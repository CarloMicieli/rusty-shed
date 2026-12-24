//! Port definitions for Cloud Backup application layer.
//!
//! These traits define the abstraction boundaries between application and infrastructure.
//! All infrastructure dependencies are injected via these traits, enforcing Clean
//! Architecture isolation.

use crate::cloud_backup::domain::{
    CloudBackupError, DriveFile, GoogleConnection, OAuthTokens, UploadedFile,
};
use async_trait::async_trait;
use serde_json::Value;
use std::sync::Arc;

type Result<T> = std::result::Result<T, CloudBackupError>;

/// Port for OAuth and authentication operations.
///
/// Abstracts the OAuth flow, token exchange, and secure credential storage.
#[async_trait]
pub trait GoogleOAuthPort: Send + Sync {
    /// Initiate the OAuth PKCE flow for Google authentication.
    ///
    /// Returns the authorization URL and PKCE verifier to be used later.
    fn start_oauth_flow(&self, redirect_uri: &str) -> Result<(String, String, String)>;

    /// Exchange authorization code for access tokens.
    ///
    /// Called after the user grants consent and the authorization code is received.
    async fn complete_oauth_flow(
        &self,
        auth_code: String,
        pkce_verifier: String,
        redirect_uri: &str,
    ) -> Result<GoogleConnection>;

    /// Store OAuth tokens securely for future use.
    async fn store_tokens(&self, tokens: &OAuthTokens) -> Result<()>;

    /// Retrieve stored OAuth tokens.
    async fn retrieve_tokens(&self) -> Result<Option<OAuthTokens>>;

    /// Clear stored OAuth tokens (disconnect).
    async fn clear_tokens(&self) -> Result<()>;

    /// Check if tokens exist that are valid or can be refreshed.
    async fn has_valid_tokens(&self) -> Result<bool>;

    /// Refresh an expired OAuth token.
    async fn refresh_token(&self, refresh_token: &str) -> Result<OAuthTokens>;

    /// Get the user's email from stored connection data.
    async fn get_stored_email(&self) -> Result<Option<String>>;
}

/// Port that drives user-facing OAuth authorization flow.
///
/// Implementations handle transport-specific concerns such as opening the
/// browser and listening for OAuth callback redirects.
#[async_trait]
pub trait OAuthAuthorizationFlowPort: Send + Sync {
    /// Run the full OAuth authorization flow and return the established connection.
    async fn complete_connection(
        &self,
        oauth_port: Arc<dyn GoogleOAuthPort>,
    ) -> Result<GoogleConnection>;
}

/// Port for Google Drive storage operations.
///
/// Abstracts all file operations on Google Drive for backup management.
#[async_trait]
pub trait CloudBackupStoragePort: Send + Sync {
    /// Get or create the dedicated backup folder in appDataFolder.
    async fn get_or_create_backup_folder(&self) -> Result<String>;

    /// Upload a file into the given folder.
    async fn upload_file(
        &self,
        folder_id: &str,
        file_name: &str,
        file_data: Vec<u8>,
        metadata: Value,
    ) -> Result<UploadedFile>;

    /// Download raw file contents by Drive file ID.
    async fn download_file(&self, file_id: &str) -> Result<Vec<u8>>;

    /// List all non-trashed files in a folder, sorted newest first.
    async fn list_files(&self, folder_id: &str) -> Result<Vec<DriveFile>>;

    /// Permanently delete a file (404 is treated as success).
    async fn delete_file(&self, file_id: &str) -> Result<()>;

    /// Rename a file in Drive — used for the stage-and-commit upload pattern.
    async fn rename_file(&self, file_id: &str, new_name: &str) -> Result<()>;
}

/// Port for taking a consistent copy of the live database.
#[async_trait]
pub trait DatabaseSnapshotPort: Send + Sync {
    /// Return the bytes of a standalone SQLite file with every committed change.
    ///
    /// Reading the database file directly is not enough: in WAL mode recent
    /// commits live in a separate file.
    async fn snapshot(&self) -> Result<Vec<u8>>;
}

/// Port for checking network connectivity.
///
/// Abstracts platform-specific connectivity detection.
#[async_trait]
pub trait ConnectivityCheckPort: Send + Sync {
    /// Check if the device is currently online.
    async fn is_online(&self) -> Result<bool>;

    /// Subscribe to connectivity changes (platform-specific implementation).
    /// Returns a channel receiver that broadcasts connectivity changes.
    async fn watch_connectivity(&self) -> Result<tokio::sync::broadcast::Receiver<bool>>;
}

/// Port for checking if data import is in progress.
///
/// Abstracts the check for concurrent import operations to prevent
/// syncing while the database is being modified by an import.
#[async_trait]
pub trait ImportStatusPort: Send + Sync {
    /// Check if a data import operation is currently in progress.
    async fn is_import_in_progress(&self) -> Result<bool>;
}

/// Port for managing operations (backups/restores in progress).
///
/// Prevents concurrent operations that would corrupt database state.
#[async_trait]
pub trait OperationLockPort: Send + Sync {
    /// Try to acquire an exclusive lock for the given operation type.
    async fn try_acquire_lock(&self, operation_type: &str) -> Result<OperationLockGuard>;

    /// Release an acquired lock.
    async fn release_lock(&self, operation_id: String) -> Result<()>;

    /// Check if a lock is currently held for the given operation type.
    async fn is_locked(&self, operation_type: &str) -> Result<bool>;
}

/// Guard for exclusive operation locks.
///
/// Automatically releases the lock when dropped.
pub struct OperationLockGuard {
    pub operation_id: String,
    pub operation_type: String,
    // Lock release is handled by the port implementation
    _release_handler: Box<dyn Fn() + Send + Sync>,
}

impl OperationLockGuard {
    pub fn new<F: Fn() + Send + Sync + 'static>(
        operation_id: String,
        operation_type: String,
        release_handler: F,
    ) -> Self {
        Self {
            operation_id,
            operation_type,
            _release_handler: Box::new(release_handler),
        }
    }
}

impl Drop for OperationLockGuard {
    fn drop(&mut self) {
        (self._release_handler)();
    }
}
