use crate::accessories::application::railway_tracks::{
    AddTrackPurchaseInput, AddTrackPurchaseUseCase, CreateTrackInventoryUseCase,
    CreateTrackProductInput, CreateTrackProductUseCase, DeleteTrackInventoryUseCase,
    DeleteTrackProductInput, DeleteTrackProductTranslationInput,
    DeleteTrackProductTranslationUseCase, DeleteTrackProductUseCase, DeleteTrackPurchaseUseCase,
    NewTrackInventoryInput, RenameTrackInventoryInput, RenameTrackInventoryUseCase,
    SetTrackItemQuantityInput, SetTrackItemQuantityUseCase, UpdateTrackProductInput,
    UpdateTrackProductUseCase, UpdateTrackPurchaseInput, UpdateTrackPurchaseUseCase,
    UpsertTrackProductTranslationInput, UpsertTrackProductTranslationUseCase,
};
use crate::accessories::domain::railway_tracks::TracksInventoryUowExt;
use crate::accessories::domain::railway_tracks::{TrackId, TrackInventoryId, TrackPurchaseId};
use crate::accessories::interface::railway_tracks::command_args::{
    AddTrackPurchaseArgs, CreateTrackProductArgs, DeleteTrackProductArgs,
    DeleteTrackProductTranslationArgs, DeleteTrackPurchaseArgs, NewTrackInventoryArgs,
    RenameTrackInventoryArgs, SetItemRequiredArgs, SetTrackItemQuantityArgs,
    UpdateTrackProductArgs, UpdateTrackPurchaseArgs, UpsertTrackProductTranslationArgs,
};
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::media::domain::ImageKind;
use crate::media::interface::command_handlers::discard_product_image;
use crate::purchases::application::ValuePurchase;
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::state::AppState;
use garde::Validate;
use std::convert::TryInto;
use tracing::info;

pub async fn create_railway_track_inventory_inner(
    state: &AppState,
    input: NewTrackInventoryArgs,
) -> Result<TrackInventoryId, CommandError> {
    info!("Creating track inventory: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;
    let id_provider = RuntimeIdProvider::new();

    let input: NewTrackInventoryInput = input.try_into()?;

    let id = CreateTrackInventoryUseCase::execute(&mut unit_of_work, id_provider, input).await?;

    unit_of_work.commit().await?;

    Ok(id)
}

/// Command handler to create a new track inventory.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments required to create a new track inventory.
///
/// # Returns
/// the ID of the newly created track inventory.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_railway_track_inventory(
    state: tauri::State<'_, AppState>,
    input: NewTrackInventoryArgs,
) -> Result<TrackInventoryId, CommandError> {
    create_railway_track_inventory_inner(&state, input).await
}

