use crate::accessories::application::InventoryChoice;
use crate::accessories::application::railway_tracks::{
    AddTrackItemInput, AddTrackItemUseCase, AddTrackPurchaseUseCase, ChooseTrackInventoryUseCase,
    CreateTrackInventoryUseCase, CreateTrackProductInput, CreateTrackProductUseCase,
    DeleteTrackInventoryUseCase, DeleteTrackPurchaseUseCase, NewTrackInventoryInput,
    RenameTrackInventoryInput, RenameTrackInventoryUseCase, SetTrackItemQuantitiesInput,
    SetTrackItemQuantitiesUseCase, UpdateTrackProductUseCase, UpdateTrackPurchaseInput,
    UpdateTrackPurchaseUseCase,
};
use crate::accessories::domain::railway_tracks::{TrackId, TrackInventoryId, TrackPurchaseId};
use crate::accessories::interface::railway_tracks::command_args::{
    AddTrackItemArgs, AddTrackPurchaseArgs, CreateTrackProductArgs, DeleteTrackPurchaseArgs,
    NewTrackInventoryArgs, RenameTrackInventoryArgs, SetTrackItemQuantitiesArgs,
    UpdateTrackProductArgs, UpdateTrackPurchaseArgs,
};
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::purchases::application::ValuePurchase;
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::sellers::application::favourite_frequent_seller::FavouriteFrequentSeller;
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

pub async fn add_railway_track_item_inner(
    state: &AppState,
    input: AddTrackItemArgs,
) -> Result<(), CommandError> {
    info!("Adding track to the stock: {:?}", input);
    let inventory = InventoryChoice::new(input.inventory_id, input.new_inventory_name)?;

    let mut unit_of_work = state.unit_of_work().await?;
    let inventory_id = ChooseTrackInventoryUseCase::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        inventory,
    )
    .await?;
    let input = AddTrackItemInput {
        inventory_id,
        track_id: input.track_id,
        quantity: input.quantity,
    };
    AddTrackItemUseCase::execute(&mut unit_of_work, input).await?;
    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to add pieces of a track to the stock, without a purchase.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_railway_track_item(
    state: tauri::State<'_, AppState>,
    input: AddTrackItemArgs,
) -> Result<(), CommandError> {
    add_railway_track_item_inner(&state, input).await
}

pub async fn add_railway_track_purchase_inner(
    state: &AppState,
    mut input: AddTrackPurchaseArgs,
) -> Result<TrackPurchaseId, CommandError> {
    info!("Adding track purchase: {:?}", input);
    input.validate()?;

    let inventory = InventoryChoice::new(input.id.take(), input.new_inventory_name.take())?;
    let quote = state
        .pricing()
        .quote([input.unit_price.currency], input.purchase_date)
        .await?;

    let seller_id = input.seller_id.clone();
    let mut unit_of_work = state.unit_of_work().await?;
    let id_provider = RuntimeIdProvider::new();

    let inventory_id =
        ChooseTrackInventoryUseCase::execute(&mut unit_of_work, id_provider.clone(), inventory)
            .await?;
    let input = input.into_input(inventory_id)?;
    let id = AddTrackPurchaseUseCase::execute(&mut unit_of_work, id_provider, input).await?;
    ValuePurchase::execute(&mut unit_of_work, PurchaseKind::Track, id.as_ref(), &quote).await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;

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

    let seller_id = input.seller_id.clone();
    let mut unit_of_work = state.unit_of_work().await?;

    UpdateTrackPurchaseUseCase::execute(&mut unit_of_work, input).await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::Track,
        purchase_id.as_ref(),
        &quote,
    )
    .await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;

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

