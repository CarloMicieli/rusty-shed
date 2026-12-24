use crate::core::domain::domain_error::DomainError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// The ISO 639-1 codes.
const CODES: &str = "aa ab ae af ak am an ar as av ay az ba be bg bi bm bn bo br bs ca ce ch co \
    cr cs cu cv cy da de dv dz ee el en eo es et eu fa ff fi fj fo fr fy ga gd gl gn gu gv ha he \
    hi ho hr ht hu hy hz ia id ie ig ii ik io is it iu ja jv ka kg ki kj kk kl km kn ko kr ks ku \
    kv kw ky la lb lg li ln lo lt lu lv mg mh mi mk ml mn mr ms mt my na nb nd ne ng nl nn no nr \
    nv ny oc oj om or os pa pi pl ps pt qu rm rn ro ru rw sa sc sd se sg si sk sl sm sn so sq sr \
    ss st su sv sw ta te tg th ti tk tl tn to tr ts tt tw ty ug uk ur uz ve vi vo wa wo xh yi yo \
    za zh zu";

/// The language a publication is written in, as an ISO 639-1 code.
///
/// Unlike [`Language`](crate::core::domain::Language), it is not limited to
/// the languages of the application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type, sqlx::Type)]
#[serde(transparent)]
#[specta(transparent)]
#[sqlx(transparent)]
pub struct PublicationLanguage(String);

impl PublicationLanguage {
    pub fn parse(code: &str) -> Result<Self, DomainError> {
        let code = code.trim().to_ascii_lowercase();
        if !CODES.split_whitespace().any(|known| known == code) {
            return Err(DomainError::validation_general(format!(
                "'{code}' is not a known language code"
            )));
        }
        Ok(Self(code))
    }
}

impl AsRef<str> for PublicationLanguage {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PublicationLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_accept_known_codes_only() {
        assert_eq!(PublicationLanguage::parse(" ES ").unwrap().as_ref(), "es");
        for code in ["", "xx", "eng", "en it"] {
            assert!(PublicationLanguage::parse(code).is_err(), "{code}");
        }
    }
}
