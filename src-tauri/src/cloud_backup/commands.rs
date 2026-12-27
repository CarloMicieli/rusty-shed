use crate::cloud_backup::application;
use crate::cloud_backup::domain::*;
use crate::cloud_backup::infrastructure::adapters::{
    CloudBackupStorageAdapter, ConnectivityCheckAdapter, ImportStatusAdapter, OAuthServiceAdapter,
    SqliteSnapshotAdapter, TauriOAuthFlowAdapter,
};
use crate::cloud_backup::infrastructure::{
    DriveClient, GoogleDriveClient, OAuthService, OAuthTokens, SecureStorage, check_connectivity,
    create_platform_storage,
};
use crate::core::domain::domain_error::RefusalReason;
use crate::core::infrastructure::data_dir::database_path;
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::tracing::RecordTraceErrExt;
use crate::state::AppState;
use async_trait::async_trait;
use std::sync::Arc;
use tauri::{AppHandle, State};

/// Google OAuth Client ID — loaded from the `GOOGLE_CLIENT_ID` build-time
/// environment variable. See "Google Drive backup" in `CONTRIBUTING.md`.
/// Falls back to an empty string which will cause Google to reject requests.
const GOOGLE_CLIENT_ID: &str = match option_env!("GOOGLE_CLIENT_ID") {
    Some(id) => id,
    None => "",
};

/// Google OAuth client secret, from the `GOOGLE_CLIENT_SECRET` build-time variable.
/// Google rejects token requests from desktop clients without it.
const GOOGLE_CLIENT_SECRET: Option<&str> = option_env!("GOOGLE_CLIENT_SECRET");

const STORAGE_SERVICE: &str = "com.rusty-shed.oauth.google";

/// Time for the frontend to show the outcome of a restore before the restart.
const RESTART_DELAY: std::time::Duration = std::time::Duration::from_millis(1500);
/// Longer than [`RESTART_DELAY`], to leave time to read why the restore failed
const FAILED_RESTORE_RESTART_DELAY: std::time::Duration = std::time::Duration::from_secs(6);

fn create_oauth_service(storage: Arc<dyn SecureStorage>) -> OAuthService {
    OAuthService::new(GOOGLE_CLIENT_ID.to_string(), storage)
        .with_client_secret(GOOGLE_CLIENT_SECRET.map(str::to_string))
}

/// Map a `CloudBackupError` to a typed `CommandError`.
impl From<CloudBackupError> for CommandError {
    fn from(err: CloudBackupError) -> Self {
        match err {
            CloudBackupError::NotConnected => CommandError::business_rule(
                RefusalReason::CloudBackup,
                "NOT_CONNECTED: Not connected to Google Drive",
            ),
            CloudBackupError::OfflineError => CommandError::business_rule(
                RefusalReason::CloudBackup,
                "OFFLINE_ERROR: No internet connection",
            ),
            CloudBackupError::OAuthCancelled => CommandError::business_rule(
                RefusalReason::CloudBackup,
                "OAUTH_CANCELLED: OAuth flow was cancelled",
            ),
            CloudBackupError::OAuthTimeout => CommandError::business_rule(
                RefusalReason::CloudBackup,
                "OAUTH_TIMEOUT: OAuth flow timed out",
            ),
            CloudBackupError::TokenExpired => CommandError::business_rule(
                RefusalReason::CloudBackup,
                "TOKEN_EXPIRED: Please reconnect your Google account",
            ),
            CloudBackupError::ImportInProgress => CommandError::business_rule(
                RefusalReason::CloudBackup,
                "IMPORT_IN_PROGRESS: Cannot backup while import is in progress",
            ),
            CloudBackupError::InvalidConfirmation => {
                CommandError::validation_field("confirmation", "Must type 'RESTORE' to confirm")
            }
            CloudBackupError::BackupNotFound(id) => {
                CommandError::not_found(format!("Backup not found: {id}"))
            }
            CloudBackupError::IntegrityCheckFailed(msg) => CommandError::business_rule(
                RefusalReason::CloudBackup,
                format!("INTEGRITY_ERROR: {msg}"),
            ),
            CloudBackupError::NotImplemented => CommandError::business_rule(
                RefusalReason::CloudBackup,
                "NOT_IMPLEMENTED: This operation is not supported on this platform",
            ),
            other => CommandError::unknown(other.to_string()),
        }
    }
}

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

