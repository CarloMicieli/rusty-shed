use super::manufacturers::country_code;
use crate::catalog::application::{
    CreateRailwayCompany, DeleteRailwayCompany, GetRailwayCompanies, GetRailwayCompanyLogos,
    SetRailwayCompanyFavourite, UpdateRailwayCompany,
};
use crate::catalog::domain::railway_company::{
    RailwayCompany, RailwayCompanyId, RailwayCompanyLogo,
};
use crate::core::domain::identifiers::validate_entity_name;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use garde::Validate;
use serde::{Deserialize, Serialize};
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

/// What the user writes about a railway company, to add it or to change it.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct RailwayCompanyArgs {
    #[garde(length(min = 1, max = 200), custom(validate_entity_name))]
    pub name: String,
    pub country_code: Option<String>,
}

pub async fn create_railway_company_inner(
    state: &AppState,
    args: RailwayCompanyArgs,
) -> Result<RailwayCompany, CommandError> {
    args.validate()?;
    let country = country_code(args.country_code)?;
    let mut uow = state.unit_of_work().await?;
    let company =
        CreateRailwayCompany::execute(&mut uow, args.name.trim(), country.as_deref()).await?;
    uow.commit().await?;
    Ok(company)
}

/// Tauri command to add a railway company of the user.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_railway_company(
    state: tauri::State<'_, AppState>,
    args: RailwayCompanyArgs,
) -> Result<RailwayCompany, CommandError> {
    create_railway_company_inner(&state, args).await
}

pub async fn update_railway_company_inner(
    state: &AppState,
    id: RailwayCompanyId,
    args: RailwayCompanyArgs,
) -> Result<RailwayCompany, CommandError> {
    args.validate()?;
    let country = country_code(args.country_code)?;
    let mut uow = state.unit_of_work().await?;
    let company =
        UpdateRailwayCompany::execute(&mut uow, &id, args.name.trim(), country.as_deref()).await?;
    uow.commit().await?;
    Ok(company)
}

/// Tauri command to change a railway company of the user.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_company(
    state: tauri::State<'_, AppState>,
    id: RailwayCompanyId,
    args: RailwayCompanyArgs,
) -> Result<RailwayCompany, CommandError> {
    update_railway_company_inner(&state, id, args).await
}

pub async fn delete_railway_company_inner(
    state: &AppState,
    id: RailwayCompanyId,
) -> Result<(), CommandError> {
    let mut uow = state.unit_of_work().await?;
    DeleteRailwayCompany::execute(&mut uow, &id).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to delete a railway company of the user.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_railway_company(
    state: tauri::State<'_, AppState>,
    id: RailwayCompanyId,
) -> Result<(), CommandError> {
    delete_railway_company_inner(&state, id).await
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

    fn args(name: &str, country_code: Option<&str>) -> RailwayCompanyArgs {
        RailwayCompanyArgs {
            name: name.to_string(),
            country_code: country_code.map(str::to_string),
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_change_and_delete_a_railway_company_of_the_user(pool: SqlitePool) {
        let state = AppState::for_test(pool);

        let created = create_railway_company_inner(&state, args(" Union Pacific ", Some("us")))
            .await
            .expect("the company should be added");
        assert_eq!(created.id.as_ref(), "trn:railway-company:union-pacific");
        assert_eq!(created.name, "Union Pacific");
        assert_eq!(created.country_code.as_deref(), Some("US"));
        assert!(created.is_custom);

        let updated = update_railway_company_inner(&state, created.id.clone(), args("UP", None))
            .await
            .expect("the company should be changed");
        assert_eq!(
            (&updated.id, updated.name.as_str(), &updated.country_code),
            (&created.id, "UP", &None)
        );

        delete_railway_company_inner(&state, created.id)
            .await
            .expect("the company should be deleted");
        let left = get_railway_companies_inner(&state).await.expect("read");
        assert_eq!(left, []);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_the_name_of_another_railway_company(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        create_railway_company_inner(&state, args("Union Pacific", None))
            .await
            .expect("the first company should be added");
        let second = create_railway_company_inner(&state, args("Santa Fe", None))
            .await
            .expect("the second company should be added");

        // The second one has the same id
        for name in ["UNION PACIFIC", "Union-Pacific"] {
            let created = create_railway_company_inner(&state, args(name, None)).await;
            assert!(matches!(created, Err(CommandError::Conflict { .. })));
        }
        let renamed =
            update_railway_company_inner(&state, second.id, args("union pacific", None)).await;
        assert!(matches!(renamed, Err(CommandError::Conflict { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_a_railway_company_with_wrong_values(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        for wrong in [args(" ", None), args("!!!", None), args("UP", Some("XX"))] {
            let result = create_railway_company_inner(&state, wrong).await;
            assert!(matches!(result, Err(CommandError::ValidationError { .. })));
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_protect_the_railway_companies_of_the_application(pool: SqlitePool) {
        sqlx::raw_sql(
            "INSERT INTO railway_companies (id, name) VALUES ('trn:railway-company:first', 'First')",
        )
        .execute(&pool)
        .await
        .expect("the company should be stored");
        let state = AppState::for_test(pool);
        let id = RailwayCompanyId::new_from_parts(&["first"]);

        let updated = update_railway_company_inner(&state, id.clone(), args("Mine", None)).await;
        let deleted = delete_railway_company_inner(&state, id).await;

        for error in [updated.map(|_| ()), deleted] {
            assert!(matches!(error, Err(CommandError::BusinessRule { .. })));
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_delete_a_railway_company_in_use(pool: SqlitePool) {
        let state = AppState::for_test(pool.clone());
        let company = create_railway_company_inner(&state, args("Union Pacific", None))
            .await
            .expect("the company should be added");
        sqlx::query("INSERT INTO liveries (id, railway_company_id, code, is_custom) VALUES ('l', ?1, 'x', 1)")
            .bind(company.id.as_ref())
            .execute(&pool)
            .await
            .expect("the livery should be stored");

        let deleted = delete_railway_company_inner(&state, company.id).await;

        assert!(matches!(deleted, Err(CommandError::BusinessRule { .. })));
        let companies = get_railway_companies_inner(&state).await.expect("read");
        assert_eq!(companies[0].usage_count, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_find_a_missing_railway_company_to_favour(pool: SqlitePool) {
        let id = RailwayCompanyId::new_from_parts(&["missing"]);

        let result = set_railway_company_favourite_inner(&AppState::for_test(pool), id, true).await;

        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }
}
