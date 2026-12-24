use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumString};

/// The enumeration of the railway model categories.
#[derive(
    Debug,
    Copy,
    Clone,
    PartialEq,
    Eq,
    EnumString,
    Display,
    Serialize,
    Deserialize,
    sqlx::Type,
    specta::Type,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[strum(ascii_case_insensitive)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "TEXT", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Category {
    /// Independent traction units powered by steam, diesel, or electricity
    /// used to pull unpowered vehicles.
    Locomotives,

    /// Pre-configured groups of permanently or semi-permanently coupled
    /// vehicles, such as high-speed trains.
    TrainSets,

    /// All-in-one entry-level packages typically including a train,
    /// track, and a power controller.
    StarterSets,

    /// Vehicles designed for the transport of physical goods,
    /// raw materials, or equipment.
    FreightCars,

    /// Vehicles designed for the transport of people, typically
    /// including seating, lighting, and climate control.
    PassengerCars,

    /// Self-propelled train sets consisting of multiple carriages
    /// using electricity as their motive power.
    ElectricMultipleUnits,

    /// Lightweight, self-propelled vehicles (usually a single unit)
    /// designed for passenger service on branch lines.
    Railcars,
}

/// Garde validator for `Category` (required string).
#[allow(dead_code)]
pub fn validate_category(value: &str, _ctx: &()) -> garde::Result {
    value
        .parse::<Category>()
        .map(|_| ())
        .map_err(|_| garde::Error::new("error_invalid_category"))
}

/// Garde validator for `Option<String>` that must parse as `Category` when present.
#[allow(dead_code)]
pub fn validate_opt_category(value: &Option<String>, _ctx: &()) -> garde::Result {
    match value {
        Some(s) => s
            .parse::<Category>()
            .map(|_| ())
            .map_err(|_| garde::Error::new("error_invalid_category")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use strum::ParseError;

    mod category_tests {
        use super::*;
        use pretty_assertions::assert_eq;

        #[rstest]
        #[case("LOCOMOTIVES", Ok(Category::Locomotives))]
        #[case("TRAIN_SETS", Ok(Category::TrainSets))]
        #[case("STARTER_SETS", Ok(Category::StarterSets))]
        #[case("FREIGHT_CARS", Ok(Category::FreightCars))]
        #[case("PASSENGER_CARS", Ok(Category::PassengerCars))]
        #[case("ELECTRIC_MULTIPLE_UNITS", Ok(Category::ElectricMultipleUnits))]
        #[case("RAILCARS", Ok(Category::Railcars))]
        fn it_should_parse_a_category(
            #[case] input: &str,
            #[case] expected: Result<Category, ParseError>,
        ) {
            let result = input.parse::<Category>();
            assert_eq!(expected, result);
        }

        #[test]
        fn it_should_parse_category_lowercase() {
            let result = "locomotives".parse::<Category>();
            assert_eq!(Ok(Category::Locomotives), result);
        }

        #[rstest]
        #[case(Category::Locomotives, "LOCOMOTIVES")]
        #[case(Category::TrainSets, "TRAIN_SETS")]
        #[case(Category::StarterSets, "STARTER_SETS")]
        #[case(Category::FreightCars, "FREIGHT_CARS")]
        #[case(Category::PassengerCars, "PASSENGER_CARS")]
        #[case(Category::ElectricMultipleUnits, "ELECTRIC_MULTIPLE_UNITS")]
        #[case(Category::Railcars, "RAILCARS")]
        fn it_should_display_a_category(#[case] input: Category, #[case] expected: &str) {
            assert_eq!(expected, input.to_string());
        }

        #[test]
        fn it_should_parse_category_invalid() {
            let result = "NOT_A_VALID_CATEGORY".parse::<Category>();
            assert_eq!(Err(ParseError::VariantNotFound), result);
        }
    }
}
