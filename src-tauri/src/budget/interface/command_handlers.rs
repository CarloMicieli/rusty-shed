use crate::budget::application::add_extra_budget::{AddExtraBudgetInput, AddExtraBudgetUseCase};
use crate::budget::application::budget_query;
use crate::budget::application::historical_query;
use crate::budget::application::remove_extra_budget::RemoveExtraBudgetUseCase;
use crate::budget::application::set_budget::{SetBudgetInput, SetBudgetUseCase};
use crate::budget::domain::BudgetUowExt;
use crate::budget::domain::ExtraBudgetId;
use crate::budget::domain::monthly_budget_record::MonthStatus;
use crate::budget::domain::monthly_budget_record::MonthlyBudgetRecord;
use crate::budget::interface::command_args::{
    AddExtraBudgetArgs, BudgetBootstrapDto, BudgetConfigDto, BudgetDashboardSummary,
    CategorySpending, ExtraBudgetDto, GetBudgetBootstrapArgs, GetExtraBudgetsArgs,
    GetMonthlyBudgetRecordsArgs, GetQuarterlySummariesArgs, MonetaryAmountDto,
    MonthlyBudgetRecordDto, MonthlySpendingPoint, QuarterlyActivityPoint, QuarterlySummary,
    RemoveExtraBudgetArgs, SetBudgetConfigArgs, YearlySpendingPoint,
};
use crate::core::domain::Currency;
use crate::core::domain::calendar::{Month, Year};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use chrono::Datelike;
use tracing::info;

fn map_budget_config_dto(config: crate::budget::domain::BudgetConfiguration) -> BudgetConfigDto {
    BudgetConfigDto {
        id: config.id.value(),
        mode: config.mode,
        base_amount: config.base_amount.amount,
        monthly_amount: config.monthly_amount(),
        yearly_amount: config.yearly_amount(),
        currency: config.base_amount.currency,
        last_reset_year: config.last_reset_year.value(),
        created_at: config.metadata.created_at.to_rfc3339(),
        updated_at: config.metadata.updated_at.to_rfc3339(),
        version: config.metadata.version as u32,
    }
}

fn map_monthly_budget_record_dto(
    record: MonthlyBudgetRecord,
) -> Result<MonthlyBudgetRecordDto, CommandError> {
    let status_str = match record.status {
        MonthStatus::Projected => "PROJECTED".to_string(),
        MonthStatus::InProgress => "IN_PROGRESS".to_string(),
        MonthStatus::Completed => "COMPLETED".to_string(),
    };

    let year = Year::try_from(record.year)
        .map_err(|e| CommandError::from(DomainError::validation(e.to_string())))?;
    let month = Month::try_from(record.month)
        .map_err(|e| CommandError::from(DomainError::validation(e.to_string())))?;

    Ok(MonthlyBudgetRecordDto {
        year,
        month,
        base_budget: record.base_budget,
        extra_budget: record.extra_budget,
        actual_spend: record.actual_spend,
        accessories_spend: record.accessories_spend,
        decoders_spend: record.decoders_spend,
        spare_parts_spend: record.spare_parts_spend,
        publications_spend: record.publications_spend,
        rollover_in: record.rollover_in,
        rollover_out: record.rollover_out,
        available: record.available(),
        remaining: record.remaining(),
        remaining_percentage: record.remaining_percentage(),
        status: status_str,
        currency: record.currency,
    })
}

