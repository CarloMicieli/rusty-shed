# ADR 4 Violations Fix Plan: Cloud Backup Module

**Status:** Completed (historical plan)  
**Violations to Fix:** 6 files (Cloud Backup scope from PR #145)  
**Strategy:** Dependency Injection via Port Traits

> This document is retained as a historical implementation plan for PR #145.
> Follow-up work completed the remaining Cloud Backup boundary cleanup and
> architecture guardrails; current source-of-truth enforcement is in
> [`src-tauri/tests/architecture/`](../src-tauri/tests/architecture/).

## 1. Executive Summary

The cloud_backup module violates ADR 4 (Clean Architecture) by having the application layer directly instantiate and use:

- Concrete infrastructure types (GoogleDriveClient, OAuthService, concrete SecureStorage impls)
- Tauri framework types (AppHandle, Emitter) for event emission

**Solution:** Define port traits in the application layer and inject concrete implementations from the interface layer.

---

## 2. Violations Analysis

### Violation 1: `connect_google.rs`

**Violations:**

- Direct use of `tauri::AppHandle` (framework dependency)
- Calls `tauri_plugin_oauth::start()` directly
- Calls `tauri_plugin_opener::open_url()` directly
- Uses `Arc<OAuthService>` (concrete infrastructure type)

**Required Ports:**

- `GoogleAuthPort` - OAuth flow operations
- `NotificationPort` - For emitting restore-complete events (extend to general events)

**Files to change:**

- Application: `connect_google.rs`
- Interface: `commands.rs` (inject ports)

---

### Violation 2: `disconnect_google.rs`

**Violations:**

- Uses `Arc<OAuthService>` directly (concrete infrastructure)

**Required Ports:**

- `GoogleAuthPort` - Already needed for violation 1

**Files to change:**

- Application: `disconnect_google.rs`
- Interface: `commands.rs` (inject GoogleAuthPort)

---

### Violation 3: `get_connection_status.rs`

**Status:** COMPLIANT ✓

- Already uses `Arc<dyn SecureStorage>` (trait-based)
- No Tauri dependencies

**Files to change:** None

---

### Violation 4: `list_backups.rs`

**Violations:**

- Takes `&OAuthService` directly (concrete infrastructure)
- Takes `&dyn SecureStorage` (OK, it's a trait)
- Creates `GoogleDriveClient` directly
- Takes `user_email: &str` as parameter

**Required Ports:**

- `BackupStoragePort` - For Google Drive operations (abstracts GoogleDriveClient)
- Possibly `BackupStatusPort` - For retrieving stored tokens (or delegate to NotificationPort)

**Files to change:**

- Application: `list_backups.rs` (use trait-based ports)
- Interface: `commands.rs` (inject BackupStoragePort)

---

### Violation 5: `restore_backup.rs`

**Violations:**

- Takes `Arc<dyn DriveClient>` - OK, it's a trait ✓
- Takes `app: AppHandle` and uses `Emitter` to emit events (framework dependency)
- Uses `is_online()` - should be injected as a port

**Required Ports:**

- `NotificationPort` - For emitting events
- `ConnectivityPort` - For checking online status (or inline in use case)

**Files to change:**

- Application: `restore_backup.rs` (inject NotificationPort)
- Interface: `commands.rs` (inject NotificationPort)

---

### Violation 6: `sync_backup.rs`

**Violations:**

- Takes `app: AppHandle` and uses `Emitter` to emit events (framework dependency)
- Uses `is_online()` - should be injected
- Note: `crate::data_management::interface::is_import_in_progress` - documented exception (frozen)

**Required Ports:**

- `NotificationPort` - For progress events
- `ConnectivityPort` - For online check

**Files to change:**

- Application: `sync_backup.rs` (inject ports)
- Interface: `commands.rs` (inject ports)

---

## 3. Port Trait Definitions

### 3.1 GoogleAuthPort

**Purpose:** Encapsulate all OAuth-related operations  
**Location:** `application/ports.rs` (new file)

```rust
#[async_trait]
pub trait GoogleAuthPort: Send + Sync {
    /// Start OAuth flow and return (auth_url, pkce_verifier, csrf_token)
    async fn start_oauth_flow(
        &self,
        redirect_uri: &str
    ) -> Result<(String, String, String)>;

    /// Complete OAuth flow and exchange code for tokens
    async fn complete_oauth_flow(
        &self,
        auth_code: String,
        pkce_verifier: String,
        redirect_uri: &str,
    ) -> Result<OAuthConnection>;

    /// Revoke refresh token for a user
    async fn revoke_token(&self, user_email: &str) -> Result<()>;

    /// Refresh access token
    async fn refresh_token(&self, user_email: &str) -> Result<OAuthTokens>;
}
```

### 3.2 NotificationPort

**Purpose:** Abstract Tauri event emission and browser operations  
**Location:** `application/ports.rs`

```rust
#[async_trait]
pub trait NotificationPort: Send + Sync {
    /// Emit a named event with payload
    fn emit_event(&self, event: &str, payload: serde_json::Value) -> Result<()>;

    /// Open a URL in the system browser
    async fn open_url(&self, url: &str) -> Result<()>;
}
```

### 3.3 BackupStoragePort

**Purpose:** Abstract Google Drive backup storage operations  
**Location:** `application/ports.rs`

```rust
#[async_trait]
pub trait BackupStoragePort: Send + Sync {
    /// Get access token (may refresh if expired)
    async fn get_access_token(&self, user_email: &str) -> Result<String>;

    /// Get or create backup folder
    async fn get_or_create_backup_folder(&self) -> Result<String>;

    /// Upload backup file
    async fn upload_file(
        &self,
        folder_id: &str,
        file_name: &str,
        file_data: Vec<u8>,
        metadata: serde_json::Value,
    ) -> Result<UploadedFile>;

    /// Download backup file
    async fn download_file(&self, file_id: &str) -> Result<Vec<u8>>;

    /// List backups
    async fn list_files(&self, folder_id: &str) -> Result<Vec<DriveFile>>;

    /// Delete backup
    async fn delete_file(&self, file_id: &str) -> Result<()>;
}
```

### 3.4 ConnectivityPort

**Purpose:** Abstract connectivity checks  
**Location:** `application/ports.rs`

```rust
#[async_trait]
pub trait ConnectivityPort: Send + Sync {
    /// Check if device is online
    async fn is_online(&self) -> bool;
}
```

---

## 4. Refactoring Strategy by File

### File: `application/ports.rs` (NEW)

**Action:** Create
**Content:** All 4 port trait definitions above

---

### File: `infrastructure/oauth_port_impl.rs` (NEW)

**Action:** Create  
**Content:**

- `GoogleAuthPortImpl` - wraps `OAuthService`
- Implements `GoogleAuthPort`

---

### File: `infrastructure/notification_port_impl.rs` (NEW)

**Action:** Create
**Content:**

- `TauriNotificationPort` - wraps `AppHandle` + browser operations
- Implements `NotificationPort`

---

### File: `infrastructure/backup_storage_port_impl.rs` (NEW)

**Action:** Create
**Content:**

- `GoogleDriveStoragePort` - wraps `GoogleDriveClient` + `OAuthService` + `SecureStorage`
- Implements `BackupStoragePort`

---

### File: `infrastructure/connectivity_port_impl.rs` (NEW)

**Action:** Create
**Content:**

- `SystemConnectivityPort` - wraps `is_online()` check
- Implements `ConnectivityPort`

---

### File: `infrastructure/mod.rs`

**Action:** Modify
**Content:** Export all new port implementations

---

### File: `application/connect_google.rs`

**Changes:**

1. Change signature from:
   ```rust
   pub async fn connect_google(
       app: AppHandle,
       oauth_service: Arc<OAuthService>,
   ) -> Result<ConnectionStatusResponse>
   ```
   To:
   ```rust
   pub async fn connect_google(
       auth_port: Arc<dyn GoogleAuthPort>,
       notification_port: Arc<dyn NotificationPort>,
   ) -> Result<ConnectionStatusResponse>
   ```
2. Remove all Tauri and framework dependencies
3. Update business logic to use port methods

**Tests:** Update to inject mock ports

---

### File: `application/disconnect_google.rs`

**Changes:**

1. Change signature from:
   ```rust
   pub async fn disconnect_google(
       user_email: String,
       oauth_service: Arc<OAuthService>
   ) -> Result<()>
   ```
   To:
   ```rust
   pub async fn disconnect_google(
       user_email: String,
       auth_port: Arc<dyn GoogleAuthPort>,
   ) -> Result<()>
   ```
2. Remove infrastructure dependencies

---

### File: `application/list_backups.rs`

**Changes:**

1. Change signature from:
   ```rust
   pub async fn list_backups(
       _args: ListBackupsArgs,
       oauth_service: &OAuthService,
       storage: &dyn SecureStorage,
       user_email: &str,
   ) -> Result<BackupListResponse>
   ```
   To:
   ```rust
   pub async fn list_backups(
       _args: ListBackupsArgs,
       storage_port: Arc<dyn BackupStoragePort>,
       user_email: String,
   ) -> Result<BackupListResponse>
   ```
2. Remove GoogleDriveClient instantiation
3. Use storage_port methods

---

### File: `application/restore_backup.rs`

**Changes:**

1. Change signature from:
   ```rust
   pub async fn restore_backup(
       args: RestoreBackupArgs,
       db_path: &Path,
       drive_client: Arc<dyn DriveClient + Send + Sync>,
       app: AppHandle,
   ) -> Result<()>
   ```
   To:
   ```rust
   pub async fn restore_backup(
       args: RestoreBackupArgs,
       db_path: &Path,
       drive_client: Arc<dyn DriveClient + Send + Sync>,
       notification_port: Arc<dyn NotificationPort>,
       connectivity_port: Arc<dyn ConnectivityPort>,
   ) -> Result<()>
   ```
2. Update `is_online()` call to use `connectivity_port`
3. Update event emission to use `notification_port`

---

### File: `application/sync_backup.rs`

**Changes:**

1. Add parameters:
   - `notification_port: Arc<dyn NotificationPort>`
   - `connectivity_port: Arc<dyn ConnectivityPort>`
2. Update `is_online()` calls
3. Update event emission via port

---

### File: `commands.rs` (Interface Layer)

**Changes:**

1. For each command handler:
   - Create all required port implementations
   - Inject into use case functions
2. Example for `cloud_backup_connect_google`:
   ```rust
   let storage = create_platform_storage(STORAGE_SERVICE.to_string());
   let auth_port = Arc::new(GoogleAuthPortImpl::new(
       GOOGLE_CLIENT_ID.to_string(),
       storage
   ));
   let notification_port = Arc::new(TauriNotificationPort::new(app));

   application::connect_google(auth_port, notification_port)
       .await
       .map_err(CommandError::from)?
   ```

---

## 5. Implementation Order

**Recommended order:** Smallest to largest changes, with dependencies first

1. ✅ Create `application/ports.rs` - Define all port traits
2. Create `infrastructure/connectivity_port_impl.rs` - Simple, no dependencies
3. Create `infrastructure/oauth_port_impl.rs` - Wraps OAuthService
4. Create `infrastructure/notification_port_impl.rs` - Wraps AppHandle
5. Create `infrastructure/backup_storage_port_impl.rs` - Complex, depends on others
6. Refactor `disconnect_google.rs` - Smallest use case
7. Refactor `connect_google.rs` - Medium, most complex OAuth flow
8. Refactor `get_connection_status.rs` - Already compliant, no-op
9. Refactor `list_backups.rs` - Requires BackupStoragePort
10. Refactor `restore_backup.rs` - Requires NotificationPort + ConnectivityPort
11. Refactor `sync_backup.rs` - Requires NotificationPort + ConnectivityPort
12. Update `commands.rs` - Wire all dependencies
13. Update `infrastructure/mod.rs` - Export new types
14. Run tests and verification

---

## 6. Verification Checklist (final status)

- [x] No imports of `crate::cloud_backup::infrastructure` in application layer
- [x] No imports of `external::tauri`/`external::tauri_plugin_*` in application layer
- [x] All 6 violations resolved
- [x] Ports defined in application layer
- [x] Port implementations in infrastructure layer
- [x] Commands wire dependencies (interface layer)
- [x] Cloud Backup use cases covered by unit/integration checks
- [x] No clippy warnings in backend verification
- [x] Code formatted with `cargo fmt`
- [x] Architecture tests validate no outward-dependency debt

---

## 7. Notes

- **Frozen Exception:** `crate::data_management::interface::is_import_in_progress` in `sync_backup.rs` is a documented exception
- **Trait Objects:** Use `Arc<dyn Trait>` for shared ownership and dependency injection
- **Testing:** Ports make it easy to test with mock implementations
- **Backward Compatibility:** Infrastructure types remain exports for backward compatibility

---
