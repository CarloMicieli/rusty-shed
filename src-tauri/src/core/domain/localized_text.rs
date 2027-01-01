use crate::core::domain::Language;
use serde::{Deserialize, Serialize};

/// A short text that may be available in every language of the application.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(default)]
pub struct LocalizedText {
    pub en: Option<String>,
    pub it: Option<String>,
    pub de: Option<String>,
    pub fr: Option<String>,
}

impl LocalizedText {
    /// A text known only in the given language.
    pub fn in_language(language: Language, text: impl Into<String>) -> Self {
        let mut value = Self::default();
        value.set(language, Some(text.into()));
        value
    }

    pub fn get(&self, language: Language) -> Option<&str> {
        match language {
            Language::English => self.en.as_deref(),
            Language::Italian => self.it.as_deref(),
            Language::German => self.de.as_deref(),
            Language::French => self.fr.as_deref(),
        }
    }

    pub fn set(&mut self, language: Language, text: Option<String>) {
        *match language {
            Language::English => &mut self.en,
            Language::Italian => &mut self.it,
            Language::German => &mut self.de,
            Language::French => &mut self.fr,
        } = text;
    }

    /// The text in the given language, or else in English, or else in any other one.
    ///
    /// The view `rolling_stock_details` applies the same rule.
    pub fn resolve(&self, language: Language) -> Option<&str> {
        self.get(self.resolved_language(language)?)
    }

    /// The language that [`Self::resolve`] takes the text from.
    pub fn resolved_language(&self, language: Language) -> Option<Language> {
        [
            language,
            Language::English,
            Language::German,
            Language::French,
            Language::Italian,
        ]
        .into_iter()
        .find(|language| self.get(*language).is_some())
    }

    /// The available texts, whatever the language.
    pub fn values(&self) -> impl Iterator<Item = &str> {
        Language::ALL
            .into_iter()
            .filter_map(|language| self.get(language))
    }

    pub fn is_empty(&self) -> bool {
        self.values().next().is_none()
    }

    /// The same texts without surrounding spaces, and without the blank ones.
    pub fn trimmed(&self) -> Self {
        let mut value = Self::default();
        for language in Language::ALL {
            let text = self.get(language).map(str::trim);
            value.set(
                language,
                text.filter(|text| !text.is_empty()).map(str::to_string),
            );
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_fall_back_to_english_and_then_to_any_language() {
        let mut text = LocalizedText::in_language(Language::Italian, "Castano");
        assert_eq!(text.resolve(Language::Italian), Some("Castano"));
        assert_eq!(text.resolve(Language::French), Some("Castano"));
        assert_eq!(
            text.resolved_language(Language::French),
            Some(Language::Italian)
        );

        text.set(Language::English, Some("Brown".to_string()));
        assert_eq!(text.resolve(Language::French), Some("Brown"));
        assert_eq!(LocalizedText::default().resolve(Language::French), None);
    }

    #[test]
    fn it_should_drop_blank_texts_when_trimming() {
        let text = LocalizedText {
            en: Some("  Red ".to_string()),
            it: Some("  ".to_string()),
            ..Default::default()
        };
        assert_eq!(
            text.trimmed(),
            LocalizedText::in_language(Language::English, "Red")
        );
        assert!(
            LocalizedText::in_language(Language::German, " ")
                .trimmed()
                .is_empty()
        );
    }
}
