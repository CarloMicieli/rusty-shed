use crate::budget::domain::BudgetConfiguration;
use crate::budget::domain::BudgetUowExt;
use crate::budget::domain::Spending;
use crate::budget::domain::dashboard::{
    BudgetDashboardSummary, BudgetQuarter, MonthlySpendingPoint, QuarterlyActivityPoint,
    SpendingLevel, YearlySpendingPoint,
};
use crate::budget::domain::monthly_budget_record::{MonthStatus, MonthlyBudgetRecord};
use crate::core::domain::calendar::Year;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use chrono::{Datelike, Local, NaiveDate};

/// How many years before the current one the yearly spending covers.
const PREVIOUS_YEARS: i32 = 5;

/// Aggregate result for the Finance page bootstrap request.
#[derive(Debug, Clone)]
pub struct BudgetBootstrapData {
    /// The budget configuration, if set.
    /// This is needed to interpret the monthly records and dashboard summary,
    /// but may be `None` if no budget has been configured yet.
    pub config: Option<BudgetConfiguration>,
    /// The budget dashboard summary, which includes:
    /// - Remaining budget for the current month (if budget configured)
    /// - 12-month monthly spending points (always populated, using user currency if no budget configured)
    /// - 5-year quarterly activity points (always populated, using user currency if no budget configured)
    pub dashboard_summary: BudgetDashboardSummary,
    /// What the budget of the requested year was, or `None` if it had none
    pub yearly_budget: Option<i64>,
    /// The months of the requested year. Without a budget they have only what was spent.
    pub monthly_records: Vec<MonthlyBudgetRecord>,
    /// The years with purchases, newest first
    pub spending_years: Vec<i32>,
}

/// Get budget dashboard summary for widgets.
///
/// This function aggregates:
/// - Current month remaining budget (donut chart)
/// - 12-month spending data (bar chart)
/// - Spending of the previous five years (stacked bar chart)
/// - 5-year quarterly activity (heatmap)
///
/// # Arguments
/// * `unit_of_work` - Unit of work for database access
/// * `user_currency` - User's preferred currency code from settings (used when no budget configured)
///
/// # Returns
/// A `BudgetDashboardSummary` with spending data always populated. Budget-specific fields
/// (remaining_amount, remaining_percentage, total_available, monthly_goal) are Some() if
/// budget is configured, None otherwise.
pub async fn get_budget_dashboard<U>(
    unit_of_work: &mut U,
    user_currency: &str,
) -> Result<BudgetDashboardSummary, DomainError>
where
    U: BudgetUowExt + Send,
{
    let config = get_budget_config(unit_of_work).await?;
    let today = Local::now().date_naive();
    get_budget_dashboard_with_context(unit_of_work, today, user_currency, config.as_ref(), None)
        .await
}

/// Get the combined Finance page bootstrap payload.
///
/// This query shares one unit-of-work and computes the current dashboard summary and the
/// requested year's monthly records from the same budget configuration lookup.
pub async fn get_budget_bootstrap<U>(
    unit_of_work: &mut U,
    year: Year,
    user_currency: &str,
) -> Result<BudgetBootstrapData, DomainError>
where
    U: BudgetUowExt + Send,
{
    let config = get_budget_config(unit_of_work).await?;
    let today = Local::now().date_naive();
    let current_year = today.year();

    let (currency, currency_code) = resolve_dashboard_currency(config.as_ref(), user_currency);
    let budget = config
        .as_ref()
        .and_then(|config| config.for_year(year.value()));
    let monthly_records =
        get_monthly_records(unit_of_work, year, budget.as_ref(), currency).await?;

    let dashboard_summary = get_budget_dashboard_with_context(
        unit_of_work,
        today,
        user_currency,
        config.as_ref(),
        (year.value() == current_year).then_some(monthly_records.as_slice()),
    )
    .await?;

    let spending_years = unit_of_work
        .budget_repo()
        .get_spending_years(currency_code)
        .await?;

    Ok(BudgetBootstrapData {
        yearly_budget: budget.map(|budget| budget.yearly_amount()),
        config,
        dashboard_summary,
        monthly_records,
        spending_years,
    })
}

/// Returns the budget configuration (eg, the budget mode and base amount) if set, or None if no budget configured.
async fn get_budget_config<U>(
    unit_of_work: &mut U,
) -> Result<Option<BudgetConfiguration>, DomainError>
where
    U: BudgetUowExt + Send,
{
    let mut repo = unit_of_work.budget_repo();
    repo.get_config().await
}

/// The months of a year, against the budget the year had, if any
async fn get_monthly_records<U>(
    unit_of_work: &mut U,
    year: Year,
    budget: Option<&BudgetConfiguration>,
    currency: Currency,
) -> Result<Vec<MonthlyBudgetRecord>, DomainError>
where
    U: BudgetUowExt + Send,
{
    let monthly_spending =
        get_monthly_spending_totals(unit_of_work, year.value(), currency.to_code()).await?;
    // There is nothing to add them to without a budget
    let extra_totals = match budget {
        Some(_) => get_extra_budget_totals(unit_of_work, year.value(), currency).await?,
        None => [0; 12],
    };

    Ok(build_monthly_budget_records(
        year,
        budget,
        currency,
        monthly_spending,
        extra_totals,
    ))
}

