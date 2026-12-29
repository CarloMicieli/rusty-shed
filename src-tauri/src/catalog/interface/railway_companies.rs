use crate::catalog::application::{
    GetRailwayCompanies, GetRailwayCompanyLogos, SetRailwayCompanyFavourite,
};
use crate::catalog::domain::railway_company::{
    RailwayCompany, RailwayCompanyId, RailwayCompanyLogo,
};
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

pub async fn set_railway_company_favourite_inner(
    state: &AppState,
    id: RailwayCompanyId,
    is_favourite: bool,
) -> Result<(), CommandError> {
    let mut uow = state.unit_of_work().await?;
    SetRailwayCompanyFavourite::execute(&mut uow, &id, is_favourite).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to add a railway company to the favourites, or remove it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_railway_company_favourite(
    state: tauri::State<'_, AppState>,
    id: RailwayCompanyId,
    is_favourite: bool,
) -> Result<(), CommandError> {
    set_railway_company_favourite_inner(&state, id, is_favourite).await
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_and_remove_a_favourite_railway_company(pool: SqlitePool) {
        sqlx::raw_sql(
            "INSERT INTO railway_companies (id, name) VALUES
             ('trn:railway-company:first', 'First'), ('trn:railway-company:second', 'Second')",
        )
        .execute(&pool)
        .await
        .expect("the companies should be stored");
        let state = AppState::for_test(pool);

        for is_favourite in [true, false] {
            let id = RailwayCompanyId::new_from_parts(&["second"]);
            set_railway_company_favourite_inner(&state, id, is_favourite)
                .await
                .expect("the favourite should be saved");

            let flags: Vec<bool> = get_railway_companies_inner(&state)
                .await
                .expect("the companies should be read")
                .into_iter()
                .map(|company| company.is_favourite)
                .collect();
            assert_eq!(flags, [false, is_favourite]);
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_find_a_missing_railway_company_to_favour(pool: SqlitePool) {
        let id = RailwayCompanyId::new_from_parts(&["missing"]);

        let result = set_railway_company_favourite_inner(&AppState::for_test(pool), id, true).await;

        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }
}
