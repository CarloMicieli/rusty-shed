use crate::cloud_backup::application::ports::GoogleOAuthPort;
use crate::cloud_backup::domain::{CloudBackupError, ConnectionStatusResponse};
use std::sync::Arc;

type Result<T> = std::result::Result<T, CloudBackupError>;

/// Get current Google connection status
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_connection_status<P: GoogleOAuthPort>(
    oauth_port: Arc<P>,
    user_email: Option<String>,
) -> Result<ConnectionStatusResponse> {
    if let Some(email) = user_email {
        // Check if tokens exist and are valid
        let has_valid = oauth_port.has_valid_tokens().await?;

        if has_valid {
            // TODO: Get last sync timestamp from settings/database
            return Ok(ConnectionStatusResponse {
                is_connected: true,
                email: Some(email),
                connected_at: None, // TODO: Retrieve from storage
                last_sync_at: None, // TODO: Retrieve from settings
            });
        }
    }

    Ok(ConnectionStatusResponse {
        is_connected: false,
        email: None,
        connected_at: None,
        last_sync_at: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::sync::Arc;

    struct MockOAuthPort {
        has_valid: bool,
    }

    #[async_trait]
    impl crate::cloud_backup::application::ports::GoogleOAuthPort for MockOAuthPort {
        fn start_oauth_flow(&self, _redirect_uri: &str) -> Result<(String, String, String)> {
            Err(CloudBackupError::NotImplemented)
        }

        async fn complete_oauth_flow(
            &self,
            _auth_code: String,
            _pkce_verifier: String,
            _redirect_uri: &str,
        ) -> Result<crate::cloud_backup::domain::GoogleConnection> {
            Err(CloudBackupError::NotImplemented)
        }

        async fn store_tokens(
            &self,
            _tokens: &crate::cloud_backup::infrastructure::OAuthTokens,
        ) -> Result<()> {
            Ok(())
        }

        async fn retrieve_tokens(
            &self,
        ) -> Result<Option<crate::cloud_backup::infrastructure::OAuthTokens>> {
            Ok(None)
        }

        async fn clear_tokens(&self) -> Result<()> {
            Ok(())
        }

        async fn has_valid_tokens(&self) -> Result<bool> {
            Ok(self.has_valid)
        }

        async fn refresh_token(
            &self,
            _refresh_token: &str,
        ) -> Result<crate::cloud_backup::infrastructure::OAuthTokens> {
            Err(CloudBackupError::NotImplemented)
        }

        fn get_stored_email(&self) -> Result<Option<String>> {
            Ok(None)
        }
    }

    #[tokio::test]
    async fn test_not_connected_status() {
        let port = Arc::new(MockOAuthPort { has_valid: false });
        let status = get_connection_status(port, None).await.unwrap();

        assert!(!status.is_connected);
        assert!(status.email.is_none());
    }

    #[tokio::test]
    async fn test_connected_status() {
        let port = Arc::new(MockOAuthPort { has_valid: true });
        let status = get_connection_status(port, Some("user@example.com".to_string()))
            .await
            .unwrap();

        assert!(status.is_connected);
        assert_eq!(status.email, Some("user@example.com".to_string()));
    }
}
