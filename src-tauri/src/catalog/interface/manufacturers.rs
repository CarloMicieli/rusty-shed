use crate::catalog::application::{
    CreateManufacturer, CreateManufacturerInput, DeleteManufacturer, GetManufacturerLogos,
    GetManufacturers, MergeManufacturers, SetManufacturerFavourite, UpdateManufacturer,
    UpdateManufacturerInput,
};
use crate::catalog::domain::manufacturer::ManufacturerUowExt;
use crate::catalog::domain::manufacturer::{
    Manufacturer as DomainManufacturer, ManufacturerId, ManufacturerLogo, ManufacturerStatus,
};
use crate::core::domain::address::parse_country_code;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::identifiers::validate_entity_name;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use garde::Validate;
use serde::{Deserialize, Serialize};
use tracing::info;
use url::Url;

/// Manufacturer DTO exposed by Tauri command handlers.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Manufacturer {
    pub id: ManufacturerId,
    pub name: String,
    pub registered_company_name: Option<String>,
    pub country_code: Option<String>,
    pub status: ManufacturerStatus,
    pub website_url: Option<Url>,
    pub is_system_seeded: bool,
    pub is_favourite: bool,
    pub usage_count: i64,
}

impl From<DomainManufacturer> for Manufacturer {
    fn from(value: DomainManufacturer) -> Self {
        Self {
            id: value.id,
            name: value.name,
            registered_company_name: value.registered_company_name,
            country_code: value.country_code,
            status: value.status,
            website_url: value.website_url,
            is_system_seeded: value.is_system_seeded,
            is_favourite: value.is_favourite,
            usage_count: 0,
        }
    }
}

/// Retrieve all manufacturers from the database.
pub async fn get_manufacturers_inner(state: &AppState) -> Result<Vec<Manufacturer>, CommandError> {
    info!("Fetching all manufacturers from the database.");
    let mut session = state.read_session().await?;
    let domain_manufacturers = GetManufacturers::execute(&mut session).await?;

    let mut manufacturers = Vec::with_capacity(domain_manufacturers.len());
    for m in domain_manufacturers {
        let id = m.id.clone();
        let mut dto = Manufacturer::from(m);
        let mut repo = session.manufacturers_repo();
        dto.usage_count = repo
            .find_usage_count(&id)
            .await
            .map_err(CommandError::from)?;
        drop(repo);
        manufacturers.push(dto);
    }

    Ok(manufacturers)
}

/// Tauri command to retrieve all manufacturers.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_manufacturers(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<Manufacturer>, CommandError> {
    get_manufacturers_inner(&state).await
}

pub async fn get_manufacturer_logos_inner(
    state: &AppState,
) -> Result<Vec<ManufacturerLogo>, CommandError> {
    let mut session = state.read_session().await?;
    Ok(GetManufacturerLogos::execute(&mut session).await?)
}

/// Tauri command to retrieve the logos of the manufacturers that have one.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_manufacturer_logos(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<ManufacturerLogo>, CommandError> {
    get_manufacturer_logos_inner(&state).await
}

pub(super) fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// The upper case code of a country, or `None` when it is blank.
pub(super) fn country_code(value: Option<String>) -> Result<Option<String>, CommandError> {
    normalize_optional(value)
        .map(|code| parse_country_code(&code).map(|country| country.alpha2().to_string()))
        .transpose()
        .map_err(|error| DomainError::from(error).into())
}

/// Input payload for creating a manufacturer.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct CreateManufacturerArgs {
    #[garde(length(min = 1, max = 200), custom(validate_entity_name))]
    pub name: String,
    pub website_url: Option<String>,
    pub country_code: Option<String>,
}