pub async fn rename_railway_track_inventory_inner(
    state: &AppState,
    input: RenameTrackInventoryArgs,
) -> Result<(), CommandError> {
    info!("Renaming track inventory: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: RenameTrackInventoryInput = input.try_into()?;

    RenameTrackInventoryUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to rename an existing track inventory.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments required to rename a track inventory.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn rename_railway_track_inventory(
    state: tauri::State<'_, AppState>,
    input: RenameTrackInventoryArgs,
) -> Result<(), CommandError> {
    rename_railway_track_inventory_inner(&state, input).await
}

pub async fn add_railway_track_purchase_inner(
    state: &AppState,
    input: AddTrackPurchaseArgs,
) -> Result<TrackPurchaseId, CommandError> {
    info!("Adding track purchase: {:?}", input);
    input.validate()?;

    let input: AddTrackPurchaseInput = input.try_into()?;
    let quote = state
        .pricing()
        .quote([input.price.currency], input.purchase_date)
        .await?;

    let mut unit_of_work = state.unit_of_work().await?;
    let id_provider = RuntimeIdProvider::new();

    let id = AddTrackPurchaseUseCase::execute(&mut unit_of_work, id_provider, input).await?;
    ValuePurchase::execute(&mut unit_of_work, PurchaseKind::Track, id.as_ref(), &quote).await?;

    unit_of_work.commit().await?;

    Ok(id)
}

/// Command handler to add a purchase to an existing track inventory.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments required to add a track purchase.
///
/// # Returns
/// the ID of the newly added track purchase.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_railway_track_purchase(
    state: tauri::State<'_, AppState>,
    input: AddTrackPurchaseArgs,
) -> Result<TrackPurchaseId, CommandError> {
    add_railway_track_purchase_inner(&state, input).await
}

pub async fn update_railway_track_purchase_inner(
    state: &AppState,
    input: UpdateTrackPurchaseArgs,
) -> Result<(), CommandError> {
    info!("Updating track purchase: {:?}", input);
    input.validate()?;

    let input: UpdateTrackPurchaseInput = input.try_into()?;
    let purchase_id = input.purchase_id.clone();
    let current = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find(PurchaseKind::Track, purchase_id.as_ref())
        .await?;
    let quote = state
        .pricing()
        .quote_change(current.as_ref(), input.price.currency, input.purchase_date)
        .await?;

    let mut unit_of_work = state.unit_of_work().await?;

    UpdateTrackPurchaseUseCase::execute(&mut unit_of_work, input).await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::Track,
        purchase_id.as_ref(),
        &quote,
    )
    .await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to change a purchase of a track inventory.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The new content of the purchase.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_track_purchase(
    state: tauri::State<'_, AppState>,
    input: UpdateTrackPurchaseArgs,
) -> Result<(), CommandError> {
    update_railway_track_purchase_inner(&state, input).await
}

pub async fn delete_railway_track_purchase_inner(
    state: &AppState,
    input: DeleteTrackPurchaseArgs,
) -> Result<(), CommandError> {
    info!("Deleting track purchase: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    DeleteTrackPurchaseUseCase::execute(&mut unit_of_work, &input.inventory_id, &input.purchase_id)
        .await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to delete a purchase of a track inventory.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The inventory and the purchase to delete.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_railway_track_purchase(
    state: tauri::State<'_, AppState>,
    input: DeleteTrackPurchaseArgs,
) -> Result<(), CommandError> {
    delete_railway_track_purchase_inner(&state, input).await
}

pub async fn set_railway_track_item_quantity_inner(
    state: &AppState,
    input: SetTrackItemQuantityArgs,
) -> Result<(), CommandError> {
    info!("Setting track item quantity: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: SetTrackItemQuantityInput = input.try_into()?;

    SetTrackItemQuantityUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to set quantity for a track item in an inventory.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments required to set the track item quantity.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_railway_track_item_quantity(
    state: tauri::State<'_, AppState>,
    input: SetTrackItemQuantityArgs,
) -> Result<(), CommandError> {
    set_railway_track_item_quantity_inner(&state, input).await
}

pub async fn delete_railway_track_inventory_inner(
    state: &AppState,
    id: TrackInventoryId,
) -> Result<(), CommandError> {
    info!("Deleting track inventory: {:?}", id);

    let mut unit_of_work = state.unit_of_work().await?;

    DeleteTrackInventoryUseCase::execute(&mut unit_of_work, &id).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to delete a track inventory.
///
/// # Arguments
/// - `state`: The application state.
/// - `id`: The ID of the inventory to delete.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_railway_track_inventory(
    state: tauri::State<'_, AppState>,
    id: TrackInventoryId,
) -> Result<(), CommandError> {
    delete_railway_track_inventory_inner(&state, id).await
}

pub async fn create_railway_track_product_inner(
    state: &AppState,
    input: CreateTrackProductArgs,
) -> Result<TrackId, CommandError> {
    info!("Creating track product: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: CreateTrackProductInput = input.try_into()?;

    let id = CreateTrackProductUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(id)
}

/// Command handler to create a new track product.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments required to create a new track product.
///
/// # Returns
/// the ID of the newly created track product.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_railway_track_product(
    state: tauri::State<'_, AppState>,
    input: CreateTrackProductArgs,
) -> Result<TrackId, CommandError> {
    create_railway_track_product_inner(&state, input).await
}

pub async fn update_railway_track_product_inner(
    state: &AppState,
    input: UpdateTrackProductArgs,
) -> Result<(), CommandError> {
    info!("Updating track product: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: UpdateTrackProductInput = input.try_into()?;

    UpdateTrackProductUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to update an existing track product.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_track_product(
    state: tauri::State<'_, AppState>,
    input: UpdateTrackProductArgs,
) -> Result<(), CommandError> {
    update_railway_track_product_inner(&state, input).await
}

pub async fn delete_railway_track_product_inner(
    state: &AppState,
    input: DeleteTrackProductArgs,
) -> Result<(), CommandError> {
    info!("Deleting track product: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: DeleteTrackProductInput = input.into();

    let image = ImageKind::Track(input.track_id.clone());
    DeleteTrackProductUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;
    discard_product_image(state, &image).await;

    Ok(())
}

/// Command handler to delete an existing track product.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_railway_track_product(
    state: tauri::State<'_, AppState>,
    input: DeleteTrackProductArgs,
) -> Result<(), CommandError> {
    delete_railway_track_product_inner(&state, input).await
}

pub async fn upsert_railway_track_product_translation_inner(
    state: &AppState,
    input: UpsertTrackProductTranslationArgs,
) -> Result<(), CommandError> {
    info!("Upserting track product translation: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: UpsertTrackProductTranslationInput = input.into();

    UpsertTrackProductTranslationUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to upsert one translation for a track product.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn upsert_railway_track_product_translation(
    state: tauri::State<'_, AppState>,
    input: UpsertTrackProductTranslationArgs,
) -> Result<(), CommandError> {
    upsert_railway_track_product_translation_inner(&state, input).await
}

pub async fn delete_railway_track_product_translation_inner(
    state: &AppState,
    input: DeleteTrackProductTranslationArgs,
) -> Result<(), CommandError> {
    info!("Deleting track product translation: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: DeleteTrackProductTranslationInput = input.into();

    DeleteTrackProductTranslationUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to delete one translation for a track product.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_railway_track_product_translation(
    state: tauri::State<'_, AppState>,
    input: DeleteTrackProductTranslationArgs,
) -> Result<(), CommandError> {
    delete_railway_track_product_translation_inner(&state, input).await
}

pub async fn set_railway_track_item_required_inner(
    state: &AppState,
    input: SetItemRequiredArgs,
) -> Result<(), CommandError> {
    info!("Setting required quantity: {:?}", input);

    if input.required < 0 {
        return Err(CommandError::validation_field(
            "required",
            "Required quantity cannot be negative",
        ));
    }

    let mut unit_of_work = state.unit_of_work().await?;

    {
        let mut repo = unit_of_work.track_inventories_repo();
        let inventory = repo
            .find_by_id(&input.inventory_id)
            .await
            .map_err(CommandError::from)?
            .ok_or_else(|| {
                CommandError::not_found(format!("Track inventory {} not found", input.inventory_id))
            })?;
        let mut inventory = inventory;
        inventory
            .set_item_required(input.track_id.clone(), input.required)
            .map_err(CommandError::from)?;

        if !inventory.inventory.contains_key(&input.track_id) {
            return Err(CommandError::not_found(format!(
                "Track item {} not found in inventory {}",
                input.track_id, input.inventory_id
            )));
        }

        repo.save(&mut inventory)
            .await
            .map_err(CommandError::from)?;
    }

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to set the required quantity for a track item.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments specifying inventory, track, and required quantity.
///
/// # Returns
/// Unit type on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_railway_track_item_required(
    state: tauri::State<'_, AppState>,
    input: SetItemRequiredArgs,
) -> Result<(), CommandError> {
    set_railway_track_item_required_inner(&state, input).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::core::domain::Language;
    use crate::core::domain::currency::Currency;
    use crate::core::domain::monetary_amount::MonetaryAmount;
    use crate::purchases::application::pricing_testing::pricing_with;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;
    use rust_decimal_macros::dec;
    use sqlx::SqlitePool;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_persist_a_new_inventory_and_return_its_id(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let input = NewTrackInventoryArgs {
            name: "Command Handler Inventory".to_string(),
            description: Some("Created from command handler test".to_string()),
        };

        let created_id = create_railway_track_inventory_inner(&state, input)
            .await
            .expect("create should succeed");

        let row = sqlx::query_as::<_, (String, Option<String>)>(
            "SELECT name, description FROM track_inventories WHERE id = ?1",
        )
        .bind(created_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("created inventory should be persisted");

        assert_eq!(row.0, "Command Handler Inventory");
        assert_eq!(row.1.as_deref(), Some("Created from command handler test"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_update_the_persisted_name_on_rename(pool: SqlitePool) {
        let state = app_state(pool.clone());

        let created_id = create_railway_track_inventory_inner(
            &state,
            NewTrackInventoryArgs {
                name: "Initial Name".to_string(),
                description: Some("Rename flow".to_string()),
            },
        )
        .await
        .expect("create should succeed");

        rename_railway_track_inventory_inner(
            &state,
            RenameTrackInventoryArgs {
                id: created_id.clone(),
                new_name: "Renamed By Handler".to_string(),
            },
        )
        .await
        .expect("rename should succeed");

        let persisted_name: String =
            sqlx::query_scalar("SELECT name FROM track_inventories WHERE id = ?1")
                .bind(created_id.to_string())
                .fetch_one(&pool)
                .await
                .expect("renamed inventory should be persisted");

        assert_eq!(persisted_name, "Renamed By Handler");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_persist_a_purchase_and_return_its_id(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let input = AddTrackPurchaseArgs {
            id: TrackInventoryId::try_from(
                "trn:track-inventory:00000000-0000-0000-0000-000000000001",
            )
            .expect("valid inventory id"),
            track_id: TrackId::try_from("trn:track:acme:60100").expect("valid track id"),
            quantity: 2,
            price: MonetaryAmount::new(1234, Currency::EUR),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2025, 1, 1).expect("valid date"),
        };

        let purchase_id = add_railway_track_purchase_inner(&state, input)
            .await
            .expect("add purchase should succeed");

        let row =
            sqlx::query_as::<_, (String, i64, i64, String)>(
                "SELECT track_id, quantity, price_amount, price_currency FROM track_purchases WHERE id = ?1",
            )
            .bind(purchase_id.to_string())
            .fetch_one(&pool)
            .await
            .expect("created purchase should be persisted");

        assert_eq!(row.0, "trn:track:acme:60100");
        assert_eq!(row.1, 2);
        assert_eq!(row.2, 1234);
        assert_eq!(row.3, "EUR");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_update_the_item_quantity(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let inventory_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .expect("valid inventory id");
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");

        set_railway_track_item_quantity_inner(
            &state,
            SetTrackItemQuantityArgs {
                inventory_id: inventory_id.clone(),
                track_id: track_id.clone(),
                quantity: 9,
            },
        )
        .await
        .expect("set quantity should succeed");

        let quantity: i64 = sqlx::query_scalar(
            "SELECT quantity FROM track_inventory_items WHERE inventory_id = ?1 AND track_id = ?2",
        )
        .bind(inventory_id.to_string())
        .bind(track_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("updated quantity should be queryable");

        assert_eq!(quantity, 9);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_persist_created_tracks_with_their_own_id(pool: SqlitePool) {
        let state = app_state(pool.clone());

        for (product_code, expected_id) in [
            ("60199", "trn:track:acme:60199"),
            ("R 200", "trn:track:acme:r-200"),
        ] {
            let args = CreateTrackProductArgs {
                lang: Language::English,
                manufacturer_id: ManufacturerId::try_from("trn:manufacturer:acme")
                    .expect("valid manufacturer id"),
                product_code: product_code.to_string(),
                description: Some("Command handler track".to_string()),
                details: Some("Created in command handler test".to_string()),
                track_type: crate::accessories::domain::railway_tracks::TrackType::Straight,
                track_code: crate::accessories::domain::railway_tracks::TrackCode::Code100,
                with_roadbed: false,
                length: None,
                radius: None,
            };

            let track_id = create_railway_track_product_inner(&state, args)
                .await
                .expect("create track product should succeed");
            assert_eq!(track_id.as_ref(), expected_id);

            let row = sqlx::query_as::<_, (String, String, String)>(
                "SELECT p.manufacturer_id, p.product_code, t.description FROM track_products p \
                 JOIN track_product_translations t ON t.track_id = p.track_id WHERE p.track_id = ?1",
            )
            .bind(expected_id)
            .fetch_one(&pool)
            .await
            .expect("created track product should be persisted");

            assert_eq!(row.0, "trn:manufacturer:acme");
            assert_eq!(row.1, product_code);
            assert_eq!(row.2, "Command handler track");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_update_an_existing_track(pool: SqlitePool) {
        let state = app_state(pool.clone());

        update_railway_track_product_inner(
            &state,
            UpdateTrackProductArgs {
                track_id: TrackId::try_from("trn:track:acme:60100").expect("valid track id"),
                manufacturer_id: ManufacturerId::try_from("trn:manufacturer:acme")
                    .expect("valid manufacturer id"),
                product_code: "60100-UPDATED".to_string(),
                track_type: crate::accessories::domain::railway_tracks::TrackType::Curve,
                track_code: crate::accessories::domain::railway_tracks::TrackCode::Code83,
                with_roadbed: true,
                length: None,
                radius: None,
            },
        )
        .await
        .expect("update track product should succeed");

        let row = sqlx::query_as::<_, (String, i64)>(
            "SELECT product_code, with_roadbed FROM track_products WHERE track_id = ?1",
        )
        .bind("trn:track:acme:60100")
        .fetch_one(&pool)
        .await
        .expect("updated track product should be persisted");

        assert_eq!(row.0, "60100-UPDATED");
        assert_eq!(row.1, 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_reject_a_negative_required_quantity(pool: SqlitePool) {
        let state = app_state(pool);
        let input = SetItemRequiredArgs {
            inventory_id: TrackInventoryId::try_from(
                "trn:track-inventory:00000000-0000-0000-0000-000000000001",
            )
            .expect("valid inventory id"),
            track_id: TrackId::try_from("trn:track:acme:60100").expect("valid track id"),
            required: -1,
        };

        let result = set_railway_track_item_required_inner(&state, input).await;

        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_return_not_found_when_requiring_a_missing_item(pool: SqlitePool) {
        let state = app_state(pool);
        let input = SetItemRequiredArgs {
            inventory_id: TrackInventoryId::try_from(
                "trn:track-inventory:00000000-0000-0000-0000-000000000001",
            )
            .expect("valid inventory id"),
            track_id: TrackId::try_from("trn:track:acme:99999").expect("valid track id"),
            required: 3,
        };

        let result = set_railway_track_item_required_inner(&state, input).await;

        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "Expected NotFound, got: {:?}",
            result
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_update_the_required_quantity_of_an_existing_row(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let inventory_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .expect("valid inventory id");
        let track_id = TrackId::try_from("trn:track:acme:60100").expect("valid track id");

        let input = SetItemRequiredArgs {
            inventory_id: inventory_id.clone(),
            track_id: track_id.clone(),
            required: 7,
        };

        set_railway_track_item_required_inner(&state, input)
            .await
            .expect("update should succeed");

        let required: i64 = sqlx::query_scalar(
            "SELECT required FROM track_inventory_items WHERE inventory_id = ?1 AND track_id = ?2",
        )
        .bind(inventory_id.to_string())
        .bind(track_id.to_string())
        .fetch_one(&pool)
        .await
        .expect("required should be queryable");

        assert_eq!(required, 7);
    }

    const INVENTORY: &str = "trn:track-inventory:00000000-0000-0000-0000-000000000001";

    fn inventory_id() -> TrackInventoryId {
        TrackInventoryId::try_from(INVENTORY).expect("valid inventory id")
    }

    fn track(code: &str) -> TrackId {
        TrackId::try_from(format!("trn:track:acme:{code}").as_str()).expect("valid track id")
    }

    async fn add(state: &AppState, quantity: i64) -> TrackPurchaseId {
        add_railway_track_purchase_inner(
            state,
            AddTrackPurchaseArgs {
                id: inventory_id(),
                track_id: track("60100"),
                quantity,
                price: MonetaryAmount::new(1000, Currency::EUR),
                seller_id: None,
                purchase_date: NaiveDate::from_ymd_opt(2025, 1, 1).expect("valid date"),
            },
        )
        .await
        .expect("add purchase should succeed")
    }

    fn change(purchase_id: &TrackPurchaseId, code: &str, quantity: i64) -> UpdateTrackPurchaseArgs {
        UpdateTrackPurchaseArgs {
            inventory_id: inventory_id(),
            purchase_id: purchase_id.clone(),
            track_id: track(code),
            quantity,
            price: MonetaryAmount::new(2500, Currency::USD),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2025, 2, 3).expect("valid date"),
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_refuse_a_purchase_in_the_future(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = add(&state, 1).await;
        let before = stock(&pool, "60100").await;
        let purchase_date = NaiveDate::from_ymd_opt(2099, 12, 31).expect("valid date");

        let added = add_railway_track_purchase_inner(
            &state,
            AddTrackPurchaseArgs {
                id: inventory_id(),
                track_id: track("60100"),
                quantity: 5,
                price: MonetaryAmount::new(1000, Currency::EUR),
                seller_id: None,
                purchase_date,
            },
        )
        .await;
        let updated = update_railway_track_purchase_inner(
            &state,
            UpdateTrackPurchaseArgs {
                purchase_date,
                ..change(&id, "60100", 5)
            },
        )
        .await;

        assert!(matches!(added, Err(CommandError::ValidationError { .. })));
        assert!(matches!(updated, Err(CommandError::ValidationError { .. })));
        assert_eq!(stock(&pool, "60100").await, before);
    }

    fn removal(purchase_id: &TrackPurchaseId) -> DeleteTrackPurchaseArgs {
        DeleteTrackPurchaseArgs {
            inventory_id: inventory_id(),
            purchase_id: purchase_id.clone(),
        }
    }

    async fn stock(pool: &SqlitePool, code: &str) -> Option<i64> {
        sqlx::query_scalar(
            "SELECT quantity FROM track_inventory_items WHERE inventory_id = ?1 AND track_id = ?2",
        )
        .bind(INVENTORY)
        .bind(track(code).to_string())
        .fetch_optional(pool)
        .await
        .expect("stock should be queryable")
    }

    async fn set_stock(state: &AppState, quantity: i64) {
        set_railway_track_item_quantity_inner(
            state,
            SetTrackItemQuantityArgs {
                inventory_id: inventory_id(),
                track_id: track("60100"),
                quantity,
            },
        )
        .await
        .expect("set quantity should succeed");
    }

    async fn add_second_product(pool: &SqlitePool) {
        sqlx::query(
            "INSERT INTO track_products (id, track_id, manufacturer_id, product_code, with_roadbed, created_at, updated_at) \
             VALUES ('trn:track-product:acme:60200', 'trn:track:acme:60200', 'trn:manufacturer:acme', '60200', 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
        )
        .execute(pool)
        .await
        .expect("second product should be inserted");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_overwrite_the_purchase_row_and_move_the_difference(pool: SqlitePool) {
        let state = app_state(pool.clone()).with_pricing(pricing_with(Some(dec!(0.5))).0);
        let id = add(&state, 4).await;

        update_railway_track_purchase_inner(&state, change(&id, "60100", 6))
            .await
            .expect("update should succeed");

        let row = sqlx::query_as::<_, (i64, i64, String, String)>(
            "SELECT quantity, price_amount, price_currency, purchase_date FROM track_purchases WHERE id = ?1",
        )
        .bind(id.to_string())
        .fetch_one(&pool)
        .await
        .expect("purchase should exist");
        assert_eq!(row, (6, 2500, "USD".to_string(), "2025-02-03".to_string()));
        assert_eq!(stock(&pool, "60100").await, Some(7));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_apply_the_floor_to_the_net_change_of_a_purchase(pool: SqlitePool) {
        let state = app_state(pool.clone()).with_pricing(pricing_with(Some(dec!(0.5))).0);
        let id = add(&state, 10).await;
        set_stock(&state, 3).await;

        update_railway_track_purchase_inner(&state, change(&id, "60100", 8))
            .await
            .expect("update should succeed");

        assert_eq!(stock(&pool, "60100").await, Some(1));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_move_stock_to_another_product_on_purchase_update(pool: SqlitePool) {
        let state = app_state(pool.clone()).with_pricing(pricing_with(Some(dec!(0.5))).0);
        add_second_product(&pool).await;
        let id = add(&state, 4).await;

        update_railway_track_purchase_inner(&state, change(&id, "60200", 2))
            .await
            .expect("update should succeed");

        assert_eq!(stock(&pool, "60100").await, Some(1));
        assert_eq!(stock(&pool, "60200").await, Some(2));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_remove_the_purchase_row_and_its_pieces(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = add(&state, 4).await;

        delete_railway_track_purchase_inner(&state, removal(&id))
            .await
            .expect("delete should succeed");

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM track_purchases")
            .fetch_one(&pool)
            .await
            .expect("count should work");
        assert_eq!(count, 0);
        assert_eq!(stock(&pool, "60100").await, Some(1));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_stop_at_zero_and_drop_the_empty_item_on_purchase_delete(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = add(&state, 10).await;
        set_stock(&state, 3).await;

        delete_railway_track_purchase_inner(&state, removal(&id))
            .await
            .expect("delete should succeed");

        assert_eq!(stock(&pool, "60100").await, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_keep_an_item_with_a_required_quantity_on_purchase_delete(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = add(&state, 4).await;
        set_stock(&state, 2).await;
        sqlx::query("UPDATE track_inventory_items SET required = 6")
            .execute(&pool)
            .await
            .expect("required should be set");

        delete_railway_track_purchase_inner(&state, removal(&id))
            .await
            .expect("delete should succeed");

        assert_eq!(stock(&pool, "60100").await, Some(0));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_leave_the_stock_of_a_removed_item_alone_on_purchase_delete(
        pool: SqlitePool,
    ) {
        let state = app_state(pool.clone());
        let id = add(&state, 4).await;
        set_stock(&state, 0).await;

        delete_railway_track_purchase_inner(&state, removal(&id))
            .await
            .expect("delete should succeed");

        assert_eq!(stock(&pool, "60100").await, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_scope_purchase_changes_to_their_inventory(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = add(&state, 4).await;
        let other = create_railway_track_inventory_inner(
            &state,
            NewTrackInventoryArgs {
                name: "Other".to_string(),
                description: None,
            },
        )
        .await
        .expect("create should succeed");

        let result = delete_railway_track_purchase_inner(
            &state,
            DeleteTrackPurchaseArgs {
                inventory_id: other,
                purchase_id: id,
            },
        )
        .await;

        assert!(result.is_err());
        assert_eq!(stock(&pool, "60100").await, Some(5));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_leave_purchase_and_stock_untouched_when_an_update_fails(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let id = add(&state, 4).await;

        // The product does not exist, so the foreign key rejects the change
        let result = update_railway_track_purchase_inner(&state, change(&id, "99999", 2)).await;

        assert!(result.is_err());
        assert_eq!(stock(&pool, "60100").await, Some(5));
    }
}