/// Inner implementation for `cloud_backup_get_connection_status`
pub async fn cloud_backup_get_connection_status_inner(
    state: &AppState,
) -> std::result::Result<ConnectionStatusResponse, CommandError> {
    let storage = create_platform_storage(STORAGE_SERVICE.to_string());
    let user_email = state.connected_email();
    let oauth_service = Arc::new(create_oauth_service(storage.clone()));
    let oauth_port = Arc::new(OAuthServiceAdapter::new(oauth_service, storage));

    let mut response = application::get_connection_status(oauth_port, user_email)
        .await
        .map_err(CommandError::from)?;

    // The other commands take the account from here, also after a restart
    if response.email.is_some() {
        state.set_connected_email(response.email.clone());
    }

    // Enrich with in-memory last_sync_at (persists for the session)
    if response.last_sync_at.is_none() {
        response.last_sync_at = state.last_sync_at();
    }

    Ok(response)
}

/// Get current Google connection status
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_get_connection_status(
    state: State<'_, AppState>,
) -> std::result::Result<ConnectionStatusResponse, CommandError> {
    cloud_backup_get_connection_status_inner(&state)
        .await
        .record_trace_err()
}

/// Initiate Google OAuth flow
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_connect_google(
    _app: AppHandle,
    state: State<'_, AppState>,
) -> std::result::Result<ConnectionStatusResponse, CommandError> {
    let storage = create_platform_storage(STORAGE_SERVICE.to_string());
    let oauth_service = Arc::new(create_oauth_service(storage.clone()));
    let oauth_port = Arc::new(OAuthServiceAdapter::new(oauth_service, storage));
    let oauth_flow_port = Arc::new(TauriOAuthFlowAdapter::new());

    let response = application::connect_google(oauth_port, oauth_flow_port)
        .await
        .map_err(CommandError::from)?;

    // Store the connected email in AppState for use by other commands
    if let Some(email) = &response.email {
        state.set_connected_email(Some(email.clone()));
    }

    Ok(response)
}

/// Inner implementation for `cloud_backup_disconnect_google`
pub async fn cloud_backup_disconnect_google_inner(
    state: &AppState,
) -> std::result::Result<(), CommandError> {
    let _user_email = state.connected_email().ok_or_else(|| {
        CommandError::business_rule(RefusalReason::CloudBackup, "NOT_CONNECTED: Not connected")
    })?;

    let storage = create_platform_storage(STORAGE_SERVICE.to_string());
    let oauth_service = Arc::new(create_oauth_service(storage.clone()));
    let oauth_port = Arc::new(OAuthServiceAdapter::new(oauth_service, storage));

    application::disconnect_google(oauth_port)
        .await
        .map_err(CommandError::from)?;

    // Clear connected email from AppState
    state.set_connected_email(None);
    state.set_last_sync_at(None);

    Ok(())
}

/// Disconnect Google account
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_disconnect_google(
    _app: AppHandle,
    state: State<'_, AppState>,
) -> std::result::Result<(), CommandError> {
    cloud_backup_disconnect_google_inner(&state)
        .await
        .record_trace_err()
}

/// Inner implementation for `cloud_backup_check_connectivity`
pub async fn cloud_backup_check_connectivity_inner()
-> std::result::Result<ConnectivityStatus, CommandError> {
    check_connectivity().await.map_err(CommandError::from)
}

/// Check internet connectivity
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_check_connectivity()
-> std::result::Result<ConnectivityStatus, CommandError> {
    cloud_backup_check_connectivity_inner()
        .await
        .record_trace_err()
}

