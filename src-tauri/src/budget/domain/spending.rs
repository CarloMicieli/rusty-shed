use std::iter::Sum;
use std::ops::Add;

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

impl Add for Spending {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            models: self.models + other.models,
            accessories: self.accessories + other.accessories,
            decoders: self.decoders + other.decoders,
            spare_parts: self.spare_parts + other.spare_parts,
            publications: self.publications + other.publications,
        }
    }
}

impl Sum for Spending {
    fn sum<I: Iterator<Item = Self>>(spending: I) -> Self {
        spending.fold(Self::default(), Add::add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_total_everything_bought() {
        assert_eq!(Spending::new(1_000, 250, 30).total(), 1_280);
        assert_eq!(
            Spending::new(1_000, 250, 30).with_spare_parts(16).total(),
            1_296
        );
        assert_eq!(Spending::default().total(), 0);
    }

    #[test]
    fn it_should_sum_every_kind_of_product() {
        let january = Spending::new(1_000, 200, 30)
            .with_spare_parts(4)
            .with_publications(5);
        let february = Spending::new(100, 20, 3)
            .with_spare_parts(40)
            .with_publications(50);

        let sum: Spending = [january, february].into_iter().sum();

        assert_eq!(
            sum,
            Spending::new(1_100, 220, 33)
                .with_spare_parts(44)
                .with_publications(55)
        );
    }
}