/// Returns the monthly spending by month for the given `year`
async fn get_monthly_spending_totals<U>(
    unit_of_work: &mut U,
    year: i32,
    currency_code: &str,
) -> Result<[Spending; 12], DomainError>
where
    U: BudgetUowExt + Send,
{
    let monthly_spending = {
        let mut repo = unit_of_work.budget_repo();
        repo.get_monthly_spending(year, currency_code).await?
    };

    let mut spending_totals = [Spending::default(); 12];
    for (month, spending) in monthly_spending {
        if let Some(total) = spending_totals.get_mut((month.saturating_sub(1)) as usize) {
            *total = spending;
        }
    }

    Ok(spending_totals)
}

/// Returns the extra budgets by month for the given `year`, aggregated into totals per month.
///
/// Like the spending, only the amounts in the currency of the budget count.
async fn get_extra_budget_totals<U>(
    unit_of_work: &mut U,
    year: i32,
    currency: Currency,
) -> Result<[i64; 12], DomainError>
where
    U: BudgetUowExt + Send,
{
    let extra_budgets = {
        let mut repo = unit_of_work.budget_repo();
        repo.get_extra_budgets(year).await?
    };

    let mut extra_totals = [0i64; 12];
    for extra in extra_budgets
        .into_iter()
        .filter(|extra| extra.amount.currency == currency)
    {
        let month_index = (extra.month.value().saturating_sub(1)) as usize;
        if let Some(total) = extra_totals.get_mut(month_index) {
            *total += extra.amount.amount;
        }
    }

    Ok(extra_totals)
}

fn build_monthly_budget_records(
    year: Year,
    budget: Option<&BudgetConfiguration>,
    currency: Currency,
    monthly_spending: [Spending; 12],
    extra_totals: [i64; 12],
) -> Vec<MonthlyBudgetRecord> {
    let today = Local::now().date_naive();
    let current_year = today.year();
    let current_month = today.month() as u8;
    let mut records = Vec::with_capacity(12);
    let mut rollover = 0;

    for month in 1..=12 {
        let index = (month - 1) as usize;
        let spending = monthly_spending[index];
        let actual_spend = spending.total();
        let extra = extra_totals[index];
        let base_budget = budget.map_or(0, |budget| budget.amount_for_month(month));

        let status = if year.value() > current_year
            || (year.value() == current_year && month > current_month)
        {
            MonthStatus::Projected
        } else if year.value() == current_year && month == current_month {
            MonthStatus::InProgress
        } else {
            MonthStatus::Completed
        };

        let available = base_budget + extra + rollover;
        let remaining = available - actual_spend;
        let rollover_out = if remaining > 0 { remaining } else { 0 };

        records.push(MonthlyBudgetRecord {
            year: year.value(),
            month,
            base_budget,
            extra_budget: extra,
            actual_spend,
            accessories_spend: spending.accessories,
            decoders_spend: spending.decoders,
            spare_parts_spend: spending.spare_parts,
            publications_spend: spending.publications,
            rollover_in: rollover,
            rollover_out,
            status,
            currency,
        });

        rollover = rollover_out;
    }

    records
}

fn resolve_dashboard_currency<'a>(
    config: Option<&BudgetConfiguration>,
    user_currency: &'a str,
) -> (Currency, &'a str) {
    let currency_code = config
        .map(|c| c.base_amount.currency.to_code())
        .unwrap_or(user_currency);

    let currency = config
        .map(|c| c.base_amount.currency)
        .unwrap_or_else(|| Currency::from_code(user_currency).unwrap_or(Currency::EUR));

    (currency, currency_code)
}

fn build_monthly_spending_points(
    currency: Currency,
    current_year: i32,
    all_spending: &[(i32, i32, Spending)],
    current_year_records: Option<&[MonthlyBudgetRecord]>,
) -> Vec<MonthlySpendingPoint> {
    let mut monthly_totals = [Spending::default(); 12];

    if let Some(records) = current_year_records {
        for record in records {
            monthly_totals[(record.month - 1) as usize] = Spending::new(
                record.actual_spend
                    - record.accessories_spend
                    - record.decoders_spend
                    - record.spare_parts_spend
                    - record.publications_spend,
                record.accessories_spend,
                record.decoders_spend,
            )
            .with_spare_parts(record.spare_parts_spend)
            .with_publications(record.publications_spend);
        }
    } else {
        for &(year, month, spending) in all_spending {
            if year != current_year {
                continue;
            }

            if let Some(total) = monthly_totals.get_mut((month.saturating_sub(1)) as usize) {
                *total = spending;
            }
        }
    }

    monthly_totals
        .into_iter()
        .enumerate()
        .map(|(index, spending)| MonthlySpendingPoint {
            month: (index + 1) as u8,
            amount: spending.total(),
            accessories_amount: spending.accessories,
            decoders_amount: spending.decoders,
            spare_parts_amount: spending.spare_parts,
            publications_amount: spending.publications,
            currency,
        })
        .collect()
}

/// The spending of the five years before the current one, newest first. Years without
/// purchases are included, with nothing spent.
fn build_yearly_spending_points(
    currency: Currency,
    current_year: i32,
    all_spending: &[(i32, i32, Spending)],
) -> Vec<YearlySpendingPoint> {
    (current_year - PREVIOUS_YEARS..current_year)
        .rev()
        .map(|year| {
            let spending: Spending = all_spending
                .iter()
                .filter(|(spending_year, _, _)| *spending_year == year)
                .map(|(_, _, month)| *month)
                .sum();

            YearlySpendingPoint {
                year,
                amount: spending.total(),
                accessories_amount: spending.accessories,
                decoders_amount: spending.decoders,
                spare_parts_amount: spending.spare_parts,
                publications_amount: spending.publications,
                currency,
            }
        })
        .collect()
}

