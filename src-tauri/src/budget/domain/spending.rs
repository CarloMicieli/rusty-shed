use crate::catalog::domain::railway_model::Category;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use strum_macros::Display;

/// What was spent in a period, in minor currency units, split by what was bought.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Spending {
    /// Spent on railway models.
    pub models: i64,
    /// Spent on accessories: tracks and scenery.
    pub accessories: i64,
    /// Spent on decoders.
    pub decoders: i64,
}

impl Spending {
    pub const fn new(models: i64, accessories: i64, decoders: i64) -> Self {
        Self {
            models,
            accessories,
            decoders,
        }
    }

    /// The amount that counts against the budget.
    pub const fn total(&self) -> i64 {
        self.models + self.accessories + self.decoders
    }
}

/// What a purchase was for: one of the railway model categories, accessories or decoders.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Display, Serialize, Deserialize, specta::Type,
)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SpendingCategory {
    Locomotives,
    TrainSets,
    StarterSets,
    FreightCars,
    PassengerCars,
    ElectricMultipleUnits,
    Railcars,
    /// Tracks and scenery, which are not railway models.
    Accessories,
    Decoders,
}

impl From<Category> for SpendingCategory {
    fn from(category: Category) -> Self {
        match category {
            Category::Locomotives => Self::Locomotives,
            Category::TrainSets => Self::TrainSets,
            Category::StarterSets => Self::StarterSets,
            Category::FreightCars => Self::FreightCars,
            Category::PassengerCars => Self::PassengerCars,
            Category::ElectricMultipleUnits => Self::ElectricMultipleUnits,
            Category::Railcars => Self::Railcars,
        }
    }
}

impl FromStr for SpendingCategory {
    type Err = <Category as FromStr>::Err;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ACCESSORIES" => Ok(Self::Accessories),
            "DECODERS" => Ok(Self::Decoders),
            _ => Category::from_str(value).map(Self::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn total_adds_models_accessories_and_decoders() {
        assert_eq!(Spending::new(1_000, 250, 30).total(), 1_280);
        assert_eq!(Spending::default().total(), 0);
    }

    #[rstest]
    #[case(Category::Locomotives)]
    #[case(Category::TrainSets)]
    #[case(Category::StarterSets)]
    #[case(Category::FreightCars)]
    #[case(Category::PassengerCars)]
    #[case(Category::ElectricMultipleUnits)]
    #[case(Category::Railcars)]
    fn model_categories_keep_their_code(#[case] category: Category) {
        let code = category.to_string();
        let parsed = SpendingCategory::from_str(&code).expect("known category");

        assert_eq!(parsed, SpendingCategory::from(category));
        assert_eq!(parsed.to_string(), code);
        assert_eq!(
            serde_json::to_value(parsed).expect("serializable"),
            serde_json::to_value(category).expect("serializable")
        );
    }

    #[test]
    fn parses_the_other_categories_and_rejects_unknown_codes() {
        assert_eq!(
            SpendingCategory::from_str("ACCESSORIES").expect("known category"),
            SpendingCategory::Accessories
        );
        assert_eq!(
            SpendingCategory::from_str("DECODERS").expect("known category"),
            SpendingCategory::Decoders
        );
        assert!(SpendingCategory::from_str("UNKNOWN").is_err());
    }
}
