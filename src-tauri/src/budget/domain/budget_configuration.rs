use crate::budget::domain::{
    BudgetConfigId, BudgetEvent, BudgetMode, ExtraBudgetEntry, ExtraBudgetId,
};
use crate::core::domain::calendar::Year;
use crate::core::domain::metadata::Metadata;
use crate::core::domain::monetary_amount::MonetaryAmount;
use chrono::{Datelike, Local, Utc};
use serde::{Deserialize, Serialize};

/// The budget from one year on, until the next one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetFromYear {
    pub first_year: i32,
    pub mode: BudgetMode,
    pub base_amount: MonetaryAmount,
}

/// Budget Configuration aggregate root.
///
/// Singleton aggregate - only one configuration exists per user.
/// Controls the base budget amount and whether it's entered as yearly or monthly.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetConfiguration {
    pub id: BudgetConfigId,
    pub mode: BudgetMode,
    pub base_amount: MonetaryAmount,
    pub last_reset_year: Year,

    /// The budgets the years had, in any order. The years before the first one had none.
    pub years: Vec<BudgetFromYear>,

    /// Resource metadata (created_at, updated_at, version).
    pub metadata: Metadata,

    #[serde(skip)]
    pub(crate) pending_events: Vec<BudgetEvent>,
}

impl BudgetConfiguration {
    /// Create a new budget configuration.
    pub fn new(mode: BudgetMode, base_amount: MonetaryAmount) -> Result<Self, String> {
        let now = Utc::now();
        let current_year_i32 = Local::now()
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(2026);
        let current_year =
            Year::try_from(current_year_i32).map_err(|e| format!("Invalid current year: {}", e))?;

        let metadata = Metadata {
            version: 0,
            created_at: now,
            updated_at: now,
        };

        let mut config = Self {
            id: BudgetConfigId::singleton(),
            mode,
            base_amount: base_amount.clone(),
            last_reset_year: current_year,
            years: Vec::new(),
            metadata,
            pending_events: Vec::new(),
        };

        config.keep_from(current_year.value());
        config.pending_events.push(BudgetEvent::BudgetConfigured {
            first_year: current_year.value(),
            config_id: config.id,
            mode,
            base_amount,
            last_reset_year: config.last_reset_year,
            created_at: config.metadata.created_at,
            version: config.metadata.version,
            timestamp: now,
        });

        Ok(config)
    }

    /// Update the budget configuration, from the current year on.
    pub fn update(&mut self, mode: BudgetMode, base_amount: MonetaryAmount) {
        self.mode = mode;
        self.base_amount = base_amount.clone();
        self.metadata.updated_at = Utc::now();
        let first_year = Local::now().year();
        self.keep_from(first_year);

        self.pending_events.push(BudgetEvent::BudgetConfigured {
            first_year,
            config_id: self.id,
            mode,
            base_amount,
            last_reset_year: self.last_reset_year,
            created_at: self.metadata.created_at,
            version: self.metadata.version,
            timestamp: self.metadata.updated_at,
        });
    }

    fn keep_from(&mut self, first_year: i32) {
        self.years.retain(|budget| budget.first_year != first_year);
        self.years.push(BudgetFromYear {
            first_year,
            mode: self.mode,
            base_amount: self.base_amount.clone(),
        });
    }

    /// The budget that a year had, or `None` for a year before the first budget.
    ///
    /// The ones in another currency can't be compared with the spending, so they don't count.
    pub fn for_year(&self, year: i32) -> Option<Self> {
        let budget = self
            .years
            .iter()
            .filter(|budget| budget.first_year <= year)
            .filter(|budget| budget.base_amount.currency == self.base_amount.currency)
            .max_by_key(|budget| budget.first_year)?;
        Some(Self {
            mode: budget.mode,
            base_amount: budget.base_amount.clone(),
            ..self.clone()
        })
    }

    /// Emit an `ExtraBudgetAdded` event so the repository can INSERT the entry.
    ///
    /// The aggregate does not own extra budget entries as in-memory state;
    /// the event payload carries all fields the SQL operation requires.
    pub fn add_extra_budget(&mut self, entry: &ExtraBudgetEntry) {
        self.pending_events.push(BudgetEvent::ExtraBudgetAdded {
            extra_budget_id: entry.id.clone(),
            year: entry.year.value(),
            month: entry.month.value(),
            amount: entry.amount.clone(),
            reason: entry.reason.clone(),
            timestamp: entry.created_at,
        });
    }