fn map_budget_dashboard_summary_dto(
    summary: crate::budget::domain::dashboard::BudgetDashboardSummary,
) -> BudgetDashboardSummary {
    BudgetDashboardSummary {
        remaining_amount: summary.remaining_amount,
        remaining_percentage: summary.remaining_percentage,
        total_available: summary.total_available,
        currency: summary.currency,
        monthly_spending: summary
            .monthly_spending
            .into_iter()
            .map(|point| MonthlySpendingPoint {
                month: point.month,
                amount: point.amount,
                accessories_amount: point.accessories_amount,
                decoders_amount: point.decoders_amount,
                spare_parts_amount: point.spare_parts_amount,
                publications_amount: point.publications_amount,
                currency: point.currency,
            })
            .collect(),
        yearly_spending: summary
            .yearly_spending
            .into_iter()
            .map(|point| YearlySpendingPoint {
                year: point.year,
                amount: point.amount,
                accessories_amount: point.accessories_amount,
                decoders_amount: point.decoders_amount,
                currency: point.currency,
            })
            .collect(),
        monthly_goal: summary.monthly_goal,
        quarterly_activity: summary
            .quarterly_activity
            .into_iter()
            .map(|point| QuarterlyActivityPoint {
                year: point.year,
                quarter: point.quarter.into(),
                spending_level: point.spending_level.into(),
                amount: point.amount,
            })
            .collect(),
    }
}

