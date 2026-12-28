use crate::core::domain::domain_error::RefusalReason;
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::unit_of_work::begin_write;
use crate::sellers::application::create_seller::{CreateSeller, CreateSellerInput};
use crate::sellers::application::delete_seller::DeleteSeller;
use crate::sellers::application::delete_seller_with_lock::DeleteSellerWithLock;
use crate::sellers::application::get_seller_by_id::GetSellerById;
use crate::sellers::application::get_sellers::GetSellers;
use crate::sellers::application::merge_seller::MergeSeller;
use crate::sellers::application::seller_view::SellerView;
use crate::sellers::application::set_seller_favourite::SetSellerFavourite;
use crate::sellers::application::update_seller::{UpdateSellerInput, UpdateSellerUseCase};
use crate::sellers::domain::SellersUowExt;
use crate::sellers::domain::seller_id::SellerId;
use crate::sellers::infrastructure::seller_ports_impl::{
    SqliteSellerDeletionPort, SqliteSellerMergePort,
};
use crate::sellers::interface::{CreateSellerPayload, Seller, UpdateSellerPayload};
use crate::state::AppState;
use garde::Validate;
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;
use tracing::info;

pub async fn get_sellers_inner(state: &AppState) -> Result<Vec<SellerView>, CommandError> {
    info!("Fetching all sellers");

    let mut session = state.read_session().await?;

    let mut sellers = GetSellers::execute(&mut session).await?;

    for seller in &mut sellers {
        let mut repo = session.sellers_repository();
        let usage_count = repo
            .find_usage_count(&seller.id)
            .await
            .map_err(CommandError::from)?;
        drop(repo);
        seller.usage_count = usage_count;
    }

    Ok(sellers)
}

/// Command handler to retrieve all sellers.
///
/// This handler constructs the repository and query handler, executes the query
/// asynchronously and returns the list of `Seller` on success. On failure, it
/// converts the error into a `CommandError` preserving the error
/// message for logging/debugging.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
///
/// Returns:
/// - `Ok(Vec<Seller>)` when retrieval succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_sellers(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<SellerView>, CommandError> {
    get_sellers_inner(&state).await
}

pub async fn get_seller_by_id_inner(
    state: &AppState,
    id: SellerId,
) -> Result<Option<SellerView>, CommandError> {
    info!("Fetching seller with ID: {}", id);

    let mut session = state.read_session().await?;

    let result = GetSellerById::execute(&mut session, &id)
        .await
        .map_err(CommandError::from)?;

    let mut result = result;
    if let Some(seller) = result.as_mut() {
        let mut repo = session.sellers_repository();
        let usage_count = repo
            .find_usage_count(&seller.id)
            .await
            .map_err(CommandError::from)?;
        drop(repo);
        seller.usage_count = usage_count;
    }

    Ok(result)
}

pub async fn create_seller_inner(
    state: &AppState,
    payload: CreateSellerPayload,
) -> Result<Seller, CommandError> {
    info!("Creating new seller {:?}", payload);

    payload.validate().map_err(CommandError::from)?;

    let mut unit_of_work = state.unit_of_work().await?;

    let input = CreateSellerInput {
        name: payload.name,
        seller_type: payload.seller_type,
        email: payload.email,
        phone: payload.phone,
        website_url: payload.website_url,
        street_address: payload.street_address,
        extended_address: payload.extended_address,
        city: payload.city,
        state_region: payload.state_region,
        postal_code: payload.postal_code,
        country_code: payload.country_code,
    };
    let result = CreateSeller::execute(&mut unit_of_work, input)
        .await
        .map_err(CommandError::from)?;

    unit_of_work.commit().await?;

    Ok(result.into())
}

/// Command handler to create a new seller.
///
/// This handler constructs the repository and command handler, executes the command
/// asynchronously and returns the created `Seller` on success. On failure, it
/// converts the error into a `CommandError` preserving the error
/// message for logging/debugging.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
/// * `payload`: The payload containing new seller information.
///
/// Returns:
/// - `Ok(Seller)` when creation succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_seller(
    state: tauri::State<'_, AppState>,
    payload: CreateSellerPayload,
) -> Result<Seller, CommandError> {
    create_seller_inner(&state, payload).await
}

pub async fn update_seller_inner(
    state: &AppState,
    payload: UpdateSellerPayload,
) -> Result<Seller, CommandError> {
    info!("Updating seller: {:?}", payload);

    payload.validate().map_err(CommandError::from)?;

    let seller_id = SellerId::try_from(payload.id.as_str())
        .map_err(|error| CommandError::validation_field("id", error.to_string()))?;

    let mut unit_of_work = state.unit_of_work().await?;

    let (current_name, is_system_seeded) = {
        let mut repo = unit_of_work.sellers_repository();
        let seller = repo
            .get(&seller_id)
            .await
            .map_err(CommandError::from)?
            .ok_or_else(|| CommandError::not_found(format!("Seller '{}' not found", seller_id)))?;
        (seller.name, seller.is_system_seeded)
    };

    if is_system_seeded && current_name.trim() != payload.name.trim() {
        return Err(CommandError::business_rule(
            RefusalReason::NameLocked,
            "System-seeded seller names cannot be edited".to_string(),
        ));
    }

    let input = UpdateSellerInput::try_from(payload)?;
    let result = UpdateSellerUseCase::execute(&mut unit_of_work, input)
        .await
        .map_err(CommandError::from)?;

    unit_of_work.commit().await?;

    Ok(result.into())
}

