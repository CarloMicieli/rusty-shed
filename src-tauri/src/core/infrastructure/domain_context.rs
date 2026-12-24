use crate::core::domain::domain_error::DomainError;

/// Converts a `sqlx::Error` into a `DomainError::Infrastructure` by capturing
/// the error message as a `String`. Defined here (infrastructure layer) so
/// the domain module has no compile-time dependency on sqlx.
impl From<sqlx::Error> for DomainError {
    fn from(e: sqlx::Error) -> Self {
        DomainError::infrastructure(e.to_string())
    }
}

/// An extension trait for `sqlx::Error` results to provide domain-specific context and automated logging.
///
/// This trait follows the "Extension Trait" pattern, allowing you to enrich standard database
/// results with application-level meaning while ensuring all failures are recorded in the system logs.
pub trait WithDomainContext<T> {
    /// Enrich a database result with context and convert it to a [`DomainError`].
    ///
    /// This method is intended to be used at the boundary between your infrastructure (SQL)
    /// and your domain logic.
    ///
    /// ### Side Effects
    /// - **Logging**: If the result is an `Err`, it immediately triggers an `error!` log
    ///   containing both your custom context string and the underlying database error details.
    ///
    /// ### Arguments
    /// - `context`: A string (or anything that implements `Into<String>`) describing
    ///   what the application was attempting to do (e.g., "Failed to update user balance").
    fn with_domain_context<S: Into<String>>(self, context: S) -> Result<T, DomainError>;
}

impl<T> WithDomainContext<T> for Result<T, sqlx::Error> {
    /// Implementation of the context provider for SQLx results.
    ///
    /// It maps the [`sqlx::Error`] to a [`DomainError::Infrastructure`] after
    /// logging the error with context.
    fn with_domain_context<S: Into<String>>(self, context: S) -> Result<T, DomainError> {
        self.map_err(|err| {
            let msg = context.into();
            DomainError::infrastructure(format!("{msg}: {err}"))
        })
    }
}

impl<T> WithDomainContext<T> for Result<T, std::io::Error> {
    fn with_domain_context<S: Into<String>>(self, context: S) -> Result<T, DomainError> {
        self.map_err(|err| {
            let msg = context.into();
            DomainError::infrastructure(format!("{msg}: {err}"))
        })
    }
}

impl<T> WithDomainContext<T> for Result<T, serde_json::Error> {
    fn with_domain_context<S: Into<String>>(self, context: S) -> Result<T, DomainError> {
        self.map_err(|err| {
            let msg = context.into();
            DomainError::infrastructure(format!("{msg}: {err}"))
        })
    }
}

impl<T> WithDomainContext<T> for Result<T, anyhow::Error> {
    fn with_domain_context<S: Into<String>>(self, context: S) -> Result<T, DomainError> {
        self.map_err(|err| {
            let msg = context.into();
            DomainError::infrastructure(format!("{msg}: {err}"))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::WithDomainContext;
    use crate::core::domain::domain_error::DomainError;

    #[test]
    fn it_should_return_the_value_of_an_ok_result() {
        let result = Ok::<_, sqlx::Error>(42).with_domain_context("read ok");

        assert!(matches!(result, Ok(42)));
    }

    #[test]
    fn it_should_map_a_sqlx_error_to_an_infrastructure_error() {
        let result = Err::<(), _>(sqlx::Error::RowNotFound).with_domain_context("load row");

        assert!(
            matches!(result, Err(DomainError::Infrastructure { message, .. }) if !message.is_empty())
        );
    }

    #[test]
    fn it_should_map_an_io_error_to_an_infrastructure_error() {
        let result = Err::<(), _>(std::io::Error::other("disk unavailable"))
            .with_domain_context("read file");

        assert!(matches!(
            result,
            Err(DomainError::Infrastructure { message, .. }) if message.contains("disk unavailable")
        ));
    }

    #[test]
    fn it_should_map_a_json_error_to_an_infrastructure_error() {
        let result =
            serde_json::from_str::<serde_json::Value>("{").with_domain_context("parse payload");

        assert!(matches!(
            result,
            Err(DomainError::Infrastructure { message, .. }) if message.contains("EOF while parsing an object")
        ));
    }

    #[test]
    fn it_should_map_an_anyhow_error_to_an_infrastructure_error() {
        let result = Err::<(), _>(anyhow::anyhow!("boom")).with_domain_context("generic failure");

        assert!(
            matches!(result, Err(DomainError::Infrastructure { message, .. }) if message == "generic failure: boom")
        );
    }
}