/// Inner implementation for `cloud_backup_sync_now`
pub async fn cloud_backup_sync_now_inner(
    _app: &tauri::AppHandle,
    state: &AppState,
) -> std::result::Result<BackupListItem, CommandError> {
    ensure_online_for_sync(crate::cloud_backup::infrastructure::is_online().await)?;

    let user_email = resolve_connected_user_email(state.connected_email())?;
    let access_token = load_connected_access_token(&user_email).await?;
    let client = build_google_drive_client(access_token);

    let db_pool = state.db_pool();
    let snapshot_port = Arc::new(SqliteSnapshotAdapter::new(
        db_pool.clone(),
        state.db_path().to_path_buf(),
    ));

    let storage_port = Arc::new(CloudBackupStorageAdapter::new(client));
    let connectivity_port = Arc::new(ConnectivityCheckAdapter::new());
    let import_port = Arc::new(ImportStatusAdapter::new(&state.import_session_store));
    let record_count_pool = db_pool.clone();
    let record_count_fn =
        move || -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<u64>> + Send>> {
            let pool = record_count_pool.clone();
            Box::pin(async move {
                sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM owned_rolling_stocks")
                    .fetch_one(&pool)
                    .await
                    .map(|count| count as u64)
                    .map_err(|error| CloudBackupError::UnexpectedError(error.to_string()))
            })
        };
    let schema_version_pool = db_pool.clone();
    let schema_version_fn =
        move || -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<i32>> + Send>> {
            let pool = schema_version_pool.clone();
            Box::pin(async move {
                sqlx::query_scalar::<_, i64>("PRAGMA schema_version")
                    .fetch_one(&pool)
                    .await
                    .map(|version| version as i32)
                    .map_err(|error| CloudBackupError::UnexpectedError(error.to_string()))
            })
        };

    // Mark operation as in-progress
    state.set_sync_state(None, true, 0.0, "Preparing backup…");

    let result = application::sync_backup(
        snapshot_port,
        storage_port,
        connectivity_port,
        import_port,
        &record_count_fn,
        &schema_version_fn,
    )
    .await;

    finalize_sync_state(state, &result);

    result.map_err(CommandError::from)
}

fn ensure_online_for_sync(is_online: bool) -> std::result::Result<(), CommandError> {
    if !is_online {
        return Err(CommandError::from(CloudBackupError::OfflineError));
    }

    Ok(())
}

fn resolve_connected_user_email(
    connected_email: Option<String>,
) -> std::result::Result<String, CommandError> {
    connected_email.ok_or_else(|| CommandError::from(CloudBackupError::NotConnected))
}

async fn load_connected_access_token(
    user_email: &str,
) -> std::result::Result<String, CommandError> {
    let storage = create_platform_storage(STORAGE_SERVICE.to_string());
    let oauth_service = create_oauth_service(storage.clone());

    resolve_access_token_with_storage(storage.as_ref(), &oauth_service, user_email).await
}

fn build_google_drive_client(access_token: String) -> Arc<dyn DriveClient + Send + Sync> {
    Arc::new(GoogleDriveClient::new(
        GOOGLE_CLIENT_ID.to_string(),
        access_token,
    ))
}

fn finalize_sync_state(
    state: &AppState,
    result: &std::result::Result<BackupListItem, CloudBackupError>,
) {
    match result {
        Ok(item) => {
            state.set_sync_state(None, false, 100.0, "Backup complete");
            state.set_last_sync_at(Some(item.created_at.clone()));
        }
        Err(_) => {
            state.set_sync_state(None, false, 0.0, "Backup failed");
        }
    }
}

/// Sync (backup) to Google Drive
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_sync_now(
    app: AppHandle,
    state: State<'_, AppState>,
) -> std::result::Result<BackupListItem, CommandError> {
    cloud_backup_sync_now_inner(&app, &state)
        .await
        .record_trace_err()
}

/// Inner implementation for `cloud_backup_list_backups`
pub async fn cloud_backup_list_backups_inner(
    state: &AppState,
) -> std::result::Result<BackupListResponse, CommandError> {
    // Check if online
    if !crate::cloud_backup::infrastructure::is_online().await {
        return Err(CommandError::from(CloudBackupError::OfflineError));
    }

    let user_email = state
        .connected_email()
        .ok_or_else(|| CommandError::from(CloudBackupError::NotConnected))?;

    let args = ListBackupsArgs {};
    let drive_client = build_google_drive_client(load_connected_access_token(&user_email).await?);
    let storage_port = Arc::new(CloudBackupStorageAdapter::new(drive_client));
    application::list_backups(args, storage_port)
        .await
        .map_err(CommandError::from)
}

/// Get list of available backups
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_list_backups(
    _app: AppHandle,
    state: State<'_, AppState>,
) -> std::result::Result<BackupListResponse, CommandError> {
    cloud_backup_list_backups_inner(&state)
        .await
        .record_trace_err()
}

/// Inner implementation for `cloud_backup_get_sync_status`
pub async fn cloud_backup_get_sync_status_inner(
    state: &AppState,
) -> std::result::Result<SyncStatusResponse, CommandError> {
    let (operation_id, is_syncing, progress_percent, status_message) = state.sync_state();
    Ok(SyncStatusResponse {
        operation_id,
        is_syncing,
        progress_percent,
        status_message,
    })
}

/// Get current sync operation status
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_get_sync_status(
    state: State<'_, AppState>,
) -> std::result::Result<SyncStatusResponse, CommandError> {
    cloud_backup_get_sync_status_inner(&state)
        .await
        .record_trace_err()
}

