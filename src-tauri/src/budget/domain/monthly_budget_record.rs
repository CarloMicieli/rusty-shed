use crate::core::domain::currency::Currency;
use serde::{Deserialize, Serialize};

/// Monthly budget record - read model/projection.
///
/// This is a computed view of the budget status for a single month,
/// derived from the budget configuration, extra budgets, and spending records.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyBudgetRecord {
    /// The year this record represents.
    pub year: i32,
    /// The month this record represents.
    pub month: u8,
    /// Monthly allocation
    pub base_budget: i64,
    /// Sum of extra budgets for this month
    pub extra_budget: i64,
    /// Sum of purchases this month, accessories, decoders and spare parts included
    pub actual_spend: i64,
    /// The part of `actual_spend` that went on accessories
    pub accessories_spend: i64,
    /// The part of `actual_spend` that went on decoders
    pub decoders_spend: i64,
    /// The part of `actual_spend` that went on spare parts
    pub spare_parts_spend: i64,
    /// The part of `actual_spend` that went on publications
    pub publications_spend: i64,
    /// Rollover from previous month
    pub rollover_in: i64,
    /// Rollover to next month (calculated)
    pub rollover_out: i64,
    pub status: MonthStatus,
    pub currency: Currency,
}

impl MonthlyBudgetRecord {
    /// Total available budget for this month (before spending).
    pub fn available(&self) -> i64 {
        self.base_budget + self.extra_budget + self.rollover_in
    }

    /// Remaining budget after spending.
    pub fn remaining(&self) -> i64 {
        self.available() - self.actual_spend
    }

    /// Percentage of budget remaining (0-100).
    pub fn remaining_percentage(&self) -> f64 {
        let available = self.available();
        if available == 0 {
            return 0.0;
        }
        ((self.remaining() as f64) / (available as f64)) * 100.0
    }
}

/// Month status - indicates whether a month is projected, in progress, or completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MonthStatus {
    /// Future month, not yet reached.
    Projected,
    /// Current month, in progress.
    InProgress,
    /// Past month, completed.
    Completed,
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_calculate_the_available_amount() {
        let record = MonthlyBudgetRecord {
            year: 2026,
            month: 1,
            base_budget: 10000,
            extra_budget: 2000,
            actual_spend: 0,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 1000,
            rollover_out: 0,
            status: MonthStatus::InProgress,
            currency: Currency::USD,
        };
        assert_eq!(record.available(), 13000);
    }

    #[test]
    fn it_should_calculate_the_remaining_amount() {
        let record = MonthlyBudgetRecord {
            year: 2026,
            month: 1,
            base_budget: 10000,
            extra_budget: 0,
            actual_spend: 3000,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 0,
            rollover_out: 0,
            status: MonthStatus::InProgress,
            currency: Currency::USD,
        };
        assert_eq!(record.remaining(), 7000);
    }

    #[test]
    fn it_should_calculate_the_remaining_percentage() {
        let record = MonthlyBudgetRecord {
            year: 2026,
            month: 1,
            base_budget: 10000,
            extra_budget: 0,
            actual_spend: 2500,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 0,
            rollover_out: 0,
            status: MonthStatus::InProgress,
            currency: Currency::USD,
        };
        assert_eq!(record.remaining_percentage(), 75.0);
    }

    #[test]
    fn it_should_have_a_negative_remainder_when_over_budget() {
        let record = MonthlyBudgetRecord {
            year: 2026,
            month: 1,
            base_budget: 10000,
            extra_budget: 0,
            actual_spend: 12000,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 0,
            rollover_out: 0,
            status: MonthStatus::Completed,
            currency: Currency::USD,
        };
        assert_eq!(record.remaining(), -2000);
    }

    #[test]
    fn it_should_handle_percentages_when_available_is_zero() {
        let record = MonthlyBudgetRecord {
            year: 2026,
            month: 1,
            base_budget: 0,
            extra_budget: 0,
            actual_spend: 400,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 0,
            rollover_out: 0,
            status: MonthStatus::InProgress,
            currency: Currency::USD,
        };

        assert_eq!(record.remaining_percentage(), 0.0);
    }
}
