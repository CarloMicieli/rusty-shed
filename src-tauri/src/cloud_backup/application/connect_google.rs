use crate::cloud_backup::application::ports::{GoogleOAuthPort, OAuthAuthorizationFlowPort};
use crate::cloud_backup::domain::{CloudBackupError, ConnectionStatusResponse};
use std::sync::Arc;

type Result<T> = std::result::Result<T, CloudBackupError>;

/// Connect Google account via OAuth PKCE flow.
///
/// The application layer delegates browser/callback transport concerns to
/// `OAuthAuthorizationFlowPort`, keeping use-case logic framework-agnostic.
#[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn connect_google<P: GoogleOAuthPort + 'static, F: OAuthAuthorizationFlowPort>(
    oauth_port: Arc<P>,
    oauth_flow_port: Arc<F>,
) -> Result<ConnectionStatusResponse> {
    let oauth_port: Arc<dyn GoogleOAuthPort> = oauth_port;
    let connection = oauth_flow_port.complete_connection(oauth_port).await?;

    Ok(ConnectionStatusResponse {
        is_connected: true,
        email: Some(connection.email.clone()),
        connected_at: Some(connection.connected_at.to_rfc3339()),
        last_sync_at: None,
    })
}
