use crate::catalog::application::{GetRailwayCompanies, GetRailwayCompanyLogos};
use crate::catalog::domain::railway_company::{RailwayCompany, RailwayCompanyLogo};
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use tracing::info;

/// Retrieve all railway companies from the database.
pub async fn get_railway_companies_inner(
    state: &AppState,
) -> Result<Vec<RailwayCompany>, CommandError> {
    info!("Fetching all railway companies from the database.");
    let mut session = state.read_session().await?;
    let railway_companies = GetRailwayCompanies::execute(&mut session).await?;
    Ok(railway_companies)
}

/// Tauri command to retrieve all railway companies.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_railway_companies(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<RailwayCompany>, CommandError> {
    get_railway_companies_inner(&state).await
}

pub async fn get_railway_company_logos_inner(
    state: &AppState,
) -> Result<Vec<RailwayCompanyLogo>, CommandError> {
    let mut session = state.read_session().await?;
    Ok(GetRailwayCompanyLogos::execute(&mut session).await?)
}

/// Tauri command to retrieve the logos of the railway companies that have one.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_railway_company_logos(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<RailwayCompanyLogo>, CommandError> {
    get_railway_company_logos_inner(&state).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_company::RailwayCompanyId;
    use crate::core::domain::identifiers::Identifier;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_every_logo_with_its_epochs(pool: SqlitePool) {
        sqlx::raw_sql(
            "INSERT INTO railway_companies (id, name) VALUES
             ('trn:railway-company:first', 'First'), ('trn:railway-company:second', 'Second');
             INSERT INTO railway_company_logos VALUES
             ('first', 'trn:railway-company:first', NULL, NULL, '<symbol/>'),
             ('first_iv-v', 'trn:railway-company:first', 4, 5, '<symbol />')",
        )
        .execute(&pool)
        .await
        .expect("the logos should be stored");

        let logos = get_railway_company_logos_inner(&AppState::for_test(pool))
            .await
            .expect("the logos should be read");

        let logo = |epochs: Option<(u8, u8)>, symbol: &str| RailwayCompanyLogo {
            railway_company_id: RailwayCompanyId::new_from_parts(&["first"]),
            first_epoch: epochs.map(|(first, _)| first),
            last_epoch: epochs.map(|(_, last)| last),
            symbol: symbol.to_string(),
        };
        assert_eq!(
            logos,
            [logo(None, "<symbol/>"), logo(Some((4, 5)), "<symbol />")]
        );
    }
}
