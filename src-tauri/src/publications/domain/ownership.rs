use super::optional;
use crate::core::domain::domain_error::DomainError;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Whether the user has a publication or is looking for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PublicationStatus {
    Owned,
    /// On the want list.
    Wanted,
}

impl PublicationStatus {
    pub fn as_code(&self) -> &'static str {
        match self {
            Self::Owned => "OWNED",
            Self::Wanted => "WANTED",
        }
    }
}

impl TryFrom<&str> for PublicationStatus {
    type Error = DomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "OWNED" => Ok(Self::Owned),
            "WANTED" => Ok(Self::Wanted),
            _ => Err(DomainError::validation_general(format!(
                "Unknown publication status '{value}'"
            ))),
        }
    }
}

impl std::str::FromStr for PublicationStatus {
    type Err = DomainError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value)
    }
}

/// What the user has to do with a publication, apart from its metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Ownership {
    pub status: PublicationStatus,
    /// Only for owned publications.
    pub acquired_at: Option<NaiveDate>,
    pub notes: Option<String>,
}

impl Ownership {
    pub fn validated(self) -> Result<Self, DomainError> {
        if self.status == PublicationStatus::Wanted && self.acquired_at.is_some() {
            return Err(DomainError::validation_general(
                "Only owned publications have an acquisition date",
            ));
        }
        Ok(Self {
            notes: optional(self.notes),
            ..self
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_only_date_owned_publications() {
        let ownership = |status| Ownership {
            status,
            acquired_at: NaiveDate::from_ymd_opt(2025, 1, 10),
            notes: Some("  ".to_string()),
        };
        let owned = ownership(PublicationStatus::Owned).validated().unwrap();
        assert_eq!(owned.notes, None);
        assert!(ownership(PublicationStatus::Wanted).validated().is_err());
    }
}