fn map_quarterly_summary_dto(
    summary: crate::budget::domain::quarterly_summary::QuarterlySummary,
) -> QuarterlySummary {
    QuarterlySummary {
        year: summary.year,
        quarter: summary.quarter.into(),
        total_spending: MonetaryAmountDto {
            amount: summary.total_spending.amount,
            currency: summary.total_spending.currency,
        },
        category_breakdown: summary
            .category_breakdown
            .into_iter()
            .map(|entry| CategorySpending {
                category: entry.category,
                amount: MonetaryAmountDto {
                    amount: entry.amount.amount,
                    currency: entry.amount.currency,
                },
                percentage: entry.percentage,
            })
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

pub async fn get_budget_config_inner(
    state: &AppState,
) -> Result<Option<BudgetConfigDto>, CommandError> {
    info!("Fetching budget configuration");

    let mut session = state.read_session().await?;
    let config = {
        let mut repo = session.budget_repo();
        repo.get_config().await.map_err(CommandError::from)?
    };

    Ok(config.map(map_budget_config_dto))
}

pub async fn set_budget_config_inner(
    state: &AppState,
    args: SetBudgetConfigArgs,
    currency: Currency,
) -> Result<BudgetConfigDto, CommandError> {
    info!("Setting budget configuration: {:?}", args);

    let input = SetBudgetInput {
        mode: args.mode,
        base_amount: MonetaryAmount::new(args.base_amount, currency),
    };

    let mut unit_of_work = state.unit_of_work().await?;
    let config = SetBudgetUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(map_budget_config_dto(config))
}

pub async fn get_monthly_budget_records_inner(
    state: &AppState,
    args: GetMonthlyBudgetRecordsArgs,
) -> Result<Vec<MonthlyBudgetRecordDto>, CommandError> {
    let year = match args.year {
        Some(y) => y,
        None => Year::try_from(chrono::Local::now().year())
            .map_err(|e| CommandError::from(DomainError::validation(e.to_string())))?,
    };

    info!("Fetching monthly budget records for year {}", year.value());

    let mut session = state.read_session().await?;
    let records = budget_query::get_monthly_budget_records(&mut session, year).await?;

    let dtos: Result<Vec<_>, CommandError> = records
        .into_iter()
        .map(map_monthly_budget_record_dto)
        .collect();

    dtos
}

pub async fn get_budget_dashboard_inner(
    state: &AppState,
    currency_code: &str,
) -> Result<BudgetDashboardSummary, CommandError> {
    info!("Fetching budget dashboard summary");

    let mut session = state.read_session().await?;
    let summary = budget_query::get_budget_dashboard(&mut session, currency_code).await?;

    Ok(map_budget_dashboard_summary_dto(summary))
}

pub async fn get_budget_bootstrap_inner(
    state: &AppState,
    args: GetBudgetBootstrapArgs,
    currency_code: &str,
) -> Result<BudgetBootstrapDto, CommandError> {
    let year = match args.year {
        Some(year) => year,
        None => Year::try_from(chrono::Local::now().year())
            .map_err(|e| CommandError::from(DomainError::validation(e.to_string())))?,
    };

    info!(
        "Fetching budget bootstrap payload for year {}",
        year.value()
    );

    let mut session = state.read_session().await?;
    let bootstrap = budget_query::get_budget_bootstrap(&mut session, year, currency_code).await?;

    let monthly_records = bootstrap
        .monthly_records
        .map(|records| {
            records
                .into_iter()
                .map(map_monthly_budget_record_dto)
                .collect()
        })
        .transpose()?;

    Ok(BudgetBootstrapDto {
        config: bootstrap.config.map(map_budget_config_dto),
        dashboard_summary: map_budget_dashboard_summary_dto(bootstrap.dashboard_summary),
        monthly_records,
    })
}

pub async fn add_extra_budget_inner(
    state: &AppState,
    args: AddExtraBudgetArgs,
    currency: Currency,
) -> Result<ExtraBudgetDto, CommandError> {
    info!(
        "Adding extra budget for {}/{}: {}",
        args.year.value(),
        args.month.value(),
        args.amount
    );

    let input = AddExtraBudgetInput {
        year: args.year,
        month: args.month,
        amount: MonetaryAmount::new(args.amount, currency),
        reason: args.reason,
    };

    let mut unit_of_work = state.unit_of_work().await?;
    let entry = AddExtraBudgetUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(ExtraBudgetDto {
        id: entry.id.to_string(),
        year: entry.year,
        month: entry.month,
        amount: entry.amount.amount,
        currency: entry.amount.currency,
        reason: entry.reason,
        created_at: entry.created_at.to_rfc3339(),
        version: entry.version,
    })
}

pub async fn remove_extra_budget_inner(
    state: &AppState,
    args: RemoveExtraBudgetArgs,
) -> Result<(), CommandError> {
    info!("Removing extra budget entry: {}", args.id);

    let id =
        ExtraBudgetId::try_from(args.id).map_err(|e| DomainError::validation(e.to_string()))?;

    let mut unit_of_work = state.unit_of_work().await?;
    RemoveExtraBudgetUseCase::execute(&mut unit_of_work, id).await?;

    unit_of_work.commit().await?;

    Ok(())
}

pub async fn get_extra_budgets_inner(
    state: &AppState,
    args: GetExtraBudgetsArgs,
) -> Result<Vec<ExtraBudgetDto>, CommandError> {
    info!("Fetching extra budgets for year {}", args.year.value());

    let mut session = state.read_session().await?;
    let entries = {
        let mut repo = session.budget_repo();
        repo.get_extra_budgets(args.year.value())
            .await
            .map_err(CommandError::from)?
    };

    let dtos = entries
        .into_iter()
        .map(|entry| ExtraBudgetDto {
            id: entry.id.to_string(),
            year: entry.year,
            month: entry.month,
            amount: entry.amount.amount,
            currency: entry.amount.currency,
            reason: entry.reason,
            created_at: entry.created_at.to_rfc3339(),
            version: entry.version,
        })
        .collect();

    Ok(dtos)
}

pub async fn get_quarterly_summaries_inner(
    state: &AppState,
    year: Year,
    currency_code: String,
) -> Result<Vec<QuarterlySummary>, CommandError> {
    info!("Fetching quarterly summaries for year {}", year.value());

    let mut session = state.read_session().await?;
    let summaries =
        historical_query::get_quarterly_summaries(&mut session, year, &currency_code).await?;

    Ok(summaries
        .into_iter()
        .map(map_quarterly_summary_dto)
        .collect())
}

fn resolve_quarterly_year(input: Option<Year>) -> Result<Year, CommandError> {
    match input {
        Some(year) => Ok(year),
        None => Year::try_from(chrono::Local::now().year())
            .map_err(|e| CommandError::from(DomainError::validation(e.to_string()))),
    }
}

async fn resolve_quarterly_currency(
    app: tauri::AppHandle,
    currency: Option<String>,
) -> Result<String, CommandError> {
    if let Some(code) = currency {
        return Ok(code);
    }

    let settings = crate::settings::get_settings(app)
        .await
        .map_err(|e| CommandError::validation_field("currency", e))?;
    Ok(settings.currency)
}

async fn resolve_budget_currency(
    app: tauri::AppHandle,
    currency: Option<String>,
) -> Result<Currency, CommandError> {
    let code = match currency {
        Some(code) => code,
        None => {
            let settings = crate::settings::get_settings(app)
                .await
                .map_err(|e| CommandError::validation_field("currency", e))?;
            settings.currency
        }
    };

    Currency::from_code(&code)
        .map_err(|e| CommandError::validation_field("currency", e.to_string()))
}

// ---------------------------------------------------------------------------
// Tauri command wrappers – thin shims that delegate to inner functions
// ---------------------------------------------------------------------------

/// Tauri command to get the current budget configuration.
///
/// Returns `None` if no configuration has been set yet.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_budget_config(
    state: tauri::State<'_, AppState>,
) -> Result<Option<BudgetConfigDto>, CommandError> {
    get_budget_config_inner(&state).await
}

/// Tauri command to set or update the budget configuration.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_budget_config(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    args: SetBudgetConfigArgs,
) -> Result<BudgetConfigDto, CommandError> {
    let currency = resolve_budget_currency(app, args.currency.clone()).await?;
    set_budget_config_inner(&state, args, currency).await
}