fn validate_restore_confirmation(
    args: &RestoreBackupArgs,
) -> std::result::Result<(), CommandError> {
    if args.confirmation != "RESTORE" {
        return Err(CommandError::validation_field(
            "confirmation",
            "Must be 'RESTORE'",
        ));
    }

    Ok(())
}

fn ensure_online_for_restore(is_online: bool) -> std::result::Result<(), CommandError> {
    if !is_online {
        return Err(CommandError::from(CloudBackupError::OfflineError));
    }

    Ok(())
}

fn resolve_restore_user_email(
    connected_email: Option<String>,
) -> std::result::Result<String, CommandError> {
    resolve_connected_user_email(connected_email)
}

#[async_trait]
trait RestoreTokenRefresher: Send + Sync {
    async fn refresh_token(
        &self,
        user_email: &str,
    ) -> std::result::Result<OAuthTokens, CommandError>;
}

#[async_trait]
impl RestoreTokenRefresher for OAuthService {
    async fn refresh_token(
        &self,
        user_email: &str,
    ) -> std::result::Result<OAuthTokens, CommandError> {
        OAuthService::refresh_token(self, user_email)
            .await
            .map_err(CommandError::from)
    }
}

async fn prepare_restore_drive_client(
    state: &AppState,
    args: &RestoreBackupArgs,
) -> std::result::Result<Arc<dyn DriveClient + Send + Sync>, CommandError> {
    validate_restore_confirmation(args)?;

    ensure_online_for_restore(crate::cloud_backup::infrastructure::is_online().await)?;

    let user_email = resolve_restore_user_email(state.connected_email())?;
    let access_token = load_connected_access_token(&user_email).await?;

    Ok(build_google_drive_client(access_token))
}

async fn resolve_access_token_with_storage(
    storage: &dyn SecureStorage,
    refresher: &(dyn RestoreTokenRefresher + Send + Sync),
    user_email: &str,
) -> std::result::Result<String, CommandError> {
    let tokens = storage
        .retrieve_tokens(user_email)
        .await
        .map_err(CommandError::from)?
        .ok_or_else(|| CommandError::from(CloudBackupError::NotConnected))?;

    if tokens.is_expired() {
        let refreshed = refresher.refresh_token(user_email).await?;
        storage
            .store_tokens(user_email, &refreshed)
            .await
            .map_err(CommandError::from)?;
        return Ok(refreshed.access_token_str().to_string());
    }

    Ok(tokens.access_token_str().to_string())
}

/// Inner implementation for `cloud_backup_restore`
pub async fn cloud_backup_restore_inner(
    app: tauri::AppHandle,
    state: &AppState,
    args: RestoreBackupArgs,
    db_path: std::path::PathBuf,
) -> std::result::Result<(), CommandError> {
    let drive_client = prepare_restore_drive_client(state, &args).await?;

    let storage_port = Arc::new(CloudBackupStorageAdapter::new(drive_client));
    let close_database = state.close_database();
    application::restore_backup(
        args,
        &db_path,
        storage_port,
        || async { crate::cloud_backup::infrastructure::is_online().await },
        || close_database,
        // The closed pool cannot be reopened, so the app needs a new process
        move |restored| {
            let delay = if restored {
                RESTART_DELAY
            } else {
                FAILED_RESTORE_RESTART_DELAY
            };
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(delay).await;
                app.request_restart();
            });
        },
    )
    .await
    .map_err(CommandError::from)?;

    Ok(())
}