fn build_quarterly_activity_points(
    start_year: i32,
    current_year: i32,
    all_spending: &[(i32, i32, Spending)],
) -> Vec<QuarterlyActivityPoint> {
    let year_count = (current_year - start_year + 1) as usize;
    let mut quarter_totals = vec![[0i64; 4]; year_count];

    for &(year, month, spending) in all_spending {
        if !(start_year..=current_year).contains(&year) {
            continue;
        }

        let year_index = (year - start_year) as usize;
        let quarter_index = (BudgetQuarter::from_month(month as u8).number() - 1) as usize;
        quarter_totals[year_index][quarter_index] += spending.total();
    }

    let mut quarterly_activity = Vec::with_capacity(year_count * 4);
    for (year_index, totals) in quarter_totals.into_iter().enumerate() {
        let year = start_year + year_index as i32;
        let max_quarter = totals.iter().copied().max().unwrap_or(0);

        for (quarter_index, total) in totals.into_iter().enumerate() {
            let percentage = if max_quarter > 0 {
                (total as f64 / max_quarter as f64) * 100.0
            } else {
                0.0
            };

            quarterly_activity.push(QuarterlyActivityPoint {
                year,
                quarter: match quarter_index {
                    0 => BudgetQuarter::Q1,
                    1 => BudgetQuarter::Q2,
                    2 => BudgetQuarter::Q3,
                    _ => BudgetQuarter::Q4,
                },
                spending_level: SpendingLevel::from_percentage(percentage),
                amount: total,
            });
        }
    }

    quarterly_activity
}