// Additional command handlers will be implemented in later phases
// - get_budget_dashboard (Phase 5 - US3)
// - add_extra_budget (Phase 6 - US4)
// - remove_extra_budget (Phase 6 - US4)

/// Tauri command to get monthly budget records for a year.
///
/// Returns 12 monthly budget records with rollover calculations.
/// If year is not specified, uses the current year.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_monthly_budget_records(
    state: tauri::State<'_, AppState>,
    args: GetMonthlyBudgetRecordsArgs,
) -> Result<Vec<MonthlyBudgetRecordDto>, CommandError> {
    get_monthly_budget_records_inner(&state, args).await
}

/// Tauri command to get budget dashboard summary.
///
/// Returns dashboard data for widgets (donut, bar chart, heatmap).
/// Budget-specific fields will be None if budget is not configured, but spending data
/// will still be populated using the user's preferred currency from settings.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_budget_dashboard(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<BudgetDashboardSummary, CommandError> {
    let settings = crate::settings::get_settings(app)
        .await
        .map_err(|e| CommandError::validation_field("settings", e))?;
    get_budget_dashboard_inner(&state, &settings.currency).await
}

/// Tauri command to get the Finance page bootstrap payload.
///
/// Returns the config, dashboard summary, and selected-year monthly records in a single
/// response so the Finance page can hydrate without a request waterfall.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_budget_bootstrap(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    args: GetBudgetBootstrapArgs,
) -> Result<BudgetBootstrapDto, CommandError> {
    let settings = crate::settings::get_settings(app)
        .await
        .map_err(|e| CommandError::validation_field("settings", e))?;
    get_budget_bootstrap_inner(&state, args, &settings.currency).await
}

// Additional command handlers will be implemented in later phases:
// - get_quarterly_summaries (Phase 8 - US6)

/// Tauri command to add a one-time budget injection.
///
/// # Arguments
/// * `state` - App state for database access
/// * `args` - Arguments containing year, month, amount, and optional reason
///
/// # Returns
/// The created extra budget entry as a DTO.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_extra_budget(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    args: AddExtraBudgetArgs,
) -> Result<ExtraBudgetDto, CommandError> {
    let currency = resolve_budget_currency(app, args.currency.clone()).await?;
    add_extra_budget_inner(&state, args, currency).await
}

/// Tauri command to remove an extra budget entry.
///
/// # Arguments
/// * `state` - App state for database access
/// * `args` - Arguments containing the extra budget ID
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn remove_extra_budget(
    state: tauri::State<'_, AppState>,
    args: RemoveExtraBudgetArgs,
) -> Result<(), CommandError> {
    remove_extra_budget_inner(&state, args).await
}

/// Tauri command to get all extra budget entries for a specific year.
///
/// # Arguments
/// * `state` - App state for database access
/// * `args` - Arguments containing the year
///
/// # Returns
/// List of extra budget entries for the specified year.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_extra_budgets(
    state: tauri::State<'_, AppState>,
    args: GetExtraBudgetsArgs,
) -> Result<Vec<ExtraBudgetDto>, CommandError> {
    get_extra_budgets_inner(&state, args).await
}