/// Restore database from backup
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn cloud_backup_restore(
    app: AppHandle,
    state: State<'_, AppState>,
    args: RestoreBackupArgs,
) -> std::result::Result<(), CommandError> {
    let db_path = database_path(&app)
        .map_err(|e| CommandError::unknown(format!("Failed to resolve app data dir: {}", e)))?;

    cloud_backup_restore_inner(app, &state, args, db_path)
        .await
        .record_trace_err()
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use pretty_assertions::assert_eq;
    use std::collections::HashMap;
    use std::sync::Mutex;

    fn restore_args_with_confirmation(confirmation: &str) -> RestoreBackupArgs {
        RestoreBackupArgs {
            backup_id: "backup-1".to_string(),
            confirmation: confirmation.to_string(),
        }
    }

    #[derive(Default)]
    struct TestStorage {
        tokens: Mutex<HashMap<String, OAuthTokens>>,
        active: Mutex<Option<String>>,
        fail_retrieve: bool,
    }

    impl TestStorage {
        fn with_tokens(tokens: OAuthTokens) -> Self {
            let mut map = HashMap::new();
            map.insert("alice@example.com".to_string(), tokens);
            Self {
                tokens: Mutex::new(map),
                ..Self::default()
            }
        }

        fn failing_retrieve() -> Self {
            Self {
                fail_retrieve: true,
                ..Self::default()
            }
        }
    }

    #[derive(Clone)]
    struct FakeRefresher {
        refreshed_token: OAuthTokens,
    }

    impl FakeRefresher {
        fn new(refreshed_token: OAuthTokens) -> Self {
            Self { refreshed_token }
        }
    }

    #[async_trait]
    impl RestoreTokenRefresher for FakeRefresher {
        async fn refresh_token(
            &self,
            _user_email: &str,
        ) -> std::result::Result<OAuthTokens, CommandError> {
            Ok(self.refreshed_token.clone())
        }
    }

    #[async_trait]
    impl SecureStorage for TestStorage {
        async fn store_tokens(
            &self,
            user_id: &str,
            tokens: &OAuthTokens,
        ) -> crate::cloud_backup::domain::Result<()> {
            self.tokens
                .lock()
                .expect("storage lock")
                .insert(user_id.to_string(), tokens.clone());
            Ok(())
        }

        async fn retrieve_tokens(
            &self,
            user_id: &str,
        ) -> crate::cloud_backup::domain::Result<Option<OAuthTokens>> {
            if self.fail_retrieve {
                return Err(CloudBackupError::NotImplemented);
            }

            Ok(self
                .tokens
                .lock()
                .expect("storage lock")
                .get(user_id)
                .cloned())
        }

        async fn delete_tokens(&self, _user_id: &str) -> crate::cloud_backup::domain::Result<()> {
            Ok(())
        }

        async fn has_tokens(&self, user_id: &str) -> crate::cloud_backup::domain::Result<bool> {
            Ok(self
                .tokens
                .lock()
                .expect("storage lock")
                .contains_key(user_id))
        }

        async fn set_active_account(
            &self,
            user_id: &str,
        ) -> crate::cloud_backup::domain::Result<()> {
            *self.active.lock().expect("storage lock") = Some(user_id.to_string());
            Ok(())
        }

        async fn active_account(&self) -> crate::cloud_backup::domain::Result<Option<String>> {
            Ok(self.active.lock().expect("storage lock").clone())
        }

        async fn clear_active_account(&self) -> crate::cloud_backup::domain::Result<()> {
            *self.active.lock().expect("storage lock") = None;
            Ok(())
        }
    }

    #[test]
    fn it_should_keep_the_command_signatures() {
        assert_eq!(STORAGE_SERVICE, "com.rusty-shed.oauth.google");
    }

    #[test]
    fn it_should_map_the_not_connected_error() {
        let err = CloudBackupError::NotConnected;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("NOT_CONNECTED"));
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_map_the_invalid_confirmation_error() {
        let err = CloudBackupError::InvalidConfirmation;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::ValidationError { .. } => {}
            _ => panic!("Expected ValidationError"),
        }
    }

    #[test]
    fn it_should_map_the_offline_error() {
        let err = CloudBackupError::OfflineError;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("OFFLINE_ERROR"))
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_map_the_oauth_cancelled_error() {
        let err = CloudBackupError::OAuthCancelled;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("OAUTH_CANCELLED"))
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_map_the_oauth_timeout_error() {
        let err = CloudBackupError::OAuthTimeout;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("OAUTH_TIMEOUT"))
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_map_the_token_expired_error() {
        let err = CloudBackupError::TokenExpired;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("TOKEN_EXPIRED"))
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_map_the_import_in_progress_error() {
        let err = CloudBackupError::ImportInProgress;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("IMPORT_IN_PROGRESS"))
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_map_the_backup_not_found_error() {
        let err = CloudBackupError::BackupNotFound("bkp-123".to_string());
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::NotFound { message: msg, .. } => {
                assert_eq!(msg, "Backup not found: bkp-123")
            }
            _ => panic!("Expected NotFound"),
        }
    }

    #[test]
    fn it_should_map_the_integrity_check_failed_error() {
        let err = CloudBackupError::IntegrityCheckFailed("hash mismatch".to_string());
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("INTEGRITY_ERROR"));
                assert!(msg.contains("hash mismatch"));
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_map_the_not_implemented_error() {
        let err = CloudBackupError::NotImplemented;
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::BusinessRule { message: msg, .. } => {
                assert!(msg.contains("NOT_IMPLEMENTED"))
            }
            _ => panic!("Expected BusinessRule"),
        }
    }

    #[test]
    fn it_should_fall_back_to_an_unknown_error() {
        let err = CloudBackupError::UnexpectedError("boom".to_string());
        let cmd_err = CommandError::from(err);
        match cmd_err {
            CommandError::Unknown { message, .. } => assert!(message.contains("boom")),
            _ => panic!("Expected Unknown"),
        }
    }

    #[test]
    fn it_should_reject_a_wrong_restore_confirmation() {
        let args = restore_args_with_confirmation("WRONG");
        let result = validate_restore_confirmation(&args);
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[tokio::test]
    async fn it_should_reject_a_wrong_confirmation_when_preparing_the_drive_client() {
        let state = AppState::for_test(sqlx::SqlitePool::connect_lazy("sqlite::memory:").unwrap());
        let args = restore_args_with_confirmation("WRONG");

        let result = prepare_restore_drive_client(&state, &args).await;

        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[test]
    fn it_should_reject_a_restore_in_offline_mode() {
        let result = ensure_online_for_restore(false);
        match result {
            Err(CommandError::BusinessRule { message: msg, .. }) => {
                assert!(msg.contains("OFFLINE_ERROR"), "unexpected message: {msg}");
            }
            other => panic!("Expected offline business-rule error, got: {other:?}"),
        }
    }

    #[test]
    fn it_should_reject_a_restore_when_not_connected() {
        let result = resolve_restore_user_email(None);
        match result {
            Err(CommandError::BusinessRule { message: msg, .. }) => {
                assert!(msg.contains("NOT_CONNECTED"), "unexpected message: {msg}");
            }
            other => panic!("Expected not-connected business-rule error, got: {other:?}"),
        }
    }

    #[tokio::test]
    async fn it_should_return_the_cached_token_when_valid() {
        let storage = TestStorage::with_tokens(OAuthTokens::new(
            "access-token".to_string(),
            Some("refresh-token".to_string()),
            chrono::Utc::now().timestamp() + 3600,
            "Bearer".to_string(),
        ));
        let refresher = FakeRefresher::new(OAuthTokens::new(
            "new-access".to_string(),
            Some("new-refresh".to_string()),
            chrono::Utc::now().timestamp() + 3600,
            "Bearer".to_string(),
        ));

        let result = resolve_access_token_with_storage(&storage, &refresher, "alice@example.com")
            .await
            .expect("cached token should be returned");

        assert_eq!(result, "access-token");
    }

    #[tokio::test]
    async fn it_should_refresh_an_expired_token() {
        let storage = TestStorage::with_tokens(OAuthTokens::new(
            "old-access".to_string(),
            Some("old-refresh".to_string()),
            chrono::Utc::now().timestamp() - 10,
            "Bearer".to_string(),
        ));
        let refresher = FakeRefresher::new(OAuthTokens::new(
            "new-access".to_string(),
            Some("new-refresh".to_string()),
            chrono::Utc::now().timestamp() + 3600,
            "Bearer".to_string(),
        ));

        let result = resolve_access_token_with_storage(&storage, &refresher, "alice@example.com")
            .await
            .expect("expired token should refresh");

        assert_eq!(result, "new-access");
    }

    #[tokio::test]
    async fn it_should_return_not_connected_when_tokens_are_missing() {
        let storage = TestStorage::default();
        let refresher = FakeRefresher::new(OAuthTokens::new(
            "new-access".to_string(),
            Some("new-refresh".to_string()),
            chrono::Utc::now().timestamp() + 3600,
            "Bearer".to_string(),
        ));

        let result =
            resolve_access_token_with_storage(&storage, &refresher, "alice@example.com").await;

        assert!(matches!(result, Err(CommandError::BusinessRule { .. })));
    }

    #[tokio::test]
    async fn it_should_map_token_storage_errors() {
        let storage = TestStorage::failing_retrieve();
        let refresher = FakeRefresher::new(OAuthTokens::new(
            "new-access".to_string(),
            Some("new-refresh".to_string()),
            chrono::Utc::now().timestamp() + 3600,
            "Bearer".to_string(),
        ));

        let result =
            resolve_access_token_with_storage(&storage, &refresher, "alice@example.com").await;

        assert!(matches!(result, Err(CommandError::BusinessRule { .. })));
    }
}
