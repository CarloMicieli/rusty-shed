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
}
