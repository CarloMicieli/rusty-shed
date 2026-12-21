use serde::Serialize;

/// Reasons why a model could not be retrieved from the online catalogue.
///
/// It is sent to the frontend, which has a message for each of them.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CatalogueLookupError {
    /// The manufacturer or the product code cannot be looked up.
    #[error("invalid catalogue lookup: {message}")]
    InvalidInput { message: String },

    /// The catalogue has no such model.
    #[error("model not found in the catalogue")]
    NotFound,

    /// The catalogue could not be contacted, or it failed to answer.
    #[error("catalogue unreachable: {message}")]
    Unreachable { message: String },

    /// The answer is not a valid model, or not the one asked for.
    #[error("invalid catalogue response: {message}")]
    InvalidResponse { message: String },

    /// The model refers to a railway company the application does not have.
    #[error("unknown railway company: {name}")]
    UnknownRailwayCompany { name: String },

    /// The application failed on its own side.
    #[error("catalogue lookup failed: {message}")]
    Internal { message: String },
}

impl CatalogueLookupError {
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self::InvalidInput {
            message: message.into(),
        }
    }

    pub fn unreachable(message: impl Into<String>) -> Self {
        Self::Unreachable {
            message: message.into(),
        }
    }

    pub fn invalid_response(message: impl Into<String>) -> Self {
        Self::InvalidResponse {
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }
}