/// Command handler to update an existing seller.
///
/// This handler constructs the repository and command handler, executes the command
/// asynchronously and returns the updated `
/// Seller` on success. On failure, it
/// converts the error into a `CommandError` preserving the error
/// message for logging/debugging.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
/// * `payload`: The payload containing updated seller information.
///
/// Returns:
/// - `Ok(Seller)` when the update succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_seller(
    state: tauri::State<'_, AppState>,
    payload: UpdateSellerPayload,
) -> Result<Seller, CommandError> {
    update_seller_inner(&state, payload).await
}

pub async fn delete_seller_inner(state: &AppState, id: SellerId) -> Result<(), CommandError> {
    info!("Deleting seller with ID: {}", id);

    {
        let mut conn = state
            .db_pool()
            .acquire()
            .await
            .map_err(CommandError::from)?;
        let deletion_port = SqliteSellerDeletionPort::new(&mut conn);
        let mut use_case = DeleteSellerWithLock::new(deletion_port);
        use_case
            .ensure_deletable(&id)
            .await
            .map_err(CommandError::from)?;
    }

    let mut unit_of_work = state.unit_of_work().await?;

    let _ = DeleteSeller::execute(&mut unit_of_work, &id)
        .await
        .map_err(CommandError::from)?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to delete a seller by ID.
///
/// This handler constructs the repository and command handler, executes the command
/// asynchronously and returns the number of deleted records on success. On failure, it
/// converts the error into a `CommandError` preserving the error
/// message for logging/debugging.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
/// * `id`: The identifier of the seller to delete.
///         
/// Returns:
/// - `Ok(())` when the deletion succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_seller(
    state: tauri::State<'_, AppState>,
    id: SellerId,
) -> Result<(), CommandError> {
    delete_seller_inner(&state, id).await
}

pub async fn set_seller_favourite_inner(
    state: &AppState,
    id: SellerId,
    is_favourite: bool,
) -> Result<(), CommandError> {
    info!("Setting seller {} as a favourite: {}", id, is_favourite);

    let mut unit_of_work = state.unit_of_work().await?;
    SetSellerFavourite::execute(&mut unit_of_work, &id, is_favourite).await?;
    unit_of_work.commit().await
}

