//! Where the user knows a train from.

use crate::core::domain::domain_error::DomainError;
use garde::Validate;
use serde::{Deserialize, Serialize};
use url::Url;

/// A book, a page on the web or a timetable that tells about the train.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow, specta::Type)]
pub struct FormationSource {
    pub id: String,
    #[sqlx(flatten)]
    #[serde(flatten)]
    pub content: SourceContent,
}

/// What the user writes about a source.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, sqlx::FromRow, specta::Type, Validate,
)]
pub struct SourceContent {
    #[garde(length(chars, min = 1, max = 200))]
    pub title: String,
    #[garde(inner(length(chars, max = 2000)))]
    pub link: Option<String>,
    #[garde(inner(length(chars, max = 500)))]
    pub note: Option<String>,
}

impl SourceContent {
    /// The same content without the spaces around its texts, and without the empty ones.
    ///
    /// # Errors
    /// Returns [`DomainError::Validation`] when the title is empty, or when the link is not one
    /// that a browser can open.
    pub fn checked(self) -> Result<Self, DomainError> {
        let trim = |text: Option<String>| {
            text.map(|text| text.trim().to_string())
                .filter(|text| !text.is_empty())
        };
        let content = Self {
            title: self.title.trim().to_string(),
            link: trim(self.link),
            note: trim(self.note),
        };
        if content.title.is_empty() {
            return Err(DomainError::validation("title must not be empty"));
        }
        if let Some(link) = &content.link {
            web_address(link)?;
        }
        Ok(content)
    }
}

/// The address of a page on the web. Other links could start a program or open a file.
///
/// # Errors
/// Returns [`DomainError::Validation`] when it doesn't start with `http://` or `https://`.
pub fn web_address(link: &str) -> Result<Url, DomainError> {
    let is_web = ["http://", "https://"].iter().any(|scheme| {
        link.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    });
    Url::parse(link)
        .ok()
        .filter(|_| is_web)
        .ok_or_else(|| DomainError::validation("link must be a web address"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn content(title: &str, link: Option<&str>) -> SourceContent {
        SourceContent {
            title: title.into(),
            link: link.map(Into::into),
            note: Some("  ".into()),
        }
    }

    #[test]
    fn it_should_trim_a_source() {
        let source = content(" Book ", Some(" https://example.org/a ")).checked();
        assert_eq!(
            source.expect("valid"),
            SourceContent {
                note: None,
                ..content("Book", Some("https://example.org/a"))
            }
        );
        let without_link = content("Book", Some("  ")).checked().expect("valid");
        assert_eq!(without_link.link, None);
    }

    #[test]
    fn it_should_refuse_a_source_without_a_title() {
        assert!(content("  ", None).checked().is_err());
    }

    #[test]
    fn it_should_accept_only_addresses_of_the_web() {
        for link in ["http://example.org", "HTTPS://example.org/è?a=1#b"] {
            assert!(web_address(link).is_ok(), "{link}");
        }
        for link in [
            "example.org",
            "ftp://example.org",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "http:example.org",
            "https://",
            "è",
        ] {
            assert!(web_address(link).is_err(), "{link}");
        }
    }
}