/// Tauri command to get quarterly summaries with category breakdown.
///
/// # Arguments
/// * `state` - App state for database access
/// * `args` - Arguments containing year and optional currency
///
/// # Returns
/// List of quarterly summaries for the specified year, each with category breakdown.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_quarterly_summaries(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    args: GetQuarterlySummariesArgs,
) -> Result<Vec<QuarterlySummary>, CommandError> {
    let year = resolve_quarterly_year(args.year)?;
    let currency_code = resolve_quarterly_currency(app, args.currency).await?;
    get_quarterly_summaries_inner(&state, year, currency_code).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::domain::BudgetMode;
    use crate::budget::domain::monthly_budget_record::{MonthStatus, MonthlyBudgetRecord};
    use crate::core::domain::Currency;
    use crate::core::domain::calendar::{Month, Year};
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    async fn seed_budget_config(state: &AppState) {
        let currency = Currency::from_code("EUR").expect("valid currency");
        let args = SetBudgetConfigArgs {
            mode: BudgetMode::Yearly,
            base_amount: 120_000,
            currency: None,
        };

        let _ = set_budget_config_inner(state, args, currency)
            .await
            .expect("budget config should be created");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_budget_config_when_it_is_missing(pool: SqlitePool) {
        let state = app_state(pool);

        let config = get_budget_config_inner(&state)
            .await
            .expect("query should succeed");

        assert!(config.is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_the_mapped_budget_config_when_present(pool: SqlitePool) {
        let state = app_state(pool);
        seed_budget_config(&state).await;

        let config = get_budget_config_inner(&state)
            .await
            .expect("query should succeed")
            .expect("config should exist");

        assert!(matches!(config.mode, BudgetMode::Yearly));
        assert_eq!(config.base_amount, 120_000);
        assert_eq!(config.monthly_amount, 10_000);
        assert_eq!(config.yearly_amount, 120_000);
        assert_eq!(config.currency, Currency::EUR);
        assert_eq!(config.last_reset_year, chrono::Local::now().year());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_monthly_records_for_a_year_without_data(pool: SqlitePool) {
        let state = app_state(pool);
        let year = Year::try_from(2025).expect("valid year");
        seed_budget_config(&state).await;

        let records = get_monthly_budget_records_inner(
            &state,
            GetMonthlyBudgetRecordsArgs { year: Some(year) },
        )
        .await
        .expect("query should succeed");

        assert_eq!(records.len(), 12);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_empty_bootstrap_fields_without_a_budget_config(pool: SqlitePool) {
        let state = app_state(pool);
        let year = Year::try_from(2025).expect("valid year");

        let bootstrap =
            get_budget_bootstrap_inner(&state, GetBudgetBootstrapArgs { year: Some(year) }, "EUR")
                .await
                .expect("query should succeed");

        assert!(bootstrap.config.is_none());
        assert!(bootstrap.monthly_records.is_none());
        assert!(bootstrap.dashboard_summary.remaining_amount.is_none());
        assert!(bootstrap.dashboard_summary.remaining_percentage.is_none());
        assert!(bootstrap.dashboard_summary.total_available.is_none());
        assert_eq!(bootstrap.dashboard_summary.monthly_spending.len(), 12);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_empty_monthly_records_in_the_bootstrap_without_data(
        pool: SqlitePool,
    ) {
        let state = app_state(pool);
        let year = Year::try_from(2025).expect("valid year");
        seed_budget_config(&state).await;

        let bootstrap =
            get_budget_bootstrap_inner(&state, GetBudgetBootstrapArgs { year: Some(year) }, "EUR")
                .await
                .expect("query should succeed");

        assert!(bootstrap.config.is_some());
        assert!(matches!(bootstrap.monthly_records, Some(records) if records.len() == 12));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_dashboard_summary_without_a_budget_config(pool: SqlitePool) {
        let state = app_state(pool);

        let summary = get_budget_dashboard_inner(&state, "EUR")
            .await
            .expect("query should succeed");

        assert!(summary.remaining_amount.is_none());
        assert!(summary.remaining_percentage.is_none());
        assert!(summary.total_available.is_none());
        assert!(summary.monthly_goal.is_none());
        assert_eq!(summary.monthly_spending.len(), 12);
        assert!(!summary.quarterly_activity.is_empty());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_budget_values_in_the_dashboard_when_configured(pool: SqlitePool) {
        let state = app_state(pool);
        seed_budget_config(&state).await;

        let summary = get_budget_dashboard_inner(&state, "EUR")
            .await
            .expect("query should succeed");

        assert!(summary.remaining_amount.is_some());
        assert!(summary.remaining_percentage.is_some());
        assert!(summary.total_available.is_some());
        assert!(summary.monthly_goal.is_some());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_count_every_kind_of_purchase_in_dashboard_and_bootstrap(pool: SqlitePool) {
        for sql in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:acme', 'ACME', 'ACTIVE')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:acme:1', 'trn:manufacturer:acme', '1', 'NEUTRAL')",
            "INSERT INTO scenery_inventories (id, name) VALUES ('trn:scenery-inventory:1', 'Main')",
            "INSERT INTO scenery_purchases \
             (id, inventory_id, scenery_id, quantity, price_amount, price_currency, purchase_date) \
             VALUES ('trn:scenery-purchase:1', 'trn:scenery-inventory:1', 'trn:scenery:acme:1', 2, \
                     1500, 'EUR', date('now', 'localtime'))",
            "INSERT INTO spare_products (id, name, manufacturer_id, part_type, package_size) \
             VALUES ('trn:spare-product:1', 'Couplers', 'trn:manufacturer:acme', 'COUPLERS', 50)",
            "INSERT INTO spare_purchases \
             (id, spare_product_id, quantity, package_size, unit_price_amount, price_currency, \
              purchase_date) \
             VALUES ('trn:spare-purchase:1', 'trn:spare-product:1', 2, 50, 800, 'EUR', date('now', 'localtime'))",
            "INSERT INTO publications (id, type, language) VALUES ('trn:publication:1', 'BOOK', 'en')",
            "INSERT INTO publication_purchases \
             (publication_id, price_amount, price_currency, purchase_date) \
             VALUES ('trn:publication:1', 700, 'EUR', date('now', 'localtime'))",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }
        let state = app_state(pool);
        let without_budget = get_budget_dashboard_inner(&state, "EUR")
            .await
            .expect("query should succeed");
        seed_budget_config(&state).await;
        let bootstrap =
            get_budget_bootstrap_inner(&state, GetBudgetBootstrapArgs { year: None }, "EUR")
                .await
                .expect("query should succeed");

        for summary in [&without_budget, &bootstrap.dashboard_summary] {
            let spent: i64 = summary.monthly_spending.iter().map(|p| p.amount).sum();
            let accessories: i64 = summary
                .monthly_spending
                .iter()
                .map(|p| p.accessories_amount)
                .sum();
            let spare_parts: i64 = summary
                .monthly_spending
                .iter()
                .map(|p| p.spare_parts_amount)
                .sum();
            let publications: i64 = summary
                .monthly_spending
                .iter()
                .map(|p| p.publications_amount)
                .sum();
            assert_eq!(
                (spent, accessories, spare_parts, publications),
                (3_800, 1_500, 1_600, 700)
            );
        }

        let records = bootstrap.monthly_records.expect("records should exist");
        let record = records
            .iter()
            .find(|record| record.accessories_spend > 0)
            .expect("the month of the purchase should have accessories");
        assert_eq!(record.spare_parts_spend, 1_600);
        assert_eq!(record.publications_spend, 700);
        assert_eq!(record.actual_spend, 3_800);
        assert_eq!(record.remaining, record.available - 3_800);
        assert_eq!(
            bootstrap.dashboard_summary.remaining_amount,
            Some(record.remaining)
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_count_a_purchase_of_last_year_in_yearly_spending_only(pool: SqlitePool) {
        let last_year = chrono::Local::now().year() - 1;
        for sql in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:acme', 'ACME', 'ACTIVE')",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('trn:scenery:acme:1', 'trn:manufacturer:acme', '1', 'NEUTRAL')",
            "INSERT INTO scenery_inventories (id, name) VALUES ('trn:scenery-inventory:1', 'Main')",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }
        sqlx::query(
            "INSERT INTO scenery_purchases \
             (id, inventory_id, scenery_id, quantity, price_amount, price_currency, purchase_date) \
             VALUES ('trn:scenery-purchase:1', 'trn:scenery-inventory:1', 'trn:scenery:acme:1', 2, \
                     1500, 'EUR', ?1)",
        )
        .bind(format!("{last_year}-06-15"))
        .execute(&pool)
        .await
        .expect("seed");

        let summary = get_budget_dashboard_inner(&app_state(pool), "EUR")
            .await
            .expect("query should succeed");

        assert!(summary.monthly_spending.iter().all(|p| p.amount == 0));
        assert_eq!(summary.yearly_spending.len(), 5);
        let point = summary.yearly_spending.last().expect("five years");
        assert_eq!(
            (point.year, point.amount, point.accessories_amount),
            (last_year, 1_500, 1_500)
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_default_monthly_records_to_the_current_year(pool: SqlitePool) {
        let state = app_state(pool);
        seed_budget_config(&state).await;

        let records =
            get_monthly_budget_records_inner(&state, GetMonthlyBudgetRecordsArgs { year: None })
                .await
                .expect("query should succeed");

        assert_eq!(records.len(), 12);
        assert!(
            records
                .iter()
                .all(|record| record.year.value() == chrono::Local::now().year())
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_the_extra_budgets_of_the_requested_year(pool: SqlitePool) {
        let state = app_state(pool);
        seed_budget_config(&state).await;
        let currency = Currency::from_code("EUR").expect("valid currency");

        let entry = add_extra_budget_inner(
            &state,
            AddExtraBudgetArgs {
                year: Year::try_from(2025).expect("valid year"),
                month: Month::try_from(2).expect("valid month"),
                amount: 7_500,
                currency: None,
                reason: Some("Bonus".to_string()),
            },
            currency,
        )
        .await
        .expect("extra budget should be created");

        let entries = get_extra_budgets_inner(
            &state,
            GetExtraBudgetsArgs {
                year: Year::try_from(2025).expect("valid year"),
            },
        )
        .await
        .expect("query should succeed");

        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, entry.id);
        assert_eq!(entries[0].amount, 7_500);
        assert_eq!(entries[0].currency, Currency::EUR);
        assert_eq!(entries[0].reason.as_deref(), Some("Bonus"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_quarterly_summaries_for_a_year_without_data(pool: SqlitePool) {
        let state = app_state(pool);
        let year = Year::try_from(2025).expect("valid year");
        seed_budget_config(&state).await;

        let summaries = get_quarterly_summaries_inner(&state, year, "EUR".to_string())
            .await
            .expect("query should succeed");

        assert!(summaries.is_empty());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_an_invalid_extra_budget_id(pool: SqlitePool) {
        let state = app_state(pool);

        let result = remove_extra_budget_inner(
            &state,
            RemoveExtraBudgetArgs {
                id: "not-a-valid-id".to_string(),
            },
        )
        .await;

        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_remove_an_existing_extra_budget(pool: SqlitePool) {
        let state = app_state(pool);
        seed_budget_config(&state).await;

        let currency = Currency::from_code("EUR").expect("valid currency");
        let entry = add_extra_budget_inner(
            &state,
            AddExtraBudgetArgs {
                year: Year::try_from(2025).expect("valid year"),
                month: Month::try_from(1).expect("valid month"),
                amount: 5_000,
                currency: None,
                reason: Some("Test extra".to_string()),
            },
            currency,
        )
        .await
        .expect("extra budget should be created");

        remove_extra_budget_inner(
            &state,
            RemoveExtraBudgetArgs {
                id: entry.id.clone(),
            },
        )
        .await
        .expect("removal should succeed");

        let entries = get_extra_budgets_inner(
            &state,
            GetExtraBudgetsArgs {
                year: Year::try_from(2025).expect("valid year"),
            },
        )
        .await
        .expect("query should succeed");

        assert!(entries.into_iter().all(|item| item.id != entry.id));
    }

    #[test]
    fn it_should_prefer_an_explicit_quarterly_year() {
        let year = Year::try_from(2024).expect("valid year");
        let resolved = resolve_quarterly_year(Some(year)).expect("resolution should succeed");
        assert_eq!(resolved.value(), 2024);
    }

    #[test]
    fn it_should_default_the_quarterly_year_to_the_current_year() {
        let resolved = resolve_quarterly_year(None).expect("resolution should succeed");
        assert_eq!(resolved.value(), chrono::Local::now().year());
    }

    #[test]
    fn it_should_map_a_valid_monthly_budget_record() {
        let record = MonthlyBudgetRecord {
            year: 2026,
            month: 4,
            base_budget: 1_000,
            extra_budget: 200,
            actual_spend: 300,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 100,
            rollover_out: 1_000,
            status: MonthStatus::InProgress,
            currency: Currency::EUR,
        };

        let dto = map_monthly_budget_record_dto(record).expect("mapping should succeed");

        assert_eq!(dto.year, Year::try_from(2026).expect("valid year"));
        assert_eq!(dto.month, Month::try_from(4).expect("valid month"));
        assert_eq!(dto.available, 1_300);
        assert_eq!(dto.remaining, 1_000);
        assert_eq!(dto.status, "IN_PROGRESS");
    }

    #[test]
    fn it_should_return_a_validation_error_for_an_invalid_record_year() {
        let record = MonthlyBudgetRecord {
            year: 99999,
            month: 1,
            base_budget: 100,
            extra_budget: 0,
            actual_spend: 0,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 0,
            rollover_out: 100,
            status: MonthStatus::Projected,
            currency: Currency::EUR,
        };

        let result = map_monthly_budget_record_dto(record);
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[test]
    fn it_should_return_a_validation_error_for_an_invalid_record_month() {
        let record = MonthlyBudgetRecord {
            year: 2026,
            month: 13,
            base_budget: 100,
            extra_budget: 0,
            actual_spend: 0,
            accessories_spend: 0,
            decoders_spend: 0,
            spare_parts_spend: 0,
            publications_spend: 0,
            rollover_in: 0,
            rollover_out: 100,
            status: MonthStatus::Projected,
            currency: Currency::EUR,
        };

        let result = map_monthly_budget_record_dto(record);
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[test]
    fn it_should_map_the_total_and_category_breakdown_of_a_quarter() {
        use crate::budget::domain::SpendingCategory;
        use crate::budget::domain::dashboard::BudgetQuarter;

        let summary = crate::budget::domain::quarterly_summary::QuarterlySummary::new(
            2026,
            BudgetQuarter::Q2,
            vec![
                crate::budget::domain::quarterly_summary::CategorySpending {
                    category: SpendingCategory::Locomotives,
                    amount: MonetaryAmount::new(3_000, Currency::EUR),
                    percentage: 60.0,
                },
                crate::budget::domain::quarterly_summary::CategorySpending {
                    category: SpendingCategory::Accessories,
                    amount: MonetaryAmount::new(2_000, Currency::EUR),
                    percentage: 40.0,
                },
            ],
        );

        let dto = map_quarterly_summary_dto(summary);

        assert_eq!(dto.year, 2026);
        assert!(matches!(
            dto.quarter,
            crate::budget::interface::command_args::BudgetQuarter::Q2
        ));
        assert_eq!(dto.total_spending.amount, 5_000);
        assert_eq!(dto.total_spending.currency, Currency::EUR);
        assert_eq!(dto.category_breakdown.len(), 2);
        assert_eq!(dto.category_breakdown[0].amount.amount, 3_000);
        assert_eq!(dto.category_breakdown[1].amount.amount, 2_000);
        assert_eq!(
            dto.category_breakdown[1].category,
            SpendingCategory::Accessories
        );
    }
}
