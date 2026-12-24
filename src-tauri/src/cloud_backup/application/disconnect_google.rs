use crate::cloud_backup::application::ports::GoogleOAuthPort;
use crate::cloud_backup::domain::CloudBackupError;
use std::sync::Arc;

type Result<T> = std::result::Result<T, CloudBackupError>;

/// Disconnect Google account and revoke tokens
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn disconnect_google<P: GoogleOAuthPort>(oauth_port: Arc<P>) -> Result<()> {
    // Clear OAuth tokens
    oauth_port.clear_tokens().await?;

    tracing::info!("Google account disconnected");

    Ok(())
}

#[cfg(test)]
mod tests {
    // Tests would require mocking OAuth port
    #[test]
    fn it_should_disconnect_google_placeholder() {
        // Placeholder for future integration tests
    }
}
