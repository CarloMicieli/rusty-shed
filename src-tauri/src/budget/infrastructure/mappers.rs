use crate::budget::domain::{
    BudgetConfigId, BudgetConfiguration, BudgetFromYear, BudgetMode, ExtraBudgetEntry,
    ExtraBudgetId,
};
use crate::budget::infrastructure::entities::{BudgetConfigRow, BudgetYearRow, ExtraBudgetRow};
use crate::core::domain::calendar::{Month, Year};
use crate::core::domain::currency::Currency;
use crate::core::domain::metadata::Metadata;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::infrastructure::timestamps::parse_db_timestamp;
use chrono::{DateTime, Utc};
use tracing::warn;

fn parse_db_datetime_or_fallback(
    field: &str,
    value: &str,
    fallback: DateTime<Utc>,
) -> DateTime<Utc> {
    match parse_db_timestamp(value) {
        Ok(parsed) => parsed,
        Err(error) => {
            warn!("Invalid {field} in budget_config row: {error}. Falling back to {fallback}");
            fallback
        }
    }
}

fn budget_mode(value: &str) -> Result<BudgetMode, String> {
    match value {
        "YEARLY" => Ok(BudgetMode::Yearly),
        "MONTHLY" => Ok(BudgetMode::Monthly),
        _ => Err(format!("Invalid budget mode: {value}")),
    }
}

fn base_amount(amount: i64, currency: &str) -> Result<MonetaryAmount, String> {
    let currency = Currency::from_code(currency).map_err(|e| format!("Invalid currency: {}", e))?;
    Ok(MonetaryAmount::new(amount, currency))
}

/// Map a BudgetConfigRow, and the budgets the years had, to BudgetConfiguration domain entity.
pub fn row_to_budget_config(
    row: BudgetConfigRow,
    years: Vec<BudgetYearRow>,
) -> Result<BudgetConfiguration, String> {
    let mode = budget_mode(&row.mode)?;
    let years = years
        .into_iter()
        .map(|year| {
            Ok(BudgetFromYear {
                first_year: year.first_year,
                mode: budget_mode(&year.mode)?,
                base_amount: base_amount(year.base_amount, &year.currency)?,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    let last_reset_year =
        Year::try_from(row.last_reset_year).map_err(|e| format!("Invalid year: {}", e))?;

    let now = Utc::now();
    let created_at = parse_db_datetime_or_fallback("created_at", &row.created_at, now);
    let updated_at = parse_db_datetime_or_fallback("updated_at", &row.updated_at, created_at);

    let metadata = Metadata {
        version: u32::try_from(row.version).map_err(|e| format!("Invalid version: {}", e))?,
        created_at,
        updated_at,
    };

    Ok(BudgetConfiguration {
        id: BudgetConfigId::new(row.id),
        mode,
        base_amount: base_amount(row.base_amount, &row.currency)?,
        last_reset_year,
        years,
        metadata,
        pending_events: Vec::new(), // Events are not persisted in DB, will be populated by domain logic
    })
}

/// Map an ExtraBudgetRow to ExtraBudgetEntry domain entity.
pub fn row_to_extra_budget(row: ExtraBudgetRow) -> Result<ExtraBudgetEntry, String> {
    let currency =
        Currency::from_code(&row.currency).map_err(|e| format!("Invalid currency: {}", e))?;

    let created_at =
        parse_db_timestamp(&row.created_at).map_err(|e| format!("Invalid created_at: {}", e))?;

    let id = ExtraBudgetId::try_from(row.id.as_str())
        .map_err(|e| format!("Invalid extra budget ID: {}", e))?;

    let year = Year::try_from(row.year).map_err(|e| format!("Invalid year in DB row: {}", e))?;
    let month =
        Month::try_from(row.month as u8).map_err(|e| format!("Invalid month in DB row: {}", e))?;

    Ok(ExtraBudgetEntry {
        id,
        year,
        month,
        amount: MonetaryAmount::new(row.amount, currency),
        reason: row.reason,
        created_at,
        version: row.version as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_convert_a_row_to_a_budget_config() {
        let row = BudgetConfigRow {
            id: 1,
            mode: "YEARLY".to_string(),
            base_amount: 120_000,
            currency: "USD".to_string(),
            last_reset_year: 2026,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            version: 0,
        };

        let config = row_to_budget_config(row, Vec::new()).unwrap();
        assert_eq!(config.mode, BudgetMode::Yearly);
        assert_eq!(config.base_amount.amount, 120_000);
        assert_eq!(config.monthly_amount(), 10_000);
    }

    #[test]
    fn it_should_keep_a_version_above_255() {
        let row = BudgetConfigRow {
            id: 1,
            mode: "YEARLY".to_string(),
            base_amount: 120_000,
            currency: "USD".to_string(),
            last_reset_year: 2026,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            version: 256,
        };

        let config = row_to_budget_config(row, Vec::new()).expect("budget config should map");

        assert_eq!(config.metadata.version, 256);
    }

    #[test]
    fn it_should_fall_back_when_updated_at_is_invalid() {
        let row = BudgetConfigRow {
            id: 1,
            mode: "MONTHLY".to_string(),
            base_amount: 90_000,
            currency: "EUR".to_string(),
            last_reset_year: 2026,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "".to_string(),
            version: 1,
        };

        let config = row_to_budget_config(row, Vec::new()).expect("budget config should still map");
        assert_eq!(config.metadata.created_at, config.metadata.updated_at);
    }

    #[test]
    fn it_should_fail_on_an_invalid_currency_in_an_extra_budget_row() {
        let row = ExtraBudgetRow {
            id: "trn:extra-budget:11111111-1111-1111-1111-111111111111".to_string(),
            year: 2026,
            month: 4,
            amount: 5_000,
            currency: "INVALID".to_string(),
            reason: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            version: 0,
        };

        let result = row_to_extra_budget(row);

        assert!(result.is_err());
    }

    #[test]
    fn it_should_fail_on_an_invalid_month_in_an_extra_budget_row() {
        let row = ExtraBudgetRow {
            id: "trn:extra-budget:11111111-1111-1111-1111-111111111111".to_string(),
            year: 2026,
            month: 13,
            amount: 5_000,
            currency: "EUR".to_string(),
            reason: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            version: 0,
        };

        let result = row_to_extra_budget(row);

        assert!(result.is_err());
    }
}