pub async fn set_railway_track_item_quantities_inner(
    state: &AppState,
    input: SetTrackItemQuantitiesArgs,
) -> Result<(), CommandError> {
    info!("Setting track item quantities: {:?}", input);

    let mut unit_of_work = state.unit_of_work().await?;

    let input: SetTrackItemQuantitiesInput = input.try_into()?;

    SetTrackItemQuantitiesUseCase::execute(&mut unit_of_work, input).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to set how many pieces of a track an inventory has and needs.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The arguments required to set the quantities.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_railway_track_item_quantities(
    state: tauri::State<'_, AppState>,
    input: SetTrackItemQuantitiesArgs,
) -> Result<(), CommandError> {
    set_railway_track_item_quantities_inner(&state, input).await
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

    UpdateTrackProductUseCase::execute(&mut unit_of_work, input.into()).await?;

    unit_of_work.commit().await?;

    Ok(())
}

/// Command handler to change a track product, in every inventory that has it.
///
/// # Arguments
/// - `state`: The application state.
/// - `input`: The new values of the track product.
///
/// # Returns
/// nothing on success.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_track_product(
    state: tauri::State<'_, AppState>,
    input: UpdateTrackProductArgs,
) -> Result<(), CommandError> {
    update_railway_track_product_inner(&state, input).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessories::interface::railway_tracks::query_handlers::get_railway_track_products_inner;
    use crate::catalog::domain::manufacturer::ManufacturerId;
    use crate::catalog::domain::railway_model::PowerMethod;
    use crate::catalog::domain::scale::Scale;
    use crate::core::domain::Language;
    use crate::core::domain::currency::Currency;
    use crate::core::domain::length::Length;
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
            id: Some(inventory_id()),
            new_inventory_name: None,
            track_id: TrackId::try_from("trn:track:acme:60100").expect("valid track id"),
            quantity: 2,
            unit_price: MonetaryAmount::new(617, Currency::EUR),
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

        set_railway_track_item_quantities_inner(
            &state,
            SetTrackItemQuantitiesArgs {
                inventory_id: inventory_id.clone(),
                track_id: track_id.clone(),
                quantity: Some(9),
                required: None,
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
                scale: None,
                power_method: None,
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
    async fn it_should_keep_every_value_of_a_new_track(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let args = |length: &str, radius: &str| CreateTrackProductArgs {
            lang: Language::English,
            manufacturer_id: ManufacturerId::try_from("trn:manufacturer:acme")
                .expect("valid manufacturer id"),
            product_code: "111".to_string(),
            description: Some("Track".to_string()),
            details: None,
            track_type: crate::accessories::domain::railway_tracks::TrackType::Curve,
            track_code: crate::accessories::domain::railway_tracks::TrackCode::Code100,
            with_roadbed: false,
            length: Some(Length::Millimeters(length.parse().expect("a decimal"))),
            radius: Some(Length::Millimeters(radius.parse().expect("a decimal"))),
            scale: Some(Scale::Scale1),
            power_method: Some(PowerMethod::TrixExpress),
        };

        for (length, radius) in [("0", "360"), ("12.5", "-5")] {
            let result = create_railway_track_product_inner(&state, args(length, radius)).await;
            assert!(matches!(result, Err(CommandError::ValidationError { .. })));
        }
        let id = create_railway_track_product_inner(&state, args("111.06", "437.5"))
            .await
            .expect("create track product should succeed");

        let stored: (f64, f64) =
            sqlx::query_as("SELECT length_mm, radius_mm FROM track_products WHERE track_id = ?1")
                .bind(&id)
                .fetch_one(&pool)
                .await
                .expect("the product should be stored");
        assert_eq!(stored, (111.06, 437.5));
        let products = get_railway_track_products_inner(&state, Language::English)
            .await
            .expect("products");
        let product = products
            .iter()
            .find(|product| product.track_id == id)
            .expect("the product should be listed");
        let text = |length: Option<Length>| length.map(|length| length.to_string());
        assert_eq!(text(product.length).as_deref(), Some("111.06 mm"));
        assert_eq!(text(product.radius).as_deref(), Some("437.5 mm"));
        assert_eq!(product.scale, Some(Scale::Scale1));
        assert_eq!(product.power_method, Some(PowerMethod::TrixExpress));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_reject_a_negative_required_quantity(pool: SqlitePool) {
        let state = app_state(pool);
        let input = SetTrackItemQuantitiesArgs {
            inventory_id: TrackInventoryId::try_from(
                "trn:track-inventory:00000000-0000-0000-0000-000000000001",
            )
            .expect("valid inventory id"),
            track_id: TrackId::try_from("trn:track:acme:60100").expect("valid track id"),
            quantity: None,
            required: Some(-1),
        };

        let result = set_railway_track_item_quantities_inner(&state, input).await;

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
        let input = SetTrackItemQuantitiesArgs {
            inventory_id: TrackInventoryId::try_from(
                "trn:track-inventory:00000000-0000-0000-0000-000000000001",
            )
            .expect("valid inventory id"),
            track_id: TrackId::try_from("trn:track:acme:99999").expect("valid track id"),
            quantity: None,
            required: Some(3),
        };

        let result = set_railway_track_item_quantities_inner(&state, input).await;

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

        let input = SetTrackItemQuantitiesArgs {
            inventory_id: inventory_id.clone(),
            track_id: track_id.clone(),
            quantity: None,
            required: Some(7),
        };

        set_railway_track_item_quantities_inner(&state, input)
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

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_save_both_quantities_or_none(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let set = async |quantity, required| {
            let args = SetTrackItemQuantitiesArgs {
                inventory_id: inventory_id(),
                track_id: track("60100"),
                quantity: Some(quantity),
                required: Some(required),
            };
            set_railway_track_item_quantities_inner(&state, args).await
        };
        let saved = async || -> (i64, i64) {
            sqlx::query_as(
                "SELECT quantity, required FROM track_inventory_items WHERE inventory_id = ?1 AND track_id = ?2",
            )
            .bind(INVENTORY)
            .bind(track("60100").to_string())
            .fetch_one(&pool)
            .await
            .expect("quantities should be queryable")
        };

        set(9, 12).await.expect("should save both");
        assert_eq!(saved().await, (9, 12));

        // Without the track, nothing can need it: this fails in the database, after the first change
        let refused = set(0, 5).await;
        assert!(matches!(refused, Err(CommandError::NotFound { .. })));
        assert_eq!(saved().await, (9, 12));

        let refused = set(4, -1).await;
        assert!(matches!(refused, Err(CommandError::ValidationError { .. })));
        assert_eq!(saved().await, (9, 12));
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
                id: Some(inventory_id()),
                new_inventory_name: None,
                track_id: track("60100"),
                quantity,
                unit_price: MonetaryAmount::new(1000, Currency::EUR),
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
                id: Some(inventory_id()),
                new_inventory_name: None,
                track_id: track("60100"),
                quantity: 5,
                unit_price: MonetaryAmount::new(1000, Currency::EUR),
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

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_create_the_first_inventory_only_when_something_is_saved(pool: SqlitePool) {
        sqlx::query("DELETE FROM track_inventories")
            .execute(&pool)
            .await
            .expect("delete");
        let state = app_state(pool.clone());
        let pieces = |code: &str, quantity, name: &str| AddTrackItemArgs {
            inventory_id: None,
            new_inventory_name: Some(name.to_string()),
            track_id: track(code),
            quantity,
        };
        let names = async || {
            sqlx::query_scalar::<_, String>("SELECT name FROM track_inventories")
                .fetch_all(&pool)
                .await
                .expect("names")
        };

        for refused in [
            pieces("unknown", 1, "My track"),
            pieces("60100", 0, "My track"),
        ] {
            add_railway_track_item_inner(&state, refused)
                .await
                .expect_err("it can't be added");
        }
        assert!(names().await.is_empty());

        add_railway_track_item_inner(&state, pieces("60100", 4, "My track"))
            .await
            .expect("add the pieces");
        let bought = AddTrackPurchaseArgs {
            id: None,
            new_inventory_name: Some("Another name".to_string()),
            track_id: track("60100"),
            quantity: 2,
            unit_price: MonetaryAmount::new(1000, Currency::EUR),
            seller_id: None,
            purchase_date: NaiveDate::from_ymd_opt(2025, 1, 1).expect("valid date"),
        };
        add_railway_track_purchase_inner(&state, bought)
            .await
            .expect("add the purchase");

        assert_eq!(names().await, ["My track"]);
        let quantities: Vec<i64> = sqlx::query_scalar("SELECT quantity FROM track_inventory_items")
            .fetch_all(&pool)
            .await
            .expect("quantities");
        assert_eq!(quantities, [6]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_add_pieces_without_a_purchase(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let purchases = async || {
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM track_purchases")
                .fetch_one(&pool)
                .await
                .expect("purchases")
        };
        let bought = purchases().await;
        let before = stock(&pool, "60100").await;
        for _ in 0..2 {
            let args = AddTrackItemArgs {
                inventory_id: Some(inventory_id()),
                new_inventory_name: None,
                track_id: track("60100"),
                quantity: 3,
            };
            add_railway_track_item_inner(&state, args)
                .await
                .expect("add the pieces");
        }

        let quantity = |stock: Option<i64>| stock.unwrap_or_default();
        assert_eq!(quantity(stock(&pool, "60100").await), quantity(before) + 6);
        assert_eq!(purchases().await, bought);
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
        set_railway_track_item_quantities_inner(
            state,
            SetTrackItemQuantitiesArgs {
                inventory_id: inventory_id(),
                track_id: track("60100"),
                quantity: Some(quantity),
                required: None,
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

    const PRODUCT: &str = "trn:track:acme:60100";

    fn update_args(product_code: &str, description: Option<&str>) -> UpdateTrackProductArgs {
        UpdateTrackProductArgs {
            track_id: TrackId(PRODUCT.to_string()),
            lang: Language::Italian,
            manufacturer_id: ManufacturerId::try_from("trn:manufacturer:acme")
                .expect("valid manufacturer id"),
            product_code: product_code.to_string(),
            description: description.map(str::to_string),
            details: None,
            track_type: crate::accessories::domain::railway_tracks::TrackType::Curve,
            track_code: crate::accessories::domain::railway_tracks::TrackCode::Code100,
            with_roadbed: true,
            length: Some(Length::Millimeters(dec!(111.06))),
            radius: Some(Length::Millimeters(dec!(437.5))),
            scale: Some(Scale::TT),
            power_method: Some(PowerMethod::DC),
        }
    }

    /// Uses the product in two inventories, bought in the second one, and gives it details.
    async fn use_product(pool: &SqlitePool) {
        sqlx::raw_sql(
            "UPDATE track_product_translations SET details = 'Mine';
             INSERT INTO track_products (id, track_id, manufacturer_id, product_code)
             VALUES ('b', 'trn:track:acme:60200', 'trn:manufacturer:acme', '60200');
             INSERT INTO track_inventories (id, name)
             VALUES ('trn:track-inventory:00000000-0000-0000-0000-000000000002', 'Yard');
             INSERT INTO track_inventory_items (inventory_id, track_id, quantity, required)
             VALUES ('trn:track-inventory:00000000-0000-0000-0000-000000000002', 'trn:track:acme:60100', 4, 9);
             INSERT INTO track_purchases (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date)
             VALUES ('p', 'trn:track-inventory:00000000-0000-0000-0000-000000000002', 'trn:track:acme:60100', 4, 10, 'EUR', '2026-01-01');",
        )
        .execute(pool)
        .await
        .expect("the product should be used");
    }

    async fn rows(pool: &SqlitePool, sql: &'static str) -> Vec<String> {
        sqlx::query_scalar(sql).fetch_all(pool).await.expect("rows")
    }

    const PRODUCTS: &str = "SELECT concat_ws('|', track_id, product_code, with_roadbed, length_mm, radius_mm, track_code, track_type, scale, power_method) \
         FROM track_products ORDER BY track_id";
    const TEXTS: &str = "SELECT concat_ws('|', language_code, description, details) \
         FROM track_product_translations ORDER BY 1";
    const USES: &str = "SELECT concat_ws('|', inventory_id, track_id, quantity, required) FROM track_inventory_items \
         UNION ALL SELECT concat_ws('|', id, track_id, quantity, price_amount) FROM track_purchases ORDER BY 1";

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_change_a_track_product_wherever_it_is_used(pool: SqlitePool) {
        use_product(&pool).await;
        let uses = rows(&pool, USES).await;
        let state = app_state(pool.clone());

        update_railway_track_product_inner(&state, update_args("60101", Some("Curva")))
            .await
            .expect("the update should succeed");

        assert_eq!(
            rows(&pool, PRODUCTS).await,
            [
                "trn:track:acme:60100|60101|1|111.06|437.5|CODE_100|CURVE|TT|DC",
                "trn:track:acme:60200|60200|0",
            ]
        );
        assert_eq!(
            rows(&pool, TEXTS).await,
            ["en|Straight track|Mine", "it|Curva"]
        );
        assert_eq!(rows(&pool, USES).await, uses);

        // The details of a text stay when its description changes
        let mut args = update_args("60101", Some("Curve"));
        args.lang = Language::English;
        update_railway_track_product_inner(&state, args)
            .await
            .expect("the update should succeed");
        assert_eq!(rows(&pool, TEXTS).await, ["en|Curve|Mine", "it|Curva"]);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_change_the_details_in_one_language(pool: SqlitePool) {
        use_product(&pool).await;
        let state = app_state(pool.clone());
        let set = async |lang: Language, details: Option<&str>| {
            let mut args = update_args("60100", None);
            args.lang = lang;
            args.details = details.map(str::to_string);
            update_railway_track_product_inner(&state, args)
                .await
                .expect("the update should succeed");
        };
        let shown = async |lang: Language| {
            let products = get_railway_track_products_inner(&state, lang)
                .await
                .expect("products");
            let product = products
                .into_iter()
                .find(|product| product.track_id.as_ref() == PRODUCT)
                .expect("the product should be listed");
            (
                product.description,
                product.details.unwrap_or_default(),
                product.details_language,
            )
        };
        let text = |details: &str, lang: Option<Language>| {
            ("Straight track".to_string(), details.to_string(), lang)
        };

        set(Language::German, Some(" Zeile 1\nZeile 2 ")).await;
        assert_eq!(
            rows(&pool, TEXTS).await,
            ["de|Zeile 1\nZeile 2", "en|Straight track|Mine"]
        );
        assert_eq!(
            shown(Language::German).await,
            text("Zeile 1\nZeile 2", Some(Language::German))
        );
        assert_eq!(
            shown(Language::Italian).await,
            text("Mine", Some(Language::English))
        );

        // Nothing is not the same as an empty text
        set(Language::English, None).await;
        set(Language::Italian, Some("")).await;
        set(Language::English, Some("  ")).await;
        assert_eq!(
            rows(&pool, TEXTS).await,
            ["de|Zeile 1\nZeile 2", "en|Straight track"]
        );
        assert_eq!(
            shown(Language::Italian).await,
            text("Zeile 1\nZeile 2", Some(Language::German))
        );

        set(Language::German, Some("")).await;
        assert_eq!(shown(Language::Italian).await, text("", None));
    }

    /// A language with details only doesn't hide the description in another one.
    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_describe_a_product_without_an_english_text(pool: SqlitePool) {
        sqlx::raw_sql(
            "UPDATE track_product_translations SET language_code = 'it', description = 'Binario';
             INSERT INTO track_product_translations (track_id, language_code, details)
             VALUES ('trn:track:acme:60100', 'de', 'Nur Details');",
        )
        .execute(&pool)
        .await
        .expect("texts");
        let state = app_state(pool.clone());

        let products = get_railway_track_products_inner(&state, Language::German)
            .await
            .expect("products");

        assert_eq!(products[0].description, "Binario");
        assert_eq!(products[0].details.as_deref(), Some("Nur Details"));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_change_nothing_when_the_new_code_is_in_use(pool: SqlitePool) {
        use_product(&pool).await;
        let before = (rows(&pool, PRODUCTS).await, rows(&pool, TEXTS).await);
        let state = app_state(pool.clone());

        let result =
            update_railway_track_product_inner(&state, update_args("60200", Some("Curva"))).await;

        assert!(matches!(result, Err(CommandError::Conflict { .. })));
        assert_eq!(
            (rows(&pool, PRODUCTS).await, rows(&pool, TEXTS).await),
            before
        );
    }
}