async fn get_budget_dashboard_with_context<U>(
    unit_of_work: &mut U,
    today: NaiveDate,
    user_currency: &str,
    config: Option<&BudgetConfiguration>,
    current_year_records: Option<&[MonthlyBudgetRecord]>,
) -> Result<BudgetDashboardSummary, DomainError>
where
    U: BudgetUowExt + Send,
{
    let current_year = today.year();
    let current_month = today.month() as u8;
    let (currency, currency_code) = resolve_dashboard_currency(config, user_currency);

    let activity_start_year = current_year - 4;
    let all_spending = {
        let mut repo = unit_of_work.budget_repo();
        repo.get_multi_year_monthly_spending(
            current_year - PREVIOUS_YEARS,
            current_year,
            currency_code,
        )
        .await?
    };

    let budget = config.and_then(|config| config.for_year(current_year));
    let owned_current_year_records = match &budget {
        Some(budget) if current_year_records.is_none() => {
            let year =
                Year::try_from(current_year).map_err(|e| DomainError::validation(e.to_string()))?;
            Some(get_monthly_records(unit_of_work, year, Some(budget), currency).await?)
        }
        _ => None,
    };

    let current_year_records = current_year_records.or(owned_current_year_records.as_deref());

    let (remaining_amount, remaining_percentage, total_available, monthly_goal) =
        if let (Some(budget), Some(records)) = (&budget, current_year_records) {
            let current_record = records
                .iter()
                .find(|record| record.month == current_month)
                .ok_or_else(|| {
                    DomainError::business_rule(
                        RefusalReason::Other,
                        "Current month record not found".to_string(),
                    )
                })?;

            (
                Some(current_record.remaining()),
                Some(current_record.remaining_percentage()),
                Some(current_record.available()),
                Some(budget.amount_for_month(current_month)),
            )
        } else {
            (None, None, None, None)
        };

    Ok(BudgetDashboardSummary {
        remaining_amount,
        remaining_percentage,
        total_available,
        currency,
        monthly_spending: build_monthly_spending_points(
            currency,
            current_year,
            &all_spending,
            current_year_records,
        ),
        yearly_spending: build_yearly_spending_points(currency, current_year, &all_spending),
        monthly_goal,
        quarterly_activity: build_quarterly_activity_points(
            activity_start_year,
            current_year,
            &all_spending,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::application::testing::{
        FakeBudgetUow, sample_budget_config, sample_extra_budget_entry,
    };
    use crate::budget::domain::repository::MockBudgetRepository;
    use crate::core::domain::calendar::Year;
    use pretty_assertions::assert_eq;

    /// Helper: a mock that returns empty spending and empty extra budget.
    fn mock_empty_spending() -> MockBudgetRepository {
        let mut m = MockBudgetRepository::new();
        m.expect_get_monthly_spending()
            .once()
            .returning(|_, _| Ok(vec![]));
        m
    }

    fn mock_empty_extra_budgets() -> MockBudgetRepository {
        let mut m = MockBudgetRepository::new();
        m.expect_get_extra_budgets()
            .once()
            .returning(|_| Ok(vec![]));
        m
    }

    async fn get_monthly_budget_records<U>(
        unit_of_work: &mut U,
        year: Year,
    ) -> Result<Vec<MonthlyBudgetRecord>, DomainError>
    where
        U: BudgetUowExt + Send,
    {
        let config = get_budget_config(unit_of_work)
            .await?
            .expect("a budget is configured");
        let currency = config.base_amount.currency;
        get_monthly_records(unit_of_work, year, Some(&config), currency).await
    }

    fn mock_spending_years() -> MockBudgetRepository {
        let mut mock = MockBudgetRepository::new();
        mock.expect_get_spending_years()
            .withf(|currency| currency == "EUR")
            .once()
            .returning(|_| Ok(vec![2025, 2005]));
        mock
    }

    #[tokio::test]
    async fn it_should_return_12_monthly_records() {
        let config = sample_budget_config();

        let mut mock_get = MockBudgetRepository::new();
        mock_get
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config.clone())));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_empty_spending())
            .with_repo(mock_empty_extra_budgets());

        let year = Year::try_from(2025).unwrap();

        let result = get_monthly_budget_records(&mut uow, year).await;

        assert!(result.is_ok(), "Expected Ok, got: {:?}", result);
        let records = result.unwrap();
        assert_eq!(records.len(), 12, "Expected 12 monthly records");
    }

    #[tokio::test]
    async fn it_should_return_all_12_months_numbered_correctly() {
        let config = sample_budget_config();

        let mut mock_get = MockBudgetRepository::new();
        mock_get
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config.clone())));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_empty_spending())
            .with_repo(mock_empty_extra_budgets());

        let year = Year::try_from(2025).unwrap();
        let records = get_monthly_budget_records(&mut uow, year)
            .await
            .expect("expected Ok");

        for (i, record) in records.iter().enumerate() {
            assert_eq!(
                record.month,
                (i + 1) as u8,
                "Month at index {i} should be {}",
                i + 1
            );
            assert_eq!(record.year, 2025);
        }
    }

    #[tokio::test]
    async fn it_should_return_only_the_spending_when_no_config() {
        let mut mock_get_config = MockBudgetRepository::new();
        mock_get_config
            .expect_get_config()
            .once()
            .returning(|| Ok(None));

        let mut mock_spending = MockBudgetRepository::new();
        mock_spending
            .expect_get_monthly_spending()
            .once()
            .returning(|_, _| Ok(vec![(2, Spending::new(700, 0, 0))]));

        let mut mock_dashboard_spending = MockBudgetRepository::new();
        mock_dashboard_spending
            .expect_get_multi_year_monthly_spending()
            .once()
            .returning(|_, _, _| Ok(vec![]));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get_config)
            .with_repo(mock_spending)
            .with_repo(mock_dashboard_spending)
            .with_repo(mock_spending_years());

        let year = Year::try_from(Local::now().year()).expect("valid current year");
        let result = get_budget_bootstrap(&mut uow, year, "EUR")
            .await
            .expect("bootstrap query should succeed");

        assert!(result.config.is_none());
        assert_eq!(result.yearly_budget, None);
        assert_eq!(result.monthly_records.len(), 12);
        assert_eq!(result.monthly_records[1].actual_spend, 700);
        assert_eq!(result.dashboard_summary.monthly_spending.len(), 12);
    }

    #[tokio::test]
    async fn it_should_include_extra_budget_in_monthly_records() {
        let config = sample_budget_config();

        let mut mock_get = MockBudgetRepository::new();
        mock_get
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config.clone())));

        let mut mock_spending = MockBudgetRepository::new();
        mock_spending
            .expect_get_monthly_spending()
            .once()
            .returning(|_, _| Ok(vec![]));

        let extra_entry = sample_extra_budget_entry();
        let expected_extra_month = extra_entry.month.value() as usize;
        let expected_extra_amount = extra_entry.amount.amount;

        let mut mock_extra = MockBudgetRepository::new();
        mock_extra
            .expect_get_extra_budgets()
            .once()
            .returning(move |_| Ok(vec![extra_entry.clone()]));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_spending)
            .with_repo(mock_extra);

        let year = Year::try_from(2026).expect("valid year");
        let records = get_monthly_budget_records(&mut uow, year)
            .await
            .expect("monthly query should succeed");

        assert_eq!(records.len(), 12);
        assert_eq!(
            records[expected_extra_month - 1].extra_budget,
            expected_extra_amount
        );
    }

    #[tokio::test]
    async fn it_should_count_accessories_and_decoders_against_the_budget_and_the_rollover() {
        let config = sample_budget_config();
        let base = config.monthly_amount();

        let mut mock_get = MockBudgetRepository::new();
        mock_get
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config.clone())));

        let mut mock_spending = MockBudgetRepository::new();
        mock_spending
            .expect_get_monthly_spending()
            .once()
            .returning(|_, _| {
                Ok(vec![
                    (1, Spending::new(250, 150, 50).with_spare_parts(50)),
                    (2, Spending::new(0, 50, 0)),
                ])
            });

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_spending)
            .with_repo(mock_empty_extra_budgets());

        let year = Year::try_from(2026).expect("valid year");
        let records = get_monthly_budget_records(&mut uow, year)
            .await
            .expect("monthly query should succeed");

        assert_eq!(records[0].actual_spend, 500);
        assert_eq!(records[0].accessories_spend, 150);
        assert_eq!(records[0].decoders_spend, 50);
        assert_eq!(records[0].spare_parts_spend, 50);
        assert_eq!(records[0].remaining(), base - 500);
        assert_eq!(records[0].rollover_out, base - 500);
        assert_eq!(records[1].rollover_in, base - 500);
        assert_eq!(records[1].actual_spend, 50);
        assert_eq!(records[1].remaining(), 2 * base - 550);
        assert_eq!(records[2].accessories_spend, 0);
    }

    #[test]
    fn it_should_include_accessories_and_decoders_in_chart_and_heatmap() {
        let spending = [
            (2026, 1, Spending::new(100, 40, 0)),
            (2026, 3, Spending::new(0, 35, 25)),
        ];

        let points = build_monthly_spending_points(Currency::EUR, 2026, &spending, None);
        assert_eq!((points[0].amount, points[0].accessories_amount), (140, 40));
        assert_eq!((points[2].amount, points[2].accessories_amount), (60, 35));
        assert_eq!(points[2].decoders_amount, 25);

        let quarters = build_quarterly_activity_points(2026, 2026, &spending);
        assert_eq!(quarters[0].amount, 200);
    }

    #[test]
    fn it_should_count_every_kind_of_product_in_the_yearly_spending() {
        let may = Spending::new(1_000, 200, 30)
            .with_spare_parts(4)
            .with_publications(300_000);
        let june = Spending::default().with_spare_parts(6);

        let points =
            build_yearly_spending_points(Currency::EUR, 2026, &[(2025, 5, may), (2025, 6, june)]);

        let year = points.first().expect("the previous year");
        assert_eq!(year.year, 2025);
        assert_eq!(year.amount, 301_240);
        assert_eq!(year.accessories_amount, 200);
        assert_eq!(year.decoders_amount, 30);
        assert_eq!(year.spare_parts_amount, 10);
        assert_eq!(year.publications_amount, 300_000);
    }

    #[test]
    fn it_should_cover_the_five_years_before_the_current_one_newest_first() {
        let spending = [
            (2020, 12, Spending::new(999, 0, 0)),
            (2021, 1, Spending::new(100, 0, 0)),
            (2024, 2, Spending::new(200, 30, 5)),
            (2024, 11, Spending::new(50, 10, 15)),
            (2026, 1, Spending::new(999, 0, 0)),
        ];

        let points: Vec<_> = build_yearly_spending_points(Currency::EUR, 2026, &spending)
            .into_iter()
            .map(|p| (p.year, p.amount, p.accessories_amount, p.decoders_amount))
            .collect();

        assert_eq!(
            points,
            [
                (2025, 0, 0, 0),
                (2024, 310, 40, 20),
                (2023, 0, 0, 0),
                (2022, 0, 0, 0),
                (2021, 100, 0, 0),
            ]
        );
    }

    #[tokio::test]
    async fn it_should_leave_out_extra_budgets_in_another_currency() {
        let config = sample_budget_config();
        let mut mock_get = MockBudgetRepository::new();
        mock_get
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config.clone())));

        let mut mock_spending = MockBudgetRepository::new();
        mock_spending
            .expect_get_monthly_spending()
            .once()
            .returning(|_, _| Ok(vec![]));

        let extra = sample_extra_budget_entry();
        let month = extra.month.value() as usize;
        let expected = extra.amount.amount;
        let mut foreign = sample_extra_budget_entry();
        foreign.amount.currency = Currency::USD;

        let mut mock_extra = MockBudgetRepository::new();
        mock_extra
            .expect_get_extra_budgets()
            .once()
            .returning(move |_| Ok(vec![extra.clone(), foreign.clone()]));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_spending)
            .with_repo(mock_extra);

        let year = Year::try_from(2026).expect("valid year");
        let records = get_monthly_budget_records(&mut uow, year)
            .await
            .expect("monthly query should succeed");

        assert_eq!(records[month - 1].extra_budget, expected);
    }

    #[tokio::test]
    async fn it_should_call_dashboard_wrapper_and_return_twelve_points_without_budget() {
        let mut mock_get = MockBudgetRepository::new();
        mock_get.expect_get_config().once().returning(|| Ok(None));

        let mut mock_spending = MockBudgetRepository::new();
        mock_spending
            .expect_get_multi_year_monthly_spending()
            .once()
            .returning(|_, _, _| Ok(vec![]));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_spending);

        let result = get_budget_dashboard(&mut uow, "EUR")
            .await
            .expect("expected dashboard summary");

        assert_eq!(result.currency, crate::core::domain::Currency::EUR);
        assert_eq!(result.monthly_spending.len(), 12);
        assert!(result.remaining_amount.is_none());
        assert!(result.monthly_goal.is_none());
    }

    #[tokio::test]
    async fn it_should_fallback_to_eur_currency_when_user_currency_is_invalid_and_no_config() {
        let mut mock_get = MockBudgetRepository::new();
        mock_get.expect_get_config().once().returning(|| Ok(None));

        let mut mock_spending = MockBudgetRepository::new();
        mock_spending
            .expect_get_multi_year_monthly_spending()
            .once()
            .returning(|_, _, _| Ok(vec![]));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_spending);

        let summary = get_budget_dashboard(&mut uow, "INVALID")
            .await
            .expect("expected dashboard summary with fallback currency");

        assert_eq!(summary.currency, crate::core::domain::Currency::EUR);
        assert_eq!(summary.monthly_spending.len(), 12);
        assert!(
            summary
                .monthly_spending
                .iter()
                .all(|point| point.currency == crate::core::domain::Currency::EUR)
        );
    }

    #[tokio::test]
    async fn it_should_calculate_rollover_chain() {
        // Arrange – base budget = 100_000 per month, no extra, spending in Jan = 60_000
        // → rollover Jan→Feb = 40_000
        use crate::budget::domain::BudgetMode;
        use crate::core::domain::Currency;
        use crate::core::domain::monetary_amount::MonetaryAmount;

        let config = crate::budget::domain::BudgetConfiguration::new(
            BudgetMode::Monthly,
            MonetaryAmount::new(100_000, Currency::EUR),
        )
        .expect("test: valid config");

        let mut mock_get = MockBudgetRepository::new();
        let config_clone = config.clone();
        mock_get
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config_clone.clone())));

        // January spending = 60_000 (month 1)
        let mut mock_spending = MockBudgetRepository::new();
        mock_spending
            .expect_get_monthly_spending()
            .once()
            .returning(|_, _| Ok(vec![(1, Spending::new(60_000, 0, 0))]));

        let mut mock_extra = MockBudgetRepository::new();
        mock_extra
            .expect_get_extra_budgets()
            .once()
            .returning(|_| Ok(vec![]));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get)
            .with_repo(mock_spending)
            .with_repo(mock_extra);

        let year = Year::try_from(2020).unwrap(); // past year → all Completed

        let records = get_monthly_budget_records(&mut uow, year)
            .await
            .expect("expected Ok");

        // January: available 100_000, spent 60_000, rollover_out 40_000
        let jan = &records[0];
        assert_eq!(jan.month, 1);
        assert_eq!(jan.actual_spend, 60_000);
        assert_eq!(jan.rollover_out, 40_000);

        // February: rollover_in should be the Jan rollover_out
        let feb = &records[1];
        assert_eq!(feb.month, 2);
        assert_eq!(feb.rollover_in, 40_000);
        assert_eq!(feb.base_budget, 100_000);
    }

    #[tokio::test]
    async fn it_should_return_budget_bootstrap_without_duplicate_year_records_query() {
        let config = sample_budget_config();

        let mut mock_get_config = MockBudgetRepository::new();
        mock_get_config
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config.clone())));

        let mut mock_dashboard_spending = MockBudgetRepository::new();
        mock_dashboard_spending
            .expect_get_multi_year_monthly_spending()
            .once()
            .returning(|_, _, _| Ok(vec![]));

        let mut mock_current_year_spending = MockBudgetRepository::new();
        mock_current_year_spending
            .expect_get_monthly_spending()
            .once()
            .returning(|_, _| Ok(vec![]));

        let mut mock_current_year_extra = MockBudgetRepository::new();
        mock_current_year_extra
            .expect_get_extra_budgets()
            .once()
            .returning(|_| Ok(vec![]));

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get_config)
            .with_repo(mock_current_year_spending)
            .with_repo(mock_current_year_extra)
            .with_repo(mock_dashboard_spending)
            .with_repo(mock_spending_years());

        let year = Year::try_from(Local::now().year()).unwrap();

        let result = get_budget_bootstrap(&mut uow, year, "EUR")
            .await
            .expect("expected bootstrap query to succeed");

        assert!(result.config.is_some());
        assert_eq!(result.yearly_budget, Some(1_200_000));
        assert_eq!(result.monthly_records.len(), 12);
        assert_eq!(result.dashboard_summary.monthly_spending.len(), 12);
    }

    #[tokio::test]
    async fn it_should_fetch_current_year_records_separately_when_bootstrap_year_is_not_current() {
        let mut config = sample_budget_config();
        config.years[0].first_year -= 1;

        let mut mock_get_config = MockBudgetRepository::new();
        mock_get_config
            .expect_get_config()
            .once()
            .returning(move || Ok(Some(config.clone())));

        let requested_year = Local::now().year() - 1;

        let mut mock_requested_year_spending = MockBudgetRepository::new();
        mock_requested_year_spending
            .expect_get_monthly_spending()
            .once()
            .returning(move |year, _| {
                assert_eq!(year, requested_year);
                Ok(vec![(1, Spending::new(4_000, 0, 0))])
            });

        let mut mock_requested_year_extra = MockBudgetRepository::new();
        mock_requested_year_extra
            .expect_get_extra_budgets()
            .once()
            .returning(move |year| {
                assert_eq!(year, requested_year);
                Ok(vec![])
            });

        let mut mock_dashboard_spending = MockBudgetRepository::new();
        mock_dashboard_spending
            .expect_get_multi_year_monthly_spending()
            .once()
            .returning(|_, _, _| Ok(vec![]));

        let current_year = Local::now().year();

        let mut mock_current_year_spending = MockBudgetRepository::new();
        mock_current_year_spending
            .expect_get_monthly_spending()
            .once()
            .returning(move |year, _| {
                assert_eq!(year, current_year);
                Ok(vec![(1, Spending::new(2_500, 0, 0))])
            });

        let mut mock_current_year_extra = MockBudgetRepository::new();
        mock_current_year_extra
            .expect_get_extra_budgets()
            .once()
            .returning(move |year| {
                assert_eq!(year, current_year);
                Ok(vec![])
            });

        let mut uow = FakeBudgetUow::new()
            .with_repo(mock_get_config)
            .with_repo(mock_requested_year_spending)
            .with_repo(mock_requested_year_extra)
            .with_repo(mock_dashboard_spending)
            .with_repo(mock_current_year_spending)
            .with_repo(mock_current_year_extra)
            .with_repo(mock_spending_years());

        let year = Year::try_from(requested_year).expect("valid test year");

        let result = get_budget_bootstrap(&mut uow, year, "EUR")
            .await
            .expect("expected bootstrap query to succeed");

        assert!(result.config.is_some());
        assert_eq!(result.monthly_records.len(), 12);
        assert_eq!(result.yearly_budget, Some(1_200_000));
        assert_eq!(result.spending_years, [2025, 2005]);
    }

    mod get_budget_dashboard_with_context_tests {
        use super::*;
        use crate::budget::BudgetMode;
        use crate::core::domain::{Currency, MonetaryAmount};
        use mockall::predicate::*;
        use pretty_assertions::assert_eq;

        #[tokio::test]
        async fn it_should_calculate_the_remaining_values() {
            let mut mock_repo = MockBudgetRepository::new();
            mock_repo
                .expect_get_multi_year_monthly_spending()
                .with(eq(2021), eq(2026), eq("USD"))
                .times(1)
                .returning(|_, _, _| Ok(vec![]));

            let mut uow = FakeBudgetUow::new().with_repo(mock_repo);

            let today = NaiveDate::from_ymd_opt(2026, 4, 15).unwrap();
            let user_currency = "USD";

            let amount = MonetaryAmount::new(1000, Currency::USD);
            let mut config =
                BudgetConfiguration::new(BudgetMode::Monthly, amount).expect("test: valid config");
            config.years[0].first_year = 2026;

            let records = vec![MonthlyBudgetRecord {
                month: 4,
                base_budget: 1000,
                actual_spend: 400,
                accessories_spend: 0,
                decoders_spend: 0,
                spare_parts_spend: 0,
                publications_spend: 0,
                rollover_in: 100,
                extra_budget: 0,
                year: 2026,
                rollover_out: 0,
                currency: Currency::USD,
                status: MonthStatus::InProgress,
            }];

            let result = get_budget_dashboard_with_context(
                &mut uow,
                today,
                user_currency,
                Some(&config),
                Some(&records),
            )
            .await
            .unwrap();

            assert_eq!(result.remaining_amount, Some(700));
            assert_eq!(result.total_available, Some(1100));
            assert_eq!(result.monthly_goal, Some(1000));
            assert_eq!(result.currency, Currency::USD);
        }

        #[tokio::test]
        async fn it_should_fail_when_the_current_month_is_missing() {
            let mut mock_repo = MockBudgetRepository::new();
            mock_repo
                .expect_get_multi_year_monthly_spending()
                .returning(|_, _, _| Ok(vec![]));

            let mut uow = FakeBudgetUow::new().with_repo(mock_repo);

            let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(); // December

            let amount = MonetaryAmount::new(1000, Currency::USD);
            let mut config =
                BudgetConfiguration::new(BudgetMode::Monthly, amount).expect("test: valid config");
            config.years[0].first_year = 2026;
            let records = vec![]; // Empty records will fail the find() for month 12

            let result = get_budget_dashboard_with_context(
                &mut uow,
                today,
                "USD",
                Some(&config),
                Some(&records),
            )
            .await;

            match result {
                Err(DomainError::BusinessRule { message: msg, .. }) => {
                    assert!(msg.contains("month record not found"))
                }
                _ => panic!("Expected BusinessRule error"),
            }
        }
    }

    mod build_monthly_budget_records_tests {
        use super::*;
        use crate::budget::BudgetMode;
        use crate::core::domain::MonetaryAmount;
        use pretty_assertions::assert_eq;

        #[test]
        fn it_should_make_the_whole_yearly_budget_available_by_december() {
            let config = BudgetConfiguration::new(
                BudgetMode::Yearly,
                MonetaryAmount::new(100_000, Currency::EUR),
            )
            .expect("test: valid config");
            let mut spending = [Spending::default(); 12];
            spending[11] = Spending::new(28_990, 0, 0);

            let records = build_monthly_budget_records(
                Year::try_from(2025).unwrap(),
                Some(&config),
                Currency::EUR,
                spending,
                [0; 12],
            );

            assert_eq!(records[11].available(), config.yearly_amount());
            assert_eq!(records[11].remaining(), 71_010);
        }
    }

    mod build_quarterly_activity_points_tests {
        use super::*;
        use pretty_assertions::assert_eq;

        #[test]
        fn it_should_map_quarters_and_relative_spending() {
            let start_year = 2024;
            let current_year = 2025;

            // Data:
            // 2024 Q1: 1000 (Max) -> 100%
            // 2024 Q2: 500        -> 50%
            // 2025 Q1: 2000 (Max) -> 100% (Independent of 2024)
            let spending = vec![
                (2024, 1, Spending::new(1000, 0, 0)), // Q1
                (2024, 4, Spending::new(500, 0, 0)),  // Q2
                (2025, 2, Spending::new(2000, 0, 0)), // Q1
            ];

            let result = build_quarterly_activity_points(start_year, current_year, &spending);

            // Result size should be (2025 - 2024 + 1) * 4 = 8
            assert_eq!(result.len(), 8);

            // Verify 2024 Q1 (Max for 2024)
            let q1_2024 = &result[0];
            assert_eq!(q1_2024.year, 2024);
            assert_eq!(q1_2024.amount, 1000);
            assert_eq!(q1_2024.spending_level, SpendingLevel::High); // 100%

            // Verify 2024 Q2 (50% of 2024 Max)
            let q2_2024 = &result[1];
            assert_eq!(q2_2024.amount, 500);
            assert_eq!(q2_2024.spending_level, SpendingLevel::Medium); // 50%

            // Verify 2025 Q1 (Max for 2025 - check isolation)
            let q1_2025 = &result[4];
            assert_eq!(q1_2025.amount, 2000);
            assert_eq!(q1_2025.spending_level, SpendingLevel::High); // 100%
        }

        #[test]
        fn it_should_ignore_out_of_range_years() {
            let start_year = 2025;
            let current_year = 2025;

            // Spending in 2024 should be ignored
            let spending = vec![
                (2024, 1, Spending::new(1000, 0, 0)),
                (2025, 1, Spending::new(500, 0, 0)),
            ];

            let result = build_quarterly_activity_points(start_year, current_year, &spending);

            assert_eq!(result[0].year, 2025);
            assert_eq!(result[0].amount, 500);
            // If 2024 wasn't ignored, Q1 2025 wouldn't be the max
            assert_eq!(result[0].spending_level, SpendingLevel::High);
        }

        #[test]
        fn it_should_handle_zero_spending() {
            let start_year = 2026;
            let current_year = 2026;
            let spending = vec![];

            let result = build_quarterly_activity_points(start_year, current_year, &spending);

            assert_eq!(result.len(), 4);
            for point in result {
                assert_eq!(point.amount, 0);
                assert_eq!(point.spending_level, SpendingLevel::None); // Assuming 0% = None
            }
        }

        #[test]
        fn it_should_aggregate_months_into_quarters() {
            let start_year = 2026;
            let current_year = 2026;
            let spending = vec![
                (2026, 1, Spending::new(100, 0, 0)),
                (2026, 2, Spending::new(200, 0, 0)),
                (2026, 3, Spending::new(300, 0, 0)),
            ];

            let result = build_quarterly_activity_points(start_year, current_year, &spending);

            // Q1 total should be 100+200+300 = 600
            assert_eq!(result[0].amount, 600);
            assert_eq!(result[0].quarter, BudgetQuarter::Q1);
        }
    }

    mod build_monthly_spending_points_tests {
        use super::*;
        use crate::core::domain::Currency;
        use pretty_assertions::assert_eq;

        fn create_monthly_budget_record(month: u8, actual_spend: i64) -> MonthlyBudgetRecord {
            MonthlyBudgetRecord {
                year: 2026,
                month,
                base_budget: 1000,
                extra_budget: 500,
                rollover_in: 200,
                actual_spend,
                accessories_spend: 0,
                decoders_spend: 0,
                spare_parts_spend: 0,
                publications_spend: 0,
                rollover_out: 1300, // (1000 + 500 + 200) - 400
                status: MonthStatus::InProgress,
                currency: Currency::USD,
            }
        }

        #[test]
        fn it_should_use_records_when_provided() {
            let currency = Currency::USD;
            let current_year = 2026;

            // Data in all_spending that SHOULD BE IGNORED
            let all_spending = vec![(2026, 1, Spending::new(5000, 0, 0))];

            // Data in records that SHOULD BE USED
            let records = vec![
                create_monthly_budget_record(1, 1000),
                create_monthly_budget_record(5, 2500),
            ];

            let result = build_monthly_spending_points(
                currency,
                current_year,
                &all_spending,
                Some(&records),
            );

            assert_eq!(result.len(), 12);
            // Jan (Month 1) should be from records
            assert_eq!(result[0].amount, 1000);
            // May (Month 5) should be from records
            assert_eq!(result[4].amount, 2500);
            // Other months should be 0
            assert_eq!(result[1].amount, 0);
        }

        #[test]
        fn it_should_fall_back_to_all_spending() {
            let currency = Currency::USD;
            let current_year = 2026;

            let all_spending = vec![
                (2025, 1, Spending::new(9999, 0, 0)), // Wrong year, should be ignored
                (2026, 2, Spending::new(1200, 0, 0)), // Correct year, Feb
                (2026, 12, Spending::new(3000, 0, 0)), // Correct year, Dec
            ];

            let result = build_monthly_spending_points(
                currency,
                current_year,
                &all_spending,
                None, // Fallback triggered
            );

            assert_eq!(result[0].amount, 0); // Jan
            assert_eq!(result[1].amount, 1200); // Feb
            assert_eq!(result[11].amount, 3000); // Dec
        }

        #[test]
        fn it_should_index_months_safely() {
            let currency = Currency::USD;
            let current_year = 2026;

            let all_spending = vec![
                (2026, 0, Spending::new(100, 0, 0)),  // Invalid
                (2026, 13, Spending::new(200, 0, 0)), // Invalid
                (2026, 1, Spending::new(500, 0, 0)),  // Valid January
            ];

            let result = build_monthly_spending_points(currency, current_year, &all_spending, None);

            // Jan (Index 0) should be 500, not affected by the 100 from month 0
            assert_eq!(result[0].amount, 500);
            assert_eq!(result.len(), 12);

            // Ensure no other months were accidentally populated
            assert!(result.iter().skip(1).all(|r| r.amount == 0));
        }

        #[test]
        fn it_should_return_twelve_zeros_for_empty_data() {
            let result = build_monthly_spending_points(Currency::USD, 2026, &[], None);

            assert_eq!(result.len(), 12);
            assert!(result.iter().all(|p| p.amount == 0));
        }
    }
}