    /// Emit an `ExtraBudgetRemoved` event so the repository can DELETE the entry.
    pub fn remove_extra_budget(&mut self, id: ExtraBudgetId) {
        self.pending_events.push(BudgetEvent::ExtraBudgetRemoved {
            extra_budget_id: id,
            timestamp: Utc::now(),
        });
    }

    /// Returns the monthly budget amount, rounded down for a yearly budget.
    ///
    /// Use [`Self::amount_for_month`] for calculations: twelve times this amount can be less than
    /// the budget of the year.
    pub fn monthly_amount(&self) -> i64 {
        match self.mode {
            BudgetMode::Yearly => self.base_amount.amount / 12,
            BudgetMode::Monthly => self.base_amount.amount,
        }
    }

    /// Returns the budget amount of one month, from 1 to 12.
    ///
    /// The cents left over when a yearly budget doesn't divide by 12 are spread over the year, so
    /// the twelve months add up to exactly the yearly amount.
    pub fn amount_for_month(&self, month: u8) -> i64 {
        match self.mode {
            BudgetMode::Yearly => {
                let up_to = |months: i64| self.base_amount.amount * months / 12;
                let month = i64::from(month);
                up_to(month) - up_to(month - 1)
            }
            BudgetMode::Monthly => self.base_amount.amount,
        }
    }

    /// Returns the yearly budget amount.
    /// For MONTHLY mode, multiplies by 12.
    pub fn yearly_amount(&self) -> i64 {
        match self.mode {
            BudgetMode::Yearly => self.base_amount.amount,
            BudgetMode::Monthly => self.base_amount.amount * 12,
        }
    }

    /// Check if annual reset is needed (year changed since last reset).
    pub fn needs_annual_reset(&self) -> bool {
        let current_year_i32 = Local::now()
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(2026);
        Year::try_from(current_year_i32)
            .map(|current_year| current_year.value() > self.last_reset_year.value())
            .unwrap_or(false)
    }

    /// Perform annual reset (update last_reset_year to current year).
    pub fn perform_annual_reset(&mut self) -> Result<(), String> {
        let current_year_i32 = Local::now()
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(2026);
        let current_year =
            Year::try_from(current_year_i32).map_err(|e| format!("Invalid current year: {}", e))?;

        if current_year.value() > self.last_reset_year.value() {
            self.last_reset_year = current_year;
            self.metadata.updated_at = Utc::now();

            self.pending_events.push(BudgetEvent::AnnualResetPerformed {
                year: current_year.value(),
                timestamp: self.metadata.updated_at,
            });
        }
        Ok(())
    }

    /// Drain and return all pending domain events.
    ///
    /// Clears the internal buffer. Called once by the repository's `save()` to
    /// obtain the events to persist within the current transaction.
    pub fn drain_events(&mut self) -> Vec<BudgetEvent> {
        std::mem::take(&mut self.pending_events)
    }

    /// Inspect pending events without clearing them (useful in tests).
    pub fn pending_events(&self) -> &[BudgetEvent] {
        &self.pending_events
    }

