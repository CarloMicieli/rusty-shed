use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;

/// Application display language
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[serde(rename = "en")]
    #[default]
    English,
    #[serde(rename = "it")]
    Italian,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "fr")]
    French,
}

impl Language {
    /// Every language the application is translated into.
    pub const ALL: [Self; 4] = [Self::English, Self::Italian, Self::German, Self::French];
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Language::English => write!(f, "en"),
            Language::Italian => write!(f, "it"),
            Language::German => write!(f, "de"),
            Language::French => write!(f, "fr"),
        }
    }
}

impl TryFrom<&str> for Language {
    type Error = String;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "en" => Ok(Language::English),
            "it" => Ok(Language::Italian),
            "de" => Ok(Language::German),
            "fr" => Ok(Language::French),
            other => Err(format!("unknown language code: {other}")),
        }
    }
}

impl std::str::FromStr for Language {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_have_a_default_language() {
        assert_eq!(Language::default(), Language::English);
    }

    #[test]
    fn it_should_parse_a_valid_language() {
        assert_eq!(Language::try_from("en").unwrap(), Language::English);
        assert_eq!(Language::try_from("it").unwrap(), Language::Italian);
        assert_eq!(Language::try_from("de").unwrap(), Language::German);
        assert_eq!(Language::try_from("fr").unwrap(), Language::French);
    }

    #[test]
    fn it_should_reject_an_invalid_language() {
        let result = Language::try_from("es");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown language code"));
    }

    #[test]
    fn it_should_serialize_a_language() {
        let lang = Language::English;
        let json = serde_json::to_string(&lang).unwrap();
        assert_eq!(json, "\"en\"");

        let lang = Language::Italian;
        let json = serde_json::to_string(&lang).unwrap();
        assert_eq!(json, "\"it\"");

        let lang = Language::German;
        let json = serde_json::to_string(&lang).unwrap();
        assert_eq!(json, "\"de\"");

        let lang = Language::French;
        let json = serde_json::to_string(&lang).unwrap();
        assert_eq!(json, "\"fr\"");
    }

    #[test]
    fn it_should_deserialize_a_language() {
        let lang: Language = serde_json::from_str("\"en\"").unwrap();
        assert_eq!(lang, Language::English);

        let lang: Language = serde_json::from_str("\"it\"").unwrap();
        assert_eq!(lang, Language::Italian);

        let lang: Language = serde_json::from_str("\"de\"").unwrap();
        assert_eq!(lang, Language::German);

        let lang: Language = serde_json::from_str("\"fr\"").unwrap();
        assert_eq!(lang, Language::French);
    }
}
