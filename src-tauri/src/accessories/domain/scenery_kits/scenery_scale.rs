use crate::catalog::domain::scale::Scale;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Marker for products that belong to no scale in particular.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub enum ScaleNeutral {
    #[serde(rename = "NEUTRAL")]
    Neutral,
}

/// The scale of a scenery product.
///
/// It is always stated: products that fit every scale, such as paint or
/// plaster for rocks, are explicitly neutral. On the wire it is a plain string,
/// either `NEUTRAL` or the code of a [`Scale`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(untagged)]
pub enum SceneryScale {
    Neutral(ScaleNeutral),
    Scale(Scale),
}

impl SceneryScale {
    pub const NEUTRAL: Self = Self::Neutral(ScaleNeutral::Neutral);

    /// The code used in the database and in archives.
    pub fn as_code(&self) -> &'static str {
        match self {
            Self::Neutral(_) => "NEUTRAL",
            Self::Scale(scale) => scale.as_code(),
        }
    }
}

impl fmt::Display for SceneryScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_code())
    }
}

impl TryFrom<&str> for SceneryScale {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value == Self::NEUTRAL.as_code() {
            return Ok(Self::NEUTRAL);
        }
        Scale::try_from(value)
            .map(Self::Scale)
            .map_err(|_| format!("unknown scenery scale: {value}"))
    }
}

impl std::str::FromStr for SceneryScale {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::try_from(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(SceneryScale::NEUTRAL, "NEUTRAL")]
    #[case(SceneryScale::Scale(Scale::H0), "H0")]
    #[case(SceneryScale::Scale(Scale::H0m), "H0m")]
    #[case(SceneryScale::Scale(Scale::Scale00), "00")]
    fn it_should_use_the_same_code_in_json_and_in_the_database(
        #[case] scale: SceneryScale,
        #[case] code: &str,
    ) {
        assert_eq!(scale.as_code(), code);
        assert_eq!(SceneryScale::try_from(code), Ok(scale.clone()));
        let json = serde_json::to_string(&scale).unwrap();
        assert_eq!(json, format!("\"{code}\""));
        assert_eq!(serde_json::from_str::<SceneryScale>(&json).unwrap(), scale);
    }

    #[test]
    fn it_should_reject_unknown_scales() {
        assert!(SceneryScale::try_from("X9").is_err());
        assert!(SceneryScale::try_from("").is_err());
        assert!(serde_json::from_str::<SceneryScale>("\"X9\"").is_err());
        assert!(serde_json::from_str::<SceneryScale>("null").is_err());
    }
}
