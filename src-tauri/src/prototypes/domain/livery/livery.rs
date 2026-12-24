use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::Identifier;
use crate::core::domain::{Language, LocalizedText};
use crate::prototypes::domain::livery::LiveryId;
use crate::prototypes::domain::prototype::comparable;
use serde::Serialize;

/// The colours of a railway company, shared by all the rolling stocks that wear them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Livery {
    pub id: LiveryId,
    pub railway_company_id: RailwayCompanyId,
    /// Language neutral identification within the company, e.g. `castano-isabella`.
    pub code: String,
    /// `false` for the liveries the application comes with.
    pub is_custom: bool,
    /// The name, in at least one language.
    pub name: LocalizedText,
}

impl Livery {
    /// Creates a livery of the user, with a code that comes from its name.
    pub fn create(
        railway_company_id: RailwayCompanyId,
        name: LocalizedText,
    ) -> Result<Self, DomainError> {
        let name = Self::validate_name(name)?;
        let code = slug::slugify(name.resolve(Language::Italian).unwrap_or_default());
        if code.is_empty() {
            return Err(DomainError::validation("the livery name has no letters"));
        }
        let id = LiveryId::new_from_parts(&[&format!("{} {code}", railway_company_id.slug())]);

        Ok(Self {
            id,
            railway_company_id,
            code,
            is_custom: true,
            name,
        })
    }

    pub fn rename(&mut self, name: LocalizedText) -> Result<(), DomainError> {
        self.name = Self::validate_name(name)?;
        Ok(())
    }

    /// Whether the text is the name of this livery in any language, however it is spelled.
    pub fn is_called(&self, text: &str) -> bool {
        let text = comparable(text);
        !text.is_empty()
            && (comparable(&self.code) == text
                || self.name.values().any(|name| comparable(name) == text))
    }

    fn validate_name(name: LocalizedText) -> Result<LocalizedText, DomainError> {
        let name = name.trimmed();
        if name.is_empty() {
            return Err(DomainError::validation("the livery needs a name"));
        }
        Ok(name)
    }
}

/// A livery as shown in the pickers and in the management page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct LiveryView {
    pub id: LiveryId,
    pub railway_company_id: RailwayCompanyId,
    pub railway_company_name: String,
    /// The name in the language asked for, or else in another one.
    pub name: String,
    pub is_custom: bool,
    /// The name in every language, to edit it.
    pub names: LocalizedText,
    /// Number of rolling stocks with this livery.
    pub usage_count: i64,
}

impl LiveryView {
    pub fn new(
        livery: Livery,
        railway_company_name: String,
        usage_count: i64,
        language: Language,
    ) -> Self {
        Self {
            name: livery
                .name
                .resolve(language)
                .unwrap_or(&livery.code)
                .to_string(),
            id: livery.id,
            railway_company_id: livery.railway_company_id,
            railway_company_name,
            is_custom: livery.is_custom,
            names: livery.name,
            usage_count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn livery(name: &str) -> Result<Livery, DomainError> {
        Livery::create(
            RailwayCompanyId::new_from_parts(&["fs"]),
            LocalizedText::in_language(Language::Italian, name),
        )
    }

    #[test]
    fn it_should_derive_code_and_identifier_from_the_name() {
        let livery = livery(" Castano / Isabella ").expect("valid");
        assert_eq!(livery.code, "castano-isabella");
        assert_eq!(livery.id.as_ref(), "trn:livery:fs-castano-isabella");
        assert!(livery.is_custom);
    }

    #[test]
    fn it_should_require_a_livery_name() {
        assert!(livery("  ").is_err());
        assert!(livery("/").is_err());
    }

    #[test]
    fn it_should_ignore_spelling_differences() {
        let livery = livery("Castano / Isabella").expect("valid");
        for text in ["castano/isabella", "castano isabella", "CASTANO-ISABELLA"] {
            assert!(livery.is_called(text), "{text}");
        }
        assert!(!livery.is_called("castano"));
        assert!(!livery.is_called(""));
    }
}