/// Add a seller to the favourites, or remove it. A removed one never comes back on its own.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_seller_favourite(
    state: tauri::State<'_, AppState>,
    id: SellerId,
    is_favourite: bool,
) -> Result<(), CommandError> {
    set_seller_favourite_inner(&state, id, is_favourite).await
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MergeSellerArgs {
    pub source_id: SellerId,
    pub target_id: SellerId,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SellerMergeResult {
    pub source_id: String,
    pub target_id: String,
    pub relinked_count: i64,
}

pub async fn merge_sellers_inner(
    state: &AppState,
    args: MergeSellerArgs,
) -> Result<SellerMergeResult, CommandError> {
    let mut tx = begin_write(&state.db_pool())
        .await
        .map_err(CommandError::from)?;

    let merge_port = SqliteSellerMergePort::new(&mut tx);
    let mut use_case = MergeSeller::new(merge_port);
    let relinked_count = use_case
        .execute(&args.source_id, &args.target_id)
        .await
        .map_err(CommandError::from)?;

    tx.commit().await.map_err(CommandError::from)?;

    Ok(SellerMergeResult {
        source_id: args.source_id.to_string(),
        target_id: args.target_id.to_string(),
        relinked_count,
    })
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn merge_sellers(
    state: tauri::State<'_, AppState>,
    args: MergeSellerArgs,
) -> Result<SellerMergeResult, CommandError> {
    merge_sellers_inner(&state, args).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::address::Address;
    use crate::sellers::domain::seller_type::SellerType;
    use chrono::Utc;
    use pretty_assertions::assert_eq;
    use sqlx::{Row, SqlitePool};

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    fn minimal_payload(name: &str) -> CreateSellerPayload {
        CreateSellerPayload {
            name: name.to_string(),
            seller_type: SellerType::Shop,
            email: None,
            phone: None,
            website_url: None,
            street_address: None,
            extended_address: None,
            city: None,
            state_region: None,
            postal_code: None,
            country_code: None,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_overwrite_a_seller_with_a_similar_name(pool: SqlitePool) {
        let state = app_state(pool.clone());
        create_seller_inner(
            &state,
            CreateSellerPayload {
                website_url: Some("https://a.example".into()),
                ..minimal_payload("Repro Shop")
            },
        )
        .await
        .unwrap();
        let second = create_seller_inner(&state, minimal_payload("Repro-Shop")).await;
        let all: Vec<(String, Option<String>)> =
            sqlx::query_as("SELECT name, website_url FROM sellers WHERE name LIKE 'Repro%'")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert!(second.is_err() || all.len() == 2, "{all:?}");
    }

    // ── create_seller_inner ──────────────────────────────────────────────

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_empty_seller_name(pool: SqlitePool) {
        let state = app_state(pool);
        let result = create_seller_inner(&state, minimal_payload("")).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_country_code(pool: SqlitePool) {
        let state = app_state(pool);
        let payload = CreateSellerPayload {
            country_code: Some("USA".to_string()), // Must be exactly 2 chars
            ..minimal_payload("Test Shop")
        };
        let result = create_seller_inner(&state, payload).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    fn full_payload(name: &str) -> CreateSellerPayload {
        CreateSellerPayload {
            email: Some("info@example.com".to_string()),
            phone: Some("+39 02 1234567".to_string()),
            website_url: Some("https://shop.example.com".to_string()),
            street_address: Some("Via Roma 1".to_string()),
            extended_address: Some("Interno 2".to_string()),
            city: Some("Milano".to_string()),
            state_region: Some("MI".to_string()),
            postal_code: Some("20121".to_string()),
            country_code: Some("IT".to_string()),
            ..minimal_payload(name)
        }
    }

    fn update_payload(id: &str, name: &str) -> UpdateSellerPayload {
        UpdateSellerPayload {
            id: id.to_string(),
            name: name.to_string(),
            seller_type: SellerType::Shop,
            email: None,
            phone: None,
            website_url: None,
            street_address: None,
            extended_address: None,
            city: None,
            state_region: None,
            postal_code: None,
            country_code: None,
            created_at: None,
        }
    }

    /// The contacts and the address of a seller, as the database has them. The country is left
    /// out: it is stored by name instead of by code (issue #285).
    async fn stored_details(pool: &SqlitePool, id: &str) -> Vec<Option<String>> {
        let row = sqlx::query(
            "SELECT email, phone, website_url, street_address, extended_address, city, \
                    state_region, postal_code \
             FROM sellers WHERE id = ?1",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("seller should be stored");
        (0..row.len()).map(|column| row.get(column)).collect()
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_store_every_detail_of_a_new_seller(pool: SqlitePool) {
        let state = app_state(pool.clone());

        let created = create_seller_inner(&state, full_payload("Test Shop"))
            .await
            .expect("seller should be created");

        assert_eq!(created.name, "Test Shop");
        assert_eq!(
            stored_details(&pool, created.id.as_ref()).await,
            [
                "info@example.com",
                "+39 02 1234567",
                "https://shop.example.com",
                "Via Roma 1",
                "Interno 2",
                "Milano",
                "MI",
                "20121",
            ]
            .map(|value| Some(value.to_string()))
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_store_the_changed_details_of_a_seller(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let created = create_seller_inner(&state, full_payload("Test Shop"))
            .await
            .expect("seller should be created");
        let id = created.id.to_string();

        update_seller_inner(
            &state,
            UpdateSellerPayload {
                email: Some("new@example.com".to_string()),
                street_address: Some("Hauptstrasse 5".to_string()),
                city: Some("Berlin".to_string()),
                postal_code: Some("10115".to_string()),
                country_code: Some("DE".to_string()),
                ..update_payload(&id, "Test Shop")
            },
        )
        .await
        .expect("seller should be updated");

        assert_eq!(
            stored_details(&pool, &id).await,
            [
                Some("new@example.com"),
                None,
                None,
                Some("Hauptstrasse 5"),
                None,
                Some("Berlin"),
                None,
                Some("10115"),
            ]
            .map(|value| value.map(str::to_string))
        );
        let stored: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sellers WHERE name = ?1")
            .bind("Test Shop")
            .fetch_one(&pool)
            .await
            .expect("count should succeed");
        assert_eq!(stored, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_create_a_seller_when_updating_a_missing_one(pool: SqlitePool) {
        let state = app_state(pool.clone());

        let result =
            update_seller_inner(&state, update_payload("trn:seller:missing", "Missing")).await;

        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "Expected NotFound, got: {:?}",
            result
        );
        let stored: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sellers WHERE id = ?1")
            .bind("trn:seller:missing")
            .fetch_one(&pool)
            .await
            .expect("count should succeed");
        assert_eq!(stored, 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_report_a_conflict_when_the_seller_id_is_taken(pool: SqlitePool) {
        let state = app_state(pool);
        create_seller_inner(&state, minimal_payload("QA Twin"))
            .await
            .expect("first seller should be created");

        let result = create_seller_inner(&state, minimal_payload("QA-Twin")).await;

        assert!(
            matches!(result, Err(CommandError::Conflict { .. })),
            "Expected Conflict, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_still_update_an_existing_seller(pool: SqlitePool) {
        let state = app_state(pool);
        let created = create_seller_inner(&state, minimal_payload("QA Twin"))
            .await
            .expect("seller should be created");

        let updated = update_seller_inner(
            &state,
            UpdateSellerPayload {
                id: created.id.to_string(),
                name: "QA-Twin".to_string(),
                seller_type: SellerType::Shop,
                email: None,
                phone: None,
                website_url: None,
                street_address: None,
                extended_address: None,
                city: None,
                state_region: None,
                postal_code: None,
                country_code: None,
                created_at: None,
            },
        )
        .await
        .expect("update should succeed");

        assert_eq!(updated.id, created.id);
        assert_eq!(updated.name, "QA-Twin");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_block_renaming_a_system_seeded_seller(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let seller_id = "trn:seller:seeded-shop";
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO sellers (id, name, type, created_at, updated_at, version, is_system_seeded)
            VALUES (?1, ?2, 'SHOP', ?3, ?4, 1, 1)
            "#,
        )
        .bind(seller_id)
        .bind("Seeded Shop")
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("seed seller should insert");

        let result = update_seller_inner(
            &state,
            UpdateSellerPayload {
                id: seller_id.to_string(),
                name: "Renamed Shop".to_string(),
                seller_type: SellerType::Shop,
                email: None,
                phone: None,
                website_url: None,
                street_address: None,
                extended_address: None,
                city: None,
                state_region: None,
                postal_code: None,
                country_code: None,
                created_at: None,
            },
        )
        .await;

        assert!(
            matches!(result, Err(CommandError::BusinessRule { .. })),
            "Expected BusinessRule, got: {:?}",
            result
        );
    }

    async fn insert_stored_seller(pool: &SqlitePool, postal_code: Option<&str>) {
        sqlx::query(
            r#"
            INSERT INTO sellers (id, name, type, email, phone, website_url, street_address, city,
                                 state_region, postal_code, country_code)
            VALUES ('trn:seller:test-shop', 'Test Shop', 'SHOP', 'shop@example.com', '12345',
                    'https://example.com', 'Main St 1', 'Turin', 'TO', ?1, 'IT')
            "#,
        )
        .bind(postal_code)
        .execute(pool)
        .await
        .expect("seller should insert");
    }

    /// The raw address columns of the test seller, as a JSON array.
    async fn stored_address(pool: &SqlitePool) -> String {
        sqlx::query_scalar(
            r#"
            SELECT json_array(street_address, city, state_region, postal_code, country_code)
            FROM sellers WHERE id = 'trn:seller:test-shop'
            "#,
        )
        .fetch_one(pool)
        .await
        .expect("seller should exist")
    }

    fn address_update_payload(
        address: Option<Address>,
        country_code: Option<&str>,
    ) -> UpdateSellerPayload {
        UpdateSellerPayload {
            id: "trn:seller:test-shop".to_string(),
            name: "Test Shop".to_string(),
            seller_type: SellerType::Shop,
            email: None,
            phone: None,
            website_url: None,
            street_address: address.as_ref().and_then(|a| a.street_address.clone()),
            extended_address: None,
            city: address.as_ref().and_then(|a| a.city.clone()),
            state_region: address.as_ref().and_then(|a| a.region.clone()),
            postal_code: address.and_then(|a| a.postal_code),
            country_code: country_code.map(str::to_string),
            created_at: None,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_address_when_it_is_sent_back_unchanged(pool: SqlitePool) {
        insert_stored_seller(&pool, Some("10100")).await;
        let before = stored_address(&pool).await;
        let state = app_state(pool.clone());
        let id = SellerId::try_from("trn:seller:test-shop").expect("valid id");
        let address = get_seller_by_id_inner(&state, id.clone())
            .await
            .expect("query should succeed")
            .expect("seller should exist")
            .address;

        update_seller_inner(&state, address_update_payload(address.clone(), Some("IT")))
            .await
            .expect("update should succeed");

        assert_eq!(stored_address(&pool).await, before);
        let reloaded = get_seller_by_id_inner(&state, id)
            .await
            .expect("query should succeed")
            .expect("seller should exist");
        assert_eq!(reloaded.address, address);
    }

    async fn read_address(state: &AppState) -> Option<Address> {
        get_sellers_inner(state)
            .await
            .expect("query should succeed")
            .into_iter()
            .find(|seller| seller.id.as_ref() == "trn:seller:test-shop")
            .expect("seller should exist")
            .address
    }

    fn assert_unknown_country<T: std::fmt::Debug>(result: Result<T, CommandError>) {
        match result {
            Err(CommandError::ValidationError { fields, .. }) => {
                assert!(fields.contains_key("countryCode"), "{fields:?}");
            }
            other => panic!("Expected ValidationError, got: {other:?}"),
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_read_and_keep_an_incomplete_stored_address(pool: SqlitePool) {
        insert_stored_seller(&pool, None).await;
        let before = stored_address(&pool).await;
        let state = app_state(pool.clone());
        let address = read_address(&state).await;
        let country = address.as_ref().and_then(|a| a.country_code());
        assert_eq!(country.map(|c| c.alpha2()), Some("IT"));

        update_seller_inner(&state, address_update_payload(address, Some("IT")))
            .await
            .expect("update should succeed");

        assert_eq!(stored_address(&pool).await, before);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_drop_the_address_when_the_country_is_unknown(pool: SqlitePool) {
        insert_stored_seller(&pool, Some("10100")).await;
        let before = stored_address(&pool).await;
        let state = app_state(pool.clone());
        let address = read_address(&state).await;

        let result = update_seller_inner(&state, address_update_payload(address, Some("ZZ"))).await;

        assert_unknown_country(result);
        assert_eq!(stored_address(&pool).await, before);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_clear_only_the_country(pool: SqlitePool) {
        insert_stored_seller(&pool, Some("10100")).await;
        let state = app_state(pool.clone());
        let address = read_address(&state).await;

        update_seller_inner(&state, address_update_payload(address, None))
            .await
            .expect("update should succeed");

        assert_eq!(
            stored_address(&pool).await,
            r#"["Main St 1","Turin","TO","10100",null]"#
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_an_unreadable_stored_country_until_it_is_replaced(pool: SqlitePool) {
        insert_stored_seller(&pool, Some("10100")).await;
        sqlx::query("UPDATE sellers SET country_code = 'Italy'")
            .execute(&pool)
            .await
            .expect("country should update");
        let before = stored_address(&pool).await;
        let state = app_state(pool.clone());
        let address = read_address(&state).await;

        update_seller_inner(&state, address_update_payload(address.clone(), None))
            .await
            .expect("update should succeed");
        assert_eq!(stored_address(&pool).await, before);

        update_seller_inner(&state, address_update_payload(address, Some("DE")))
            .await
            .expect("update should succeed");
        assert_eq!(stored_address(&pool).await, before.replace("Italy", "DE"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_change_and_clear_a_country_without_an_address(pool: SqlitePool) {
        let state = app_state(pool.clone());
        create_seller_inner(&state, minimal_payload("Test Shop"))
            .await
            .expect("seller should be created");

        for country in [Some("DE"), None] {
            update_seller_inner(&state, address_update_payload(None, country))
                .await
                .expect("update should succeed");

            let read = read_address(&state).await.and_then(|a| a.country_code());
            assert_eq!(read.map(|c| c.alpha2()), country);
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_store_the_country_of_a_seller_without_an_address(pool: SqlitePool) {
        let state = app_state(pool.clone());
        create_seller_inner(
            &state,
            CreateSellerPayload {
                country_code: Some("IT".into()),
                ..minimal_payload("Repro Shop")
            },
        )
        .await
        .unwrap();
        let all: Vec<(String, Option<String>)> =
            sqlx::query_as("SELECT name, country_code FROM sellers WHERE name = 'Repro Shop'")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(all[0].1.as_deref(), Some("IT"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_create_a_seller_with_an_unknown_country(pool: SqlitePool) {
        let state = app_state(pool.clone());

        let result = create_seller_inner(
            &state,
            CreateSellerPayload {
                country_code: Some("ZZ".to_string()),
                ..minimal_payload("Test Shop")
            },
        )
        .await;

        assert_unknown_country(result);
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM sellers WHERE name = 'Test Shop'")
                .fetch_one(&pool)
                .await
                .expect("count should succeed");
        assert_eq!(count, 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_enrich_sellers_with_seeded_and_usage_metadata(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let seller_id = "trn:seller:seeded-shop";
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO sellers (id, name, type, created_at, updated_at, version, is_system_seeded)
            VALUES (?1, ?2, 'SHOP', ?3, ?4, 1, 1)
            "#,
        )
        .bind(seller_id)
        .bind("Seeded Shop")
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("seed seller should insert");

        let sellers = get_sellers_inner(&state)
            .await
            .expect("query should succeed");
        let seeded = sellers
            .into_iter()
            .find(|s| s.id.as_ref() == seller_id)
            .expect("seeded seller should be present");

        assert!(seeded.is_system_seeded);
        assert_eq!(seeded.usage_count, 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_none_when_the_seller_is_missing(pool: SqlitePool) {
        let state = app_state(pool);
        let missing_id = SellerId::try_from("trn:seller:missing").expect("valid seller id");

        let seller = get_seller_by_id_inner(&state, missing_id)
            .await
            .expect("query should succeed");
        assert!(seller.is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_enrich_a_seller_with_seeded_and_usage_metadata(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let seller_id = "trn:seller:seeded-shop";
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO sellers (id, name, type, created_at, updated_at, version, is_system_seeded)
            VALUES (?1, ?2, 'SHOP', ?3, ?4, 1, 1)
            "#,
        )
        .bind(seller_id)
        .bind("Seeded Shop")
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("seed seller should insert");

        let seller_id = SellerId::try_from(seller_id).expect("valid seller id");
        let seller = get_seller_by_id_inner(&state, seller_id)
            .await
            .expect("query should succeed")
            .expect("seller should exist");

        assert!(seller.is_system_seeded);
        assert_eq!(seller.usage_count, 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_deleting_a_missing_seller(pool: SqlitePool) {
        let state = app_state(pool);
        let missing_id = SellerId::try_from("trn:seller:missing").expect("valid seller id");

        let result = delete_seller_inner(&state, missing_id).await;
        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "Expected NotFound, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_remove_an_existing_seller(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let seller_id = "trn:seller:delete-me";
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO sellers (id, name, type, created_at, updated_at, version, is_system_seeded)
            VALUES (?1, ?2, 'SHOP', ?3, ?4, 1, 0)
            "#,
        )
        .bind(seller_id)
        .bind("Delete Me")
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("seller should insert");

        let seller_id = SellerId::try_from(seller_id).expect("valid seller id");
        delete_seller_inner(&state, seller_id)
            .await
            .expect("delete should succeed");

        let remaining: Option<String> = sqlx::query_scalar("SELECT id FROM sellers WHERE id = ?1")
            .bind("trn:seller:delete-me")
            .fetch_optional(&pool)
            .await
            .expect("query should succeed");

        assert!(remaining.is_none(), "seller should have been removed");
    }

    fn merge_args(source_id: &str, target_id: &str) -> MergeSellerArgs {
        MergeSellerArgs {
            source_id: SellerId::try_from(source_id).expect("source id should be valid"),
            target_id: SellerId::try_from(target_id).expect("target id should be valid"),
        }
    }

    async fn insert_seller(
        pool: &SqlitePool,
        id: &str,
        name: &str,
        seeded: bool,
    ) -> Result<(), sqlx::Error> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO sellers (id, name, type, created_at, updated_at, version, is_system_seeded)
            VALUES (?1, ?2, 'SHOP', ?3, ?4, 1, ?5)
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(&now)
        .bind(&now)
        .bind(if seeded { 1 } else { 0 })
        .execute(pool)
        .await
        .map(|_| ())
    }

    async fn insert_collection_item_graph(
        pool: &SqlitePool,
        manufacturer_id: &str,
        railway_model_id: &str,
        collection_id: &str,
        collection_item_id: &str,
    ) -> Result<(), sqlx::Error> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            r#"
            INSERT INTO manufacturers (id, name, created_at, updated_at, version)
            VALUES (?1, ?2, ?3, ?4, 1)
            "#,
        )
        .bind(manufacturer_id)
        .bind("Merge Test Manufacturer")
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO railway_models (
                id,
                manufacturer_id,
                product_code,
                power_method,
                scale,
                epoch,
                category,
                created_at,
                updated_at,
                version
            )
            VALUES (?1, ?2, 'MT-001', 'DC', 'H0', 'V', 'LOCOMOTIVES', ?3, ?4, 1)
            "#,
        )
        .bind(railway_model_id)
        .bind(manufacturer_id)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO collections (id, name, created_at, updated_at, version)
            VALUES (?1, 'Merge Test Collection', ?2, ?3, 1)
            "#,
        )
        .bind(collection_id)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await?;

        sqlx::query(
            r#"
            INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
            VALUES (?1, ?2, ?3, '2026-01-01')
            "#,
        )
        .bind(collection_item_id)
        .bind(collection_id)
        .bind(railway_model_id)
        .execute(pool)
        .await
        .map(|_| ())
    }

    async fn insert_purchase_info(
        pool: &SqlitePool,
        id: &str,
        collection_item_id: &str,
        seller_id: Option<&str>,
        buyer_id: Option<&str>,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO purchase_infos (id, collection_item_id, purchase_date, seller_id, buyer_id)
            VALUES (?1, ?2, '2026-01-02', ?3, ?4)
            "#,
        )
        .bind(id)
        .bind(collection_item_id)
        .bind(seller_id)
        .bind(buyer_id)
        .execute(pool)
        .await
        .map(|_| ())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_relink_seller_and_buyer_and_delete_the_source(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let source_id = "trn:seller:merge-source";
        let target_id = "trn:seller:merge-target";
        let manufacturer_id = "trn:manufacturer:merge-tests";
        let railway_model_id = "trn:railway-model:merge-tests";
        let collection_id = "trn:collection:merge-tests";
        let collection_item_id = "trn:collection-item:merge-tests";

        insert_seller(&pool, source_id, "Merge Source", false)
            .await
            .expect("source should insert");
        insert_seller(&pool, target_id, "Merge Target", false)
            .await
            .expect("target should insert");
        insert_collection_item_graph(
            &pool,
            manufacturer_id,
            railway_model_id,
            collection_id,
            collection_item_id,
        )
        .await
        .expect("purchase graph should insert");
        insert_purchase_info(
            &pool,
            "trn:purchase:merge-seller-ref",
            collection_item_id,
            Some(source_id),
            None,
        )
        .await
        .expect("seller purchase info should insert");
        let second_item_id = "trn:collection-item:merge-tests-2";
        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date) \
             VALUES (?1, ?2, ?3, '2026-01-01')",
        )
        .bind(second_item_id)
        .bind(collection_id)
        .bind(railway_model_id)
        .execute(&pool)
        .await
        .expect("second item should insert");
        insert_purchase_info(
            &pool,
            "trn:purchase:merge-buyer-ref",
            second_item_id,
            None,
            Some(source_id),
        )
        .await
        .expect("buyer purchase info should insert");

        let result = merge_sellers_inner(&state, merge_args(source_id, target_id))
            .await
            .expect("merge should succeed");

        assert_eq!(result.source_id, source_id);
        assert_eq!(result.target_id, target_id);
        assert_eq!(result.relinked_count, 2);

        let source_exists =
            sqlx::query_scalar::<_, i64>("SELECT COUNT(1) FROM sellers WHERE id = ?1")
                .bind(source_id)
                .fetch_one(&pool)
                .await
                .expect("source count query should work");
        assert_eq!(source_exists, 0, "source seller should be deleted");

        let source_references = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(1) FROM purchase_infos WHERE seller_id = ?1 OR buyer_id = ?1",
        )
        .bind(source_id)
        .fetch_one(&pool)
        .await
        .expect("source reference count query should work");
        assert_eq!(source_references, 0, "source references should be relinked");

        let target_references = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(1) FROM purchase_infos WHERE seller_id = ?1 OR buyer_id = ?1",
        )
        .bind(target_id)
        .fetch_one(&pool)
        .await
        .expect("target reference count query should work");
        assert_eq!(
            target_references, 2,
            "target should receive both references"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_business_rule_error_when_merging_the_same_id(pool: SqlitePool) {
        let state = app_state(pool);
        let shared_id = "trn:seller:merge-shared";

        let result = merge_sellers_inner(&state, merge_args(shared_id, shared_id)).await;

        assert!(
            matches!(result, Err(CommandError::BusinessRule { .. })),
            "Expected BusinessRule, got: {:?}",
            result
        );
    }

    fn assert_unusable_name<T: std::fmt::Debug>(result: Result<T, CommandError>) {
        match result {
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
    async fn it_should_not_create_a_seller_with_a_symbols_only_name(pool: SqlitePool) {
        let state = app_state(pool.clone());

        for name in ["!!!", "...", "   "] {
            assert_unusable_name(create_seller_inner(&state, minimal_payload(name)).await);
        }

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM sellers WHERE id = 'trn:seller:'")
                .fetch_one(&pool)
                .await
                .expect("count should succeed");
        assert_eq!(count, 0);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_create_a_seller_with_a_name_in_another_alphabet(pool: SqlitePool) {
        let state = app_state(pool);

        let seller = create_seller_inner(&state, minimal_payload("鉄道模型"))
            .await
            .expect("seller should be created");

        assert_eq!(seller.id.as_ref(), "trn:seller:tie-dao-mo-xing");
    }

    /// Older versions stored such sellers, and the user must be able to get rid of them.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_delete_or_merge_a_stored_seller_with_an_empty_id(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let empty_id = SellerId("trn:seller:".to_string());
        let target_id = "trn:seller:target";
        insert_seller(&pool, target_id, "Target", false)
            .await
            .expect("target should insert");

        insert_seller(&pool, empty_id.as_ref(), "!!!", false)
            .await
            .expect("seller should insert");
        delete_seller_inner(&state, empty_id.clone())
            .await
            .expect("delete should succeed");

        insert_seller(&pool, empty_id.as_ref(), "!!!", false)
            .await
            .expect("seller should insert again after the delete");
        let args = MergeSellerArgs {
            source_id: empty_id.clone(),
            target_id: SellerId::try_from(target_id).expect("valid id"),
        };
        merge_sellers_inner(&state, args)
            .await
            .expect("merge should succeed");

        let stored = get_seller_by_id_inner(&state, empty_id)
            .await
            .expect("query should succeed");
        assert!(stored.is_none(), "{stored:?}");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_for_a_missing_merge_source(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let source_id = "trn:seller:missing-source";
        let target_id = "trn:seller:existing-target";

        insert_seller(&pool, target_id, "Existing Target", false)
            .await
            .expect("target should insert");

        let result = merge_sellers_inner(&state, merge_args(source_id, target_id)).await;

        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "Expected NotFound, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_for_a_missing_merge_target(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let source_id = "trn:seller:existing-source";
        let target_id = "trn:seller:missing-target";

        insert_seller(&pool, source_id, "Existing Source", false)
            .await
            .expect("source should insert");

        let result = merge_sellers_inner(&state, merge_args(source_id, target_id)).await;

        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "Expected NotFound, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_business_rule_error_when_merging_a_seeded_seller(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let source_id = "trn:seller:seeded-source";
        let target_id = "trn:seller:normal-target";

        insert_seller(&pool, source_id, "Seeded Source", true)
            .await
            .expect("seeded source should insert");
        insert_seller(&pool, target_id, "Normal Target", false)
            .await
            .expect("target should insert");

        let result = merge_sellers_inner(&state, merge_args(source_id, target_id)).await;

        assert!(
            matches!(result, Err(CommandError::BusinessRule { .. })),
            "Expected BusinessRule, got: {:?}",
            result
        );
    }

    // ── renamed sellers ──────────────────────────────────────────────────

    fn rename_payload(id: &SellerId, name: &str) -> UpdateSellerPayload {
        UpdateSellerPayload {
            id: id.to_string(),
            name: name.to_string(),
            seller_type: SellerType::Shop,
            email: None,
            phone: None,
            website_url: None,
            street_address: None,
            extended_address: None,
            city: None,
            state_region: None,
            postal_code: None,
            country_code: None,
            created_at: None,
        }
    }

    /// The id and name of all the sellers.
    async fn stored_sellers(pool: &SqlitePool) -> Vec<(String, String)> {
        sqlx::query_as("SELECT id, name FROM sellers ORDER BY id")
            .fetch_all(pool)
            .await
            .expect("sellers should be read")
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_rename_a_seller(pool: SqlitePool) {
        let state = app_state(pool);
        let s = create_seller_inner(&state, minimal_payload("Repro Shop"))
            .await
            .unwrap();
        let r = update_seller_inner(
            &state,
            UpdateSellerPayload {
                id: s.id.to_string(),
                name: "Repro Shop Milano".into(),
                seller_type: SellerType::Shop,
                email: None,
                phone: None,
                website_url: None,
                street_address: None,
                extended_address: None,
                city: None,
                state_region: None,
                postal_code: None,
                country_code: None,
                created_at: None,
            },
        )
        .await;
        assert!(r.is_ok(), "{r:?}");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_touch_a_renamed_seller_when_its_old_name_is_used_again(
        pool: SqlitePool,
    ) {
        let state = app_state(pool.clone());
        let renamed = create_seller_inner(&state, minimal_payload("Old Shop"))
            .await
            .expect("seller should be created");
        update_seller_inner(&state, rename_payload(&renamed.id, "New Shop"))
            .await
            .expect("seller should be renamed");

        create_seller_inner(&state, minimal_payload("Old Shop"))
            .await
            .expect("the old name should be free");

        assert_eq!(
            stored_sellers(&pool).await,
            [
                ("trn:seller:old-shop".to_string(), "New Shop".to_string()),
                ("trn:seller:old-shop-2".to_string(), "Old Shop".to_string()),
            ]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_a_new_seller_with_the_name_of_a_renamed_one(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let renamed = create_seller_inner(&state, minimal_payload("Old Shop"))
            .await
            .expect("seller should be created");
        update_seller_inner(&state, rename_payload(&renamed.id, "New Shop"))
            .await
            .expect("seller should be renamed");

        let result = create_seller_inner(&state, minimal_payload("New-Shop")).await;

        assert!(
            matches!(result, Err(CommandError::Conflict { .. })),
            "Expected Conflict, got: {result:?}"
        );
        assert_eq!(
            stored_sellers(&pool).await,
            [("trn:seller:old-shop".to_string(), "New Shop".to_string())]
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_to_rename_a_seller_to_the_name_of_another(pool: SqlitePool) {
        let state = app_state(pool.clone());
        create_seller_inner(&state, minimal_payload("First Shop"))
            .await
            .expect("first seller should be created");
        let second = create_seller_inner(&state, minimal_payload("Second Shop"))
            .await
            .expect("second seller should be created");

        let result = update_seller_inner(&state, rename_payload(&second.id, "first shop")).await;

        assert!(
            matches!(result, Err(CommandError::Conflict { .. })),
            "Expected Conflict, got: {result:?}"
        );
        assert_eq!(stored_sellers(&pool).await[1].1, "Second Shop");
    }

    async fn add_seller(pool: &SqlitePool, id: &str, is_seeded: bool, favourite: Option<bool>) {
        sqlx::query(
            "INSERT INTO sellers (id, name, type, is_system_seeded, is_favourite) \
             VALUES (?1, ?1, 'SHOP', ?2, ?3)",
        )
        .bind(id)
        .bind(is_seeded)
        .bind(favourite)
        .execute(pool)
        .await
        .expect("seller should insert");
    }

    async fn stored_favourite(pool: &SqlitePool, id: &str) -> Option<bool> {
        sqlx::query_scalar("SELECT is_favourite FROM sellers WHERE id = ?1")
            .bind(id)
            .fetch_one(pool)
            .await
            .expect("seller should be stored")
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_and_remove_a_built_in_favourite(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = SellerId("trn:seller:built-in".to_string());
        add_seller(&pool, &id.0, true, None).await;

        for is_favourite in [true, false, true] {
            set_seller_favourite_inner(&state, id.clone(), is_favourite)
                .await
                .expect("the favourite should be saved");

            assert_eq!(stored_favourite(&pool, &id.0).await, Some(is_favourite));
            let sellers = get_sellers_inner(&state).await.expect("sellers");
            assert_eq!(sellers[0].is_favourite, is_favourite);
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_find_a_missing_seller_to_favour(pool: SqlitePool) {
        let id = SellerId("trn:seller:missing".to_string());

        let result = set_seller_favourite_inner(&app_state(pool), id, true).await;

        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "{result:?}"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_a_favourite_when_the_seller_is_edited(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = "trn:seller:shop";
        add_seller(&pool, id, false, Some(true)).await;

        update_seller_inner(&state, update_payload(id, "New name"))
            .await
            .expect("seller should be updated");

        assert_eq!(stored_favourite(&pool, id).await, Some(true));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_merge_a_favourite_into_an_undecided_seller_only(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let source_id = "trn:seller:source";
        let target_id = "trn:seller:target";
        let cases = [
            (Some(true), None, Some(true)),
            (Some(false), None, Some(false)),
            (Some(true), Some(false), Some(false)),
            (None, Some(true), Some(true)),
            (None, None, None),
        ];
        for (source, target, expected) in cases {
            add_seller(&pool, source_id, false, source).await;
            add_seller(&pool, target_id, false, target).await;
            let args = MergeSellerArgs {
                source_id: SellerId(source_id.to_string()),
                target_id: SellerId(target_id.to_string()),
            };

            merge_sellers_inner(&state, args).await.expect("a merge");

            assert_eq!(stored_favourite(&pool, target_id).await, expected);
            sqlx::query("DELETE FROM sellers")
                .execute(&pool)
                .await
                .expect("delete");
        }
    }
}