pub async fn create_manufacturer_inner(
    state: &AppState,
    args: CreateManufacturerArgs,
) -> Result<Manufacturer, CommandError> {
    args.validate().map_err(CommandError::from)?;

    let name = args.name.trim().to_string();
    if name.is_empty() {
        return Err(CommandError::validation_field("name", "Name is required"));
    }

    let website_url = normalize_optional(args.website_url);
    if let Some(url) = &website_url {
        Url::parse(url).map_err(|e| CommandError::validation_field("websiteUrl", e.to_string()))?;
    }

    let country_code = country_code(args.country_code)?;

    let mut uow = state.unit_of_work().await?;
    let domain = CreateManufacturer::execute(
        &mut uow,
        CreateManufacturerInput {
            name,
            country_code,
            website_url,
        },
    )
    .await
    .map_err(CommandError::from)?;
    uow.commit().await?;
    Ok(Manufacturer::from(domain))
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_manufacturer(
    state: tauri::State<'_, AppState>,
    args: CreateManufacturerArgs,
) -> Result<Manufacturer, CommandError> {
    create_manufacturer_inner(&state, args).await
}

/// Input payload for updating a manufacturer.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, Validate)]
#[garde(allow_unvalidated)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManufacturerArgs {
    pub id: ManufacturerId,
    #[garde(length(min = 1, max = 200))]
    pub name: String,
    pub website_url: Option<String>,
    pub country_code: Option<String>,
}

