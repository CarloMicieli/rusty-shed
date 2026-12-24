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
    /// Spent on spare parts.
    pub spare_parts: i64,
    /// Spent on publications.
    pub publications: i64,
}

impl Spending {
    pub const fn new(models: i64, accessories: i64, decoders: i64) -> Self {
        Self {
            models,
            accessories,
            decoders,
            spare_parts: 0,
            publications: 0,
        }
    }

    /// The same spending with an amount for spare parts.
    pub const fn with_spare_parts(mut self, spare_parts: i64) -> Self {
        self.spare_parts = spare_parts;
        self
    }

    /// The same spending with an amount for publications.
    pub const fn with_publications(mut self, publications: i64) -> Self {
        self.publications = publications;
        self
    }

    /// The amount that counts against the budget.
    pub const fn total(&self) -> i64 {
        self.models + self.accessories + self.decoders + self.spare_parts + self.publications
    }
}

/// What a purchase was for: one of the railway model categories, accessories, decoders, spare
/// parts or publications.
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
    /// Parts used by the maintenance of the models.
    SpareParts,
    /// Books and magazine issues.
    Publications,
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
            "SPARE_PARTS" => Ok(Self::SpareParts),
            "PUBLICATIONS" => Ok(Self::Publications),
            _ => Category::from_str(value).map(Self::from),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[test]
    fn it_should_total_everything_bought() {
        assert_eq!(Spending::new(1_000, 250, 30).total(), 1_280);
        assert_eq!(
            Spending::new(1_000, 250, 30).with_spare_parts(16).total(),
            1_296
        );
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
    fn it_should_keep_the_code_of_model_categories(#[case] category: Category) {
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
    fn it_should_parse_other_categories_and_reject_unknown_codes() {
        assert_eq!(
            SpendingCategory::from_str("ACCESSORIES").expect("known category"),
            SpendingCategory::Accessories
        );
        assert_eq!(
            SpendingCategory::from_str("DECODERS").expect("known category"),
            SpendingCategory::Decoders
        );
        assert_eq!(
            SpendingCategory::from_str("SPARE_PARTS").expect("known category"),
            SpendingCategory::SpareParts
        );
        assert_eq!(SpendingCategory::SpareParts.to_string(), "SPARE_PARTS");
        assert!(SpendingCategory::from_str("UNKNOWN").is_err());
    }
}