    /// Clear pending events after successful persistence.
    pub fn clear_events(&mut self) {
        self.pending_events.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::currency::Currency;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_calculate_the_monthly_amount() {
        let config = BudgetConfiguration::new(
            BudgetMode::Yearly,
            MonetaryAmount::new(120_000, Currency::USD), // $1,200/year
        )
        .unwrap();
        assert_eq!(config.monthly_amount(), 10_000); // $100/month
    }

    #[test]
    fn it_should_split_a_yearly_budget_without_losing_cents() {
        for amount in [100_000, 100_001, 100_011, 120_000, 5] {
            let config = BudgetConfiguration::new(
                BudgetMode::Yearly,
                MonetaryAmount::new(amount, Currency::EUR),
            )
            .unwrap();

            let months: Vec<i64> = (1..=12).map(|m| config.amount_for_month(m)).collect();

            assert_eq!(months.iter().sum::<i64>(), amount);
            assert!(
                months
                    .iter()
                    .all(|month| (amount / 12..=amount / 12 + 1).contains(month))
            );
        }
    }

    #[test]
    fn it_should_give_every_month_the_amount_of_a_monthly_budget() {
        let config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_001, Currency::EUR),
        )
        .unwrap();
        assert!((1..=12).all(|month| config.amount_for_month(month) == 10_001));
    }

    #[test]
    fn it_should_calculate_the_yearly_amount() {
        let config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_000, Currency::USD), // $100/month
        )
        .unwrap();
        assert_eq!(config.yearly_amount(), 120_000); // $1,200/year
    }

    #[test]
    fn it_should_keep_the_budget_of_the_past_years() {
        let this_year = Local::now().year();
        let euros = |amount| MonetaryAmount::new(amount, Currency::EUR);
        let mut config = BudgetConfiguration::new(BudgetMode::Monthly, euros(10_000)).unwrap();
        config.years[0].first_year = this_year - 2;

        config.update(BudgetMode::Yearly, euros(50_000));
        config.update(BudgetMode::Yearly, euros(60_000));

        let yearly_amounts: Vec<_> = (this_year - 3..=this_year + 1)
            .map(|year| config.for_year(year).map(|budget| budget.yearly_amount()))
            .collect();
        assert_eq!(
            yearly_amounts,
            [
                None,
                Some(120_000),
                Some(120_000),
                Some(60_000),
                Some(60_000)
            ]
        );

        config.update(
            BudgetMode::Yearly,
            MonetaryAmount::new(70_000, Currency::USD),
        );
        assert!(config.for_year(this_year - 1).is_none());
    }

    #[test]
    fn it_should_record_events() {
        let config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_000, Currency::USD),
        )
        .unwrap();
        assert_eq!(config.pending_events().len(), 1);
        assert_eq!(config.pending_events()[0].event_name(), "BUDGET_CONFIGURED");
    }

    #[test]
    fn it_should_emit_a_configured_event_on_update() {
        let mut config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_000, Currency::USD),
        )
        .unwrap();

        config.update(
            BudgetMode::Yearly,
            MonetaryAmount::new(120_000, Currency::USD),
        );

        assert_eq!(config.pending_events().len(), 2);
        assert_eq!(config.pending_events()[1].event_name(), "BUDGET_CONFIGURED");
        assert_eq!(config.mode, BudgetMode::Yearly);
    }

    #[test]
    fn it_should_clear_pending_events_when_draining() {
        let mut config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_000, Currency::USD),
        )
        .unwrap();
        config.update(
            BudgetMode::Monthly,
            MonetaryAmount::new(15_000, Currency::USD),
        );

        let drained = config.drain_events();

        assert_eq!(drained.len(), 2);
        assert!(config.pending_events().is_empty());
    }

    #[test]
    fn it_should_add_an_event_on_annual_reset_of_an_older_year() {
        let mut config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_000, Currency::USD),
        )
        .unwrap();

        let old_year = Year::try_from(2025).unwrap();
        config.last_reset_year = old_year;

        config.perform_annual_reset().unwrap();

        let current_year_i32 = Local::now()
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(2026);
        assert_eq!(config.last_reset_year.value(), current_year_i32);
        assert!(
            config
                .pending_events()
                .iter()
                .any(|event| event.event_name() == "ANNUAL_RESET_PERFORMED")
        );
    }

    #[test]
    fn it_should_need_an_annual_reset_after_a_reset_last_year() {
        let mut config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_000, Currency::USD),
        )
        .unwrap();

        let current_year_i32 = Local::now()
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(2026);
        config.last_reset_year = Year::try_from(current_year_i32 - 1).unwrap();

        assert!(config.needs_annual_reset());
    }

    #[test]
    fn it_should_not_need_an_annual_reset_after_a_reset_this_year() {
        let mut config = BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(10_000, Currency::USD),
        )
        .unwrap();

        let current_year_i32 = Local::now()
            .format("%Y")
            .to_string()
            .parse::<i32>()
            .unwrap_or(2026);
        config.last_reset_year = Year::try_from(current_year_i32).unwrap();

        assert!(!config.needs_annual_reset());
    }
}