pub async fn update_manufacturer_inner(
    state: &AppState,
    args: UpdateManufacturerArgs,
) -> Result<Manufacturer, CommandError> {
    args.validate().map_err(CommandError::from)?;

    let name = args.name.trim().to_string();
    if name.is_empty() {
        return Err(CommandError::validation_field("name", "Name is required"));
    }

    let website_url = normalize_optional(args.website_url);
    if let Some(url) = &website_url {
        Url::parse(url).map_err(|e| CommandError::validation_field("websiteUrl", e.to_string()))?;
    }

    let country_code = country_code(args.country_code)?;

    let mut uow = state.unit_of_work().await?;
    let domain = UpdateManufacturer::execute(
        &mut uow,
        UpdateManufacturerInput {
            id: args.id,
            name,
            country_code,
            website_url,
        },
    )
    .await
    .map_err(CommandError::from)?;

    let id = domain.id.clone();
    let mut result = Manufacturer::from(domain);
    let mut repo = uow.manufacturers_repo();
    result.usage_count = repo
        .find_usage_count(&id)
        .await
        .map_err(CommandError::from)?;
    drop(repo);
    uow.commit().await?;
    Ok(result)
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_manufacturer(
    state: tauri::State<'_, AppState>,
    args: UpdateManufacturerArgs,
) -> Result<Manufacturer, CommandError> {
    update_manufacturer_inner(&state, args).await
}

pub async fn delete_manufacturer_inner(
    state: &AppState,
    id: ManufacturerId,
) -> Result<(), CommandError> {
    let mut uow = state.unit_of_work().await?;
    DeleteManufacturer::execute(&mut uow, &id)
        .await
        .map_err(CommandError::from)?;
    uow.commit().await?;
    Ok(())
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_manufacturer(
    state: tauri::State<'_, AppState>,
    id: ManufacturerId,
) -> Result<(), CommandError> {
    delete_manufacturer_inner(&state, id).await
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MergeManufacturerArgs {
    pub source_id: ManufacturerId,
    pub target_id: ManufacturerId,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ManufacturerMergeResult {
    pub source_id: String,
    pub target_id: String,
    pub relinked_count: i64,
}

pub async fn merge_manufacturers_inner(
    state: &AppState,
    args: MergeManufacturerArgs,
) -> Result<ManufacturerMergeResult, CommandError> {
    let mut uow = state.unit_of_work().await?;

    let relinked_count = MergeManufacturers::execute(&mut uow, &args.source_id, &args.target_id)
        .await
        .map_err(CommandError::from)?;

    uow.commit().await?;

    Ok(ManufacturerMergeResult {
        source_id: args.source_id.to_string(),
        target_id: args.target_id.to_string(),
        relinked_count,
    })
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn merge_manufacturers(
    state: tauri::State<'_, AppState>,
    args: MergeManufacturerArgs,
) -> Result<ManufacturerMergeResult, CommandError> {
    merge_manufacturers_inner(&state, args).await
}

pub async fn set_manufacturer_favourite_inner(
    state: &AppState,
    id: ManufacturerId,
    is_favourite: bool,
) -> Result<(), CommandError> {
    let mut uow = state.unit_of_work().await?;
    SetManufacturerFavourite::execute(&mut uow, &id, is_favourite).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to add a manufacturer to the favourites, or remove it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_manufacturer_favourite(
    state: tauri::State<'_, AppState>,
    id: ManufacturerId,
    is_favourite: bool,
) -> Result<(), CommandError> {
    set_manufacturer_favourite_inner(&state, id, is_favourite).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::identifiers::Identifier;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    fn minimal_args(name: &str) -> CreateManufacturerArgs {
        CreateManufacturerArgs {
            name: name.to_string(),
            website_url: None,
            country_code: None,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_only_the_logos_that_are_there(pool: SqlitePool) {
        sqlx::raw_sql(
            "INSERT INTO manufacturers (id, name, logo_svg) VALUES
             ('trn:manufacturer:first', 'First', '<symbol/>'),
             ('trn:manufacturer:second', 'Second', NULL)",
        )
        .execute(&pool)
        .await
        .expect("the manufacturers should be stored");

        let logos = get_manufacturer_logos_inner(&app_state(pool))
            .await
            .expect("the logos should be read");

        assert_eq!(
            logos,
            [ManufacturerLogo {
                manufacturer_id: ManufacturerId::new_from_parts(&["first"]),
                symbol: "<symbol/>".to_string(),
            }]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_empty_manufacturer_name(pool: SqlitePool) {
        let state = app_state(pool);
        let result = create_manufacturer_inner(&state, minimal_args(" ")).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_create_a_manufacturer_with_a_symbols_only_name(pool: SqlitePool) {
        let state = app_state(pool);

        match create_manufacturer_inner(&state, minimal_args("!!!")).await {
            Err(CommandError::ValidationError { fields, .. }) => {
                assert_eq!(
                    fields["name"][0].code,
                    "error_name_without_letters_or_digits"
                );
            }
            other => panic!("Expected ValidationError, got: {other:?}"),
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_conflict_for_a_duplicate_manufacturer_name(pool: SqlitePool) {
        let state = app_state(pool);
        let first = create_manufacturer_inner(&state, minimal_args("ACME")).await;
        assert!(
            first.is_ok(),
            "Expected first insert to succeed, got: {first:?}"
        );

        let second = create_manufacturer_inner(&state, minimal_args("acme")).await;
        assert!(
            matches!(second, Err(CommandError::Conflict { .. })),
            "Expected Conflict, got: {:?}",
            second
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_the_inserted_manufacturer(pool: SqlitePool) {
        let state = app_state(pool);
        let result = create_manufacturer_inner(
            &state,
            CreateManufacturerArgs {
                name: "Roco".to_string(),
                website_url: Some("https://www.roco.cc".to_string()),
                country_code: Some("at".to_string()),
            },
        )
        .await
        .expect("manufacturer should be created");

        assert_eq!(result.name, "Roco");
        assert_eq!(result.country_code.as_deref(), Some("AT"));
        assert_eq!(
            result.website_url.as_ref().map(Url::as_str),
            Some("https://www.roco.cc/")
        );
        assert_eq!(result.status, ManufacturerStatus::Active);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_create_a_manufacturer_in_an_unknown_country(pool: SqlitePool) {
        let state = app_state(pool);
        for code in ["SP", "Germany"] {
            let args = CreateManufacturerArgs {
                country_code: Some(code.to_string()),
                ..minimal_args("Test Maker")
            };

            match create_manufacturer_inner(&state, args).await {
                Err(CommandError::ValidationError { fields, .. }) => {
                    assert_eq!(fields["countryCode"][0].code, "unknown_country");
                }
                other => panic!("Expected ValidationError, got: {other:?}"),
            }
        }
    }

    async fn stored_manufacturer(
        pool: &SqlitePool,
        id: &ManufacturerId,
    ) -> (String, Option<String>, Option<String>) {
        sqlx::query_as("SELECT name, website_url, country_code FROM manufacturers WHERE id = ?1")
            .bind(id.as_ref())
            .fetch_one(pool)
            .await
            .expect("manufacturer should be stored")
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_store_the_changed_details_of_a_manufacturer(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let created = create_manufacturer_inner(
            &state,
            CreateManufacturerArgs {
                name: "Test Maker".to_string(),
                website_url: Some("https://old.example.com".to_string()),
                country_code: Some("AT".to_string()),
            },
        )
        .await
        .expect("manufacturer should be created");

        // The name is what models refer to on screen, but they are linked by the id
        let updated = update_manufacturer_inner(
            &state,
            UpdateManufacturerArgs {
                id: created.id.clone(),
                name: "  Renamed Maker  ".to_string(),
                website_url: Some("https://new.example.com".to_string()),
                country_code: Some("de".to_string()),
            },
        )
        .await
        .expect("manufacturer should be updated");

        assert_eq!(updated.id, created.id);
        assert_eq!(updated.name, "Renamed Maker");
        let (name, website_url, country_code) = stored_manufacturer(&pool, &created.id).await;
        assert_eq!(name, "Renamed Maker");
        assert_eq!(
            website_url.map(|url| url.trim_end_matches('/').to_string()),
            Some("https://new.example.com".to_string())
        );
        assert_eq!(country_code.as_deref(), Some("DE"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_a_manufacturer_as_it_was_when_an_edit_is_invalid(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let created = create_manufacturer_inner(
            &state,
            CreateManufacturerArgs {
                name: "Test Maker".to_string(),
                website_url: None,
                country_code: Some("AT".to_string()),
            },
        )
        .await
        .expect("manufacturer should be created");
        let valid = UpdateManufacturerArgs {
            id: created.id.clone(),
            name: "Renamed Maker".to_string(),
            website_url: None,
            country_code: None,
        };

        for args in [
            UpdateManufacturerArgs {
                name: "   ".to_string(),
                ..valid.clone()
            },
            UpdateManufacturerArgs {
                website_url: Some("not a url".to_string()),
                ..valid.clone()
            },
            UpdateManufacturerArgs {
                country_code: Some("ITA".to_string()),
                ..valid.clone()
            },
            UpdateManufacturerArgs {
                country_code: Some("SP".to_string()),
                ..valid.clone()
            },
        ] {
            let result = update_manufacturer_inner(&state, args).await;
            assert!(
                matches!(result, Err(CommandError::ValidationError { .. })),
                "Expected ValidationError, got: {:?}",
                result
            );
        }

        assert_eq!(
            stored_manufacturer(&pool, &created.id).await,
            ("Test Maker".to_string(), None, Some("AT".to_string()))
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_block_renaming_a_system_seeded_manufacturer(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let manufacturer_id = ManufacturerId::new_from_parts(&["seeded-maker"]);

        sqlx::query(
            r#"
            INSERT INTO manufacturers (
                id,
                name,
                status,
                country_code,
                website_url,
                created_at,
                updated_at,
                version,
                is_system_seeded
            )
            VALUES (?1, ?2, 'ACTIVE', NULL, NULL, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 1, 1)
            "#,
        )
        .bind(manufacturer_id.as_ref())
        .bind("Seeded Manufacturer")
        .execute(&pool)
        .await
        .expect("seed manufacturer should insert");

        let result = update_manufacturer_inner(
            &state,
            UpdateManufacturerArgs {
                id: manufacturer_id,
                name: "Renamed Manufacturer".to_string(),
                website_url: None,
                country_code: None,
            },
        )
        .await;

        assert!(
            matches!(result, Err(CommandError::BusinessRule { .. })),
            "Expected BusinessRule, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_enrich_manufacturers_with_seeded_and_usage_metadata(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let manufacturer_id = ManufacturerId::new_from_parts(&["seeded-maker"]);

        sqlx::query(
            r#"
            INSERT INTO manufacturers (
                id,
                name,
                status,
                country_code,
                website_url,
                created_at,
                updated_at,
                version,
                is_system_seeded
            )
            VALUES (?1, ?2, 'ACTIVE', NULL, NULL, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 1, 1)
            "#,
        )
        .bind(manufacturer_id.as_ref())
        .bind("Seeded Manufacturer")
        .execute(&pool)
        .await
        .expect("seed manufacturer should insert");

        let manufacturers = get_manufacturers_inner(&state)
            .await
            .expect("query should succeed");

        let seeded = manufacturers
            .into_iter()
            .find(|m| m.id == manufacturer_id)
            .expect("seeded manufacturer should be present");

        assert!(seeded.is_system_seeded);
        assert_eq!(seeded.usage_count, 0);
    }

    async fn add_manufacturer(pool: &SqlitePool, slug: &str, is_favourite: bool) -> ManufacturerId {
        let id = ManufacturerId::new_from_parts(&[slug]);
        sqlx::query("INSERT INTO manufacturers (id, name, is_favourite) VALUES (?1, ?2, ?3)")
            .bind(id.as_ref())
            .bind(slug)
            .bind(is_favourite)
            .execute(pool)
            .await
            .expect("the manufacturer should be stored");
        id
    }

    async fn favourites(state: &AppState) -> Vec<String> {
        get_manufacturers_inner(state)
            .await
            .expect("the manufacturers should be read")
            .into_iter()
            .filter(|manufacturer| manufacturer.is_favourite)
            .map(|manufacturer| manufacturer.name)
            .collect()
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_and_remove_a_built_in_favourite_manufacturer(pool: SqlitePool) {
        let id = add_manufacturer(&pool, "acme", false).await;
        add_manufacturer(&pool, "other", false).await;
        sqlx::query("UPDATE manufacturers SET is_system_seeded = 1")
            .execute(&pool)
            .await
            .expect("the manufacturers should be protected");
        let state = app_state(pool);
        assert!(favourites(&state).await.is_empty());

        set_manufacturer_favourite_inner(&state, id.clone(), true)
            .await
            .expect("the favourite should be added");
        assert_eq!(favourites(&state).await, ["acme"]);

        set_manufacturer_favourite_inner(&state, id, false)
            .await
            .expect("the favourite should be removed");
        assert!(favourites(&state).await.is_empty());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_find_a_missing_manufacturer_to_favour(pool: SqlitePool) {
        let id = ManufacturerId::new_from_parts(&["missing"]);

        let result = set_manufacturer_favourite_inner(&app_state(pool), id, true).await;

        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_a_favourite_when_the_manufacturer_is_edited(pool: SqlitePool) {
        let id = add_manufacturer(&pool, "acme", true).await;

        let updated = update_manufacturer_inner(
            &app_state(pool),
            UpdateManufacturerArgs {
                id,
                name: "Renamed".to_string(),
                website_url: None,
                country_code: None,
            },
        )
        .await
        .expect("the manufacturer should be updated");

        assert!(updated.is_favourite);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_favour_the_target_when_either_merged_manufacturer_was(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let mut expected = Vec::new();
        for (index, (source, target)) in [(true, false), (false, true), (false, false)]
            .into_iter()
            .enumerate()
        {
            let source_id = add_manufacturer(&pool, &format!("source{index}"), source).await;
            let target_name = format!("target{index}");
            let target_id = add_manufacturer(&pool, &target_name, target).await;

            merge_manufacturers_inner(
                &state,
                MergeManufacturerArgs {
                    source_id,
                    target_id,
                },
            )
            .await
            .expect("the manufacturers should be merged");

            if source || target {
                expected.push(target_name);
            }
        }
        assert_eq!(favourites(&state).await, expected);
    }
}
