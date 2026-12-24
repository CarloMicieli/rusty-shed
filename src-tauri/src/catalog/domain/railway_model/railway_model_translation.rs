use crate::catalog::domain::railway_model::RailwayModelId;
use crate::core::domain::LocalizedText;
use serde::Serialize;

/// Longest description a railway model can have, in each language.
const MAX_DESCRIPTION_LENGTH: usize = 500;

/// The texts of a railway model in every language, to edit them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RailwayModelTranslations {
    pub railway_model_id: RailwayModelId,
    pub description: LocalizedText,
    pub details: LocalizedText,
}

/// Garde validator: a description is needed in at least one language, whichever it is.
pub fn validate_description(description: &LocalizedText, _: &()) -> garde::Result {
    if description.trimmed().is_empty() {
        return Err(garde::Error::new("description must not be empty"));
    }
    if description
        .values()
        .any(|text| text.chars().count() > MAX_DESCRIPTION_LENGTH)
    {
        return Err(garde::Error::new(format!(
            "description must have at most {MAX_DESCRIPTION_LENGTH} characters"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::Language;

    #[test]
    fn it_should_accept_a_description_in_any_language() {
        let text = LocalizedText::in_language(Language::French, "Locomotive");
        assert!(validate_description(&text, &()).is_ok());
    }

    #[test]
    fn it_should_refuse_blank_and_long_descriptions() {
        let blank = LocalizedText::in_language(Language::English, "  ");
        assert!(validate_description(&blank, &()).is_err());

        let mut long = LocalizedText::in_language(Language::English, "Locomotive");
        long.set(Language::Italian, Some("à".repeat(500)));
        assert!(validate_description(&long, &()).is_ok());
        long.set(Language::Italian, Some("à".repeat(501)));
        assert!(validate_description(&long, &()).is_err());
    }
}
