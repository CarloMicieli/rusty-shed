use crate::catalog::application::{SaveRailwayModel, SaveRailwayModelInput};
use crate::catalog::interface::AddRailwayModelResult;
use crate::collecting::domain::CollectionItemId;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::purchases::application::ValuePurchase;
use crate::purchases::domain::PurchaseKind;
use crate::sellers::application::favourite_frequent_seller::FavouriteFrequentSeller;
use crate::state::AppState;
use crate::wishlists::application::CreateWishlistUseCase;
use crate::wishlists::application::DeleteWishlistUseCase;
use crate::wishlists::application::GetWishlistByIdQuery;
use crate::wishlists::application::GetWishlistsQuery;
use crate::wishlists::application::MoveWishlistItemUseCase;
use crate::wishlists::application::RemoveWishlistItemUseCase;
use crate::wishlists::application::RemoveWishlistPriceUseCase;
use crate::wishlists::application::RenameWishlistUseCase;
use crate::wishlists::application::SetDefaultWishlistUseCase;
use crate::wishlists::application::TrackWishlistPriceUseCase;
use crate::wishlists::application::UpdateWishlistItemUseCase;
use crate::wishlists::application::inputs::{
    AddToWishlistInput, CreateWishlistInput, DeleteWishlistInput, MoveWishlistItemInput,
    RemoveWishlistItemInput, RemoveWishlistPriceInput, RenameWishlistInput,
    SetDefaultWishlistInput, TrackWishlistPriceInput, UpdateWishlistItemInput,
};
use crate::wishlists::application::purchase_wishlist_item::PurchaseWishlistItemCommand;
use crate::wishlists::application::queries::WishlistView;
use crate::wishlists::application::{AddToWishlistUseCase, PurchaseWishlistItemService};
use crate::wishlists::domain::wishlist_id::WishlistId;
use crate::wishlists::domain::wishlist_preview::WishlistPreview;
use crate::wishlists::interface::PurchaseWishlistArgs;
use crate::wishlists::interface::command_args::{
    AddRailwayModelToWishListArgs, RemoveWishlistPriceArgs, TrackWishlistPriceArgs,
    UpdateWishlistItemArgs, WishlistItem,
};
use crate::wishlists::interface::{
    AddToWishlistArgs, CreateWishlistArgs, MoveWishlistItemArgs, RenameWishlistArgs,
};
use garde::Validate;
use tracing::info;
// SimplifiedRailwayModelArgs is referenced via the command args; no direct import needed here.
use crate::core::domain::{Currency, Language, MonetaryAmount};

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

pub async fn get_wishlist_by_id_inner(
    state: &AppState,
    id: &WishlistId,
    lang: Language,
) -> Result<Option<WishlistView>, CommandError> {
    info!("Fetching wishlist with ID: {}", id);
    let mut session = state.read_session().await?;
    let result = GetWishlistByIdQuery::execute(&mut session, id, lang).await?;
    Ok(result)
}

pub async fn get_wishlists_inner(state: &AppState) -> Result<Vec<WishlistView>, CommandError> {
    info!("Fetching all wishlists");
    let mut session = state.read_session().await?;
    let result = GetWishlistsQuery::execute(&mut session).await?;
    Ok(result)
}

pub async fn create_wishlist_inner(
    state: &AppState,
    input: CreateWishlistArgs,
) -> Result<WishlistPreview, CommandError> {
    info!("Creating wishlist: {:?}", input);
    input.validate().map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let id_provider = RuntimeIdProvider::new();
    let cmd = CreateWishlistInput::try_from(input).map_err(CommandError::from)?;
    let preview = CreateWishlistUseCase::execute(&mut unit_of_work, id_provider, cmd).await?;
    unit_of_work.commit().await?;
    Ok(preview)
}

pub async fn rename_wishlist_inner(
    state: &AppState,
    input: RenameWishlistArgs,
) -> Result<(), CommandError> {
    info!("Renaming wishlist: {:?}", input);
    input.validate().map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let cmd = RenameWishlistInput::try_from(input).map_err(CommandError::from)?;
    RenameWishlistUseCase::execute(&mut unit_of_work, cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn delete_wishlist_inner(state: &AppState, id: String) -> Result<(), CommandError> {
    info!("Deleting wishlist with ID: {}", id);
    let mut unit_of_work = state.unit_of_work().await?;
    let cmd = DeleteWishlistInput::try_from(id).map_err(CommandError::from)?;
    DeleteWishlistUseCase::execute(&mut unit_of_work, cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn set_default_wishlist_inner(state: &AppState, id: String) -> Result<(), CommandError> {
    info!("Setting default wishlist with ID: {}", id);
    let mut unit_of_work = state.unit_of_work().await?;
    let cmd = SetDefaultWishlistInput::try_from(id).map_err(CommandError::from)?;
    SetDefaultWishlistUseCase::execute(&mut unit_of_work, cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn add_to_wishlist_inner(
    state: &AppState,
    input: AddToWishlistArgs,
) -> Result<WishlistItem, CommandError> {
    info!("Adding item to wishlist: {:?}", input);
    input.validate().map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let id_provider = RuntimeIdProvider::new();
    let cmd = AddToWishlistInput::try_from(input).map_err(CommandError::from)?;
    let item = AddToWishlistUseCase::execute(&mut unit_of_work, id_provider, cmd).await?;
    unit_of_work.commit().await?;
    Ok(item.into())
}

pub async fn remove_from_wishlist_inner(
    state: &AppState,
    item_id: String,
) -> Result<(), CommandError> {
    info!("Removing item from wishlist with ID: {}", item_id);
    let mut unit_of_work = state.unit_of_work().await?;
    let cmd = RemoveWishlistItemInput::try_from(item_id).map_err(CommandError::from)?;
    RemoveWishlistItemUseCase::execute(&mut unit_of_work, cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn move_item_to_list_inner(
    state: &AppState,
    input: MoveWishlistItemArgs,
) -> Result<(), CommandError> {
    info!("Moving wishlist item: {:?}", input);
    input.validate().map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let cmd = MoveWishlistItemInput::try_from(input).map_err(CommandError::from)?;
    MoveWishlistItemUseCase::execute(&mut unit_of_work, cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

fn build_purchase_wishlist_command(
    input: PurchaseWishlistArgs,
) -> Result<PurchaseWishlistItemCommand, CommandError> {
    input.validate().map_err(CommandError::from)?;
    PurchaseWishlistItemCommand::try_from(input).map_err(CommandError::from)
}

async fn execute_purchase_wishlist_command(
    unit_of_work: &mut Box<dyn crate::app_uow::AppUnitOfWork>,
    cmd: PurchaseWishlistItemCommand,
) -> Result<CollectionItemId, CommandError> {
    let collection_item_id_provider = RuntimeIdProvider::new();
    let purchase_info_id_provider = RuntimeIdProvider::new();

    PurchaseWishlistItemService::execute(
        unit_of_work,
        collection_item_id_provider,
        purchase_info_id_provider,
        cmd,
    )
    .await
    .map_err(CommandError::from)
}

pub async fn purchase_wishlist_item_inner(
    state: &AppState,
    input: PurchaseWishlistArgs,
) -> Result<(), CommandError> {
    info!("Purchasing wishlist item: {:?}", input);

    let cmd = build_purchase_wishlist_command(input)?;
    let quote = state
        .pricing()
        .quote(
            // An unknown price is never converted
            (cmd.purchase_price.amount > 0).then_some(cmd.purchase_price.currency),
            cmd.purchase_date,
        )
        .await?;
    let seller_id = cmd.seller_id.clone();
    let mut unit_of_work = state.unit_of_work().await?;
    let item_id = execute_purchase_wishlist_command(&mut unit_of_work, cmd).await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::RailwayModel,
        item_id.as_ref(),
        &quote,
    )
    .await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn add_railway_model_to_wish_list_inner(
    state: &AppState,
    args: AddRailwayModelToWishListArgs,
) -> Result<AddRailwayModelResult, CommandError> {
    info!("add_railway_model_to_wish_list (wishlist): {:?}", args);
    let mut unit_of_work = state.unit_of_work().await?;
    let save_input: SaveRailwayModelInput = args.railway_model.try_into()?;
    let railway_model = SaveRailwayModel::execute(&mut unit_of_work, save_input).await?;
    let target_wishlist_id = WishlistId::try_from(args.wishlist_id.as_str())
        .map_err(|e| CommandError::from(DomainError::validation(e.to_string())))?;
    let id_provider = RuntimeIdProvider::new();
    let desired_price = parse_optional_desired_price(
        args.desired_price_amount,
        args.desired_price_currency.as_deref(),
    )?;
    let add_input = AddToWishlistInput {
        wishlist_id: target_wishlist_id,
        railway_model_id: railway_model.id.clone(),
        priority: args.priority.unwrap_or_default(),
        status: args.status.unwrap_or_default(),
        desired_price,
        notes: args.notes,
        added_date: args.added_date.unwrap_or(chrono::Local::now().date_naive()),
    };
    AddToWishlistUseCase::execute(&mut unit_of_work, id_provider, add_input).await?;
    unit_of_work.commit().await?;
    Ok(railway_model.into())
}

fn parse_optional_desired_price(
    amount: Option<i64>,
    currency_code: Option<&str>,
) -> Result<Option<MonetaryAmount>, CommandError> {
    match (amount, currency_code) {
        (Some(amount), Some(code)) => {
            let currency = Currency::from_code(code)
                .map_err(|e| CommandError::from(DomainError::validation(e.to_string())))?;
            Ok(Some(MonetaryAmount::new(amount, currency)))
        }
        _ => Ok(None),
    }
}

pub async fn update_wishlist_item_inner(
    state: &AppState,
    args: UpdateWishlistItemArgs,
) -> Result<WishlistItem, CommandError> {
    info!("Updating wishlist item: {:?}", args);
    args.validate().map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let input = UpdateWishlistItemInput::try_from(args).map_err(CommandError::from)?;
    let item = UpdateWishlistItemUseCase::execute(&mut unit_of_work, input).await?;
    unit_of_work.commit().await?;
    Ok(item.into())
}

pub async fn track_wishlist_price_inner(
    state: &AppState,
    args: TrackWishlistPriceArgs,
) -> Result<WishlistItem, CommandError> {
    info!("Tracking wishlist price: {:?}", args);
    args.validate().map_err(CommandError::from)?;
    let input = TrackWishlistPriceInput::try_from(args).map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let item =
        TrackWishlistPriceUseCase::execute(&mut unit_of_work, RuntimeIdProvider::new(), input)
            .await?;
    unit_of_work.commit().await?;
    Ok(item.into())
}

pub async fn remove_wishlist_price_inner(
    state: &AppState,
    args: RemoveWishlistPriceArgs,
) -> Result<WishlistItem, CommandError> {
    info!("Removing wishlist price: {:?}", args);
    args.validate().map_err(CommandError::from)?;
    let input = RemoveWishlistPriceInput::try_from(args).map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let item = RemoveWishlistPriceUseCase::execute(&mut unit_of_work, input).await?;
    unit_of_work.commit().await?;
    Ok(item.into())
}

// ---------------------------------------------------------------------------
// Tauri command wrappers
// ---------------------------------------------------------------------------

/// Tauri command to get a wishlist by its ID, with its items and a summary of their models.
///
/// The models are described in `lang`, or in another language when they have no text in it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_wishlist_by_id(
    state: tauri::State<'_, AppState>,
    id: WishlistId,
    lang: Language,
) -> Result<Option<WishlistView>, CommandError> {
    get_wishlist_by_id_inner(&state, &id, lang).await
}

/// Tauri command to retrieve all wishlists.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_wishlists(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<WishlistView>, CommandError> {
    get_wishlists_inner(&state).await
}

/// Tauri command to create a new wishlist.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_wishlist(
    state: tauri::State<'_, AppState>,
    input: CreateWishlistArgs,
) -> Result<WishlistPreview, CommandError> {
    create_wishlist_inner(&state, input).await
}

/// Tauri command to rename an existing wishlist.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn rename_wishlist(
    state: tauri::State<'_, AppState>,
    input: RenameWishlistArgs,
) -> Result<(), CommandError> {
    rename_wishlist_inner(&state, input).await
}

/// Tauri command to delete a wishlist by its ID.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_wishlist(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    delete_wishlist_inner(&state, id).await
}

/// Tauri command to set a wishlist as the default wishlist.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_default_wishlist(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    set_default_wishlist_inner(&state, id).await
}

/// Tauri command to add an item to a wishlist.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_to_wishlist(
    state: tauri::State<'_, AppState>,
    input: AddToWishlistArgs,
) -> Result<WishlistItem, CommandError> {
    add_to_wishlist_inner(&state, input).await
}

/// Tauri command to remove an item from a wishlist.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn remove_from_wishlist(
    state: tauri::State<'_, AppState>,
    item_id: String,
) -> Result<(), CommandError> {
    remove_from_wishlist_inner(&state, item_id).await
}

/// Tauri command to move an item from one wishlist to another.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn move_item_to_list(
    state: tauri::State<'_, AppState>,
    input: MoveWishlistItemArgs,
) -> Result<(), CommandError> {
    move_item_to_list_inner(&state, input).await
}

/// Tauri command to purchase a wishlist item and move it into the collection.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn purchase_wishlist_item(
    state: tauri::State<'_, AppState>,
    input: PurchaseWishlistArgs,
) -> Result<(), CommandError> {
    purchase_wishlist_item_inner(&state, input).await
}

/// Simplified flow: create the railway model, or fill in what the stored one is missing, and add it to the default wishlist.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_railway_model_to_wish_list(
    state: tauri::State<'_, AppState>,
    args: AddRailwayModelToWishListArgs,
) -> Result<AddRailwayModelResult, CommandError> {
    add_railway_model_to_wish_list_inner(&state, args).await
}

/// Tauri command to update one or more editable fields on a wishlist item.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_wishlist_item(
    state: tauri::State<'_, AppState>,
    args: UpdateWishlistItemArgs,
) -> Result<WishlistItem, CommandError> {
    update_wishlist_item_inner(&state, args).await
}

/// Tauri command to record the price a seller asks for a wishlist item.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn track_wishlist_price(
    state: tauri::State<'_, AppState>,
    args: TrackWishlistPriceArgs,
) -> Result<WishlistItem, CommandError> {
    track_wishlist_price_inner(&state, args).await
}

/// Tauri command to delete a tracked price from a wishlist item.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn remove_wishlist_price(
    state: tauri::State<'_, AppState>,
    args: RemoveWishlistPriceArgs,
) -> Result<WishlistItem, CommandError> {
    remove_wishlist_price_inner(&state, args).await
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::{RailwayModelDetail, RollingStockInput};
    use crate::catalog::interface::SimplifiedRailwayModelArgs;
    use crate::core::domain::{Language, LocalizedText};
    use crate::prototypes::domain::classification::RollingStockCategory;
    use anyhow::Result;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    // --- get_wishlists ---

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_wishlists(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let result = get_wishlists_inner(&state).await?;
        assert!(result.is_empty());
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_return_all_wishlists(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let result = get_wishlists_inner(&state).await?;
        assert_eq!(result.len(), 2);
        Ok(())
    }

    // --- get_wishlist_by_id ---

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_no_wishlist_for_the_id(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let id = WishlistId::default();
        let result = get_wishlist_by_id_inner(&state, &id, Language::English).await?;
        assert!(result.is_none());
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_return_the_wishlist_for_the_id(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let result = get_wishlist_by_id_inner(&state, &id, Language::English).await?;
        assert!(result.is_some());
        let view = result.unwrap();
        assert_eq!(view.name, "Test Wishlist");
        let items = view.items.expect("items should be present");
        assert_eq!(items.len(), 1);
        assert_eq!(
            serde_json::to_value(&items[0].railway_model)?,
            serde_json::json!({
                "railwayModelId": "trn:railway-model:acme:60100",
                "manufacturer": "ACME",
                "productCode": "60100",
                "description": "Test model",
                "scale": "H0",
                "epoch": "IV",
                "category": "LOCOMOTIVES",
                "powerMethod": "DC"
            })
        );
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_describe_every_item_in_the_language_when_it_can(
        pool: SqlitePool,
    ) -> Result<()> {
        let state = app_state(pool.clone());
        let id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let describe = async |lang| -> Result<Vec<String>> {
            let view = get_wishlist_by_id_inner(&state, &id, lang).await?.unwrap();
            let items = view.items.unwrap();
            Ok(items
                .into_iter()
                .map(|item| item.railway_model.description)
                .collect())
        };
        let only_english = vec!["Locomotiva elettrica E.444.005 Tartaruga"; 2];

        // Both items stand for the same model, which has no Italian text yet, then an empty one
        assert_eq!(describe(Language::Italian).await?, only_english);
        sqlx::query(
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description)
             VALUES ('trn:railway-model:acme:60100', 'it', ' ')",
        )
        .execute(&pool)
        .await?;
        assert_eq!(describe(Language::Italian).await?, only_english);

        sqlx::query(
            "UPDATE railway_model_translations SET description = 'Tartaruga'
             WHERE language_code = 'it'",
        )
        .execute(&pool)
        .await?;
        assert_eq!(describe(Language::Italian).await?, vec!["Tartaruga"; 2]);
        assert_eq!(describe(Language::English).await?, only_english);
        Ok(())
    }

    // --- create_wishlist ---

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_persist_a_new_wishlist_and_return_its_preview(
        pool: SqlitePool,
    ) -> Result<()> {
        let state = app_state(pool);
        let args = CreateWishlistArgs {
            name: "New List".to_string(),
            notes: Some("my notes".to_string()),
            is_default: Some(true),
        };
        let preview = create_wishlist_inner(&state, args).await?;
        assert_eq!(preview.name, "New List");
        assert_eq!(preview.notes, Some("my notes".to_string()));
        assert!(preview.is_default);

        // Verify it's retrievable
        let lists = get_wishlists_inner(&state).await?;
        assert_eq!(lists.len(), 1);
        Ok(())
    }

    // --- rename_wishlist ---

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_update_the_wishlist_name(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let args = RenameWishlistArgs {
            wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
            name: "Renamed List".to_string(),
        };
        rename_wishlist_inner(&state, args).await?;

        let id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let view = get_wishlist_by_id_inner(&state, &id, Language::English)
            .await?
            .unwrap();
        assert_eq!(view.name, "Renamed List");
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_refuse_the_name_of_another_wishlist(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let create = |name: &str| CreateWishlistArgs {
            name: name.to_string(),
            notes: None,
            is_default: None,
        };
        let other = create_wishlist_inner(&state, create("Christmas")).await?;

        for taken in ["Test Wishlist", "  test WISHLIST "] {
            let created = create_wishlist_inner(&state, create(taken)).await;
            assert!(matches!(created, Err(CommandError::Conflict { .. })));

            let args = RenameWishlistArgs {
                wishlist_id: other.id.to_string(),
                name: taken.to_string(),
            };
            let renamed = rename_wishlist_inner(&state, args).await;
            assert!(matches!(renamed, Err(CommandError::Conflict { .. })));
        }

        let mut names: Vec<String> = get_wishlists_inner(&state)
            .await?
            .into_iter()
            .map(|wishlist| wishlist.name)
            .collect();
        names.sort();
        assert_eq!(names, ["Christmas", "Test Wishlist"]);
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_change_only_the_case_of_a_name(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let args = RenameWishlistArgs {
            wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
            name: "TEST WISHLIST".to_string(),
        };
        rename_wishlist_inner(&state, args).await?;
        assert_eq!(get_wishlists_inner(&state).await?[0].name, "TEST WISHLIST");
        Ok(())
    }

    // --- delete_wishlist ---

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_delete_a_wishlist(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let id = "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string();
        delete_wishlist_inner(&state, id.clone()).await?;

        let wid = WishlistId::try_from(id.as_str())?;
        let result = get_wishlist_by_id_inner(&state, &wid, Language::English).await?;
        assert!(result.is_none());
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_an_error_when_deleting_a_missing_wishlist(
        pool: SqlitePool,
    ) -> Result<()> {
        let state = app_state(pool);
        let id = WishlistId::default().to_string();
        let result = delete_wishlist_inner(&state, id).await;
        assert!(result.is_err());
        Ok(())
    }

    // --- set_default_wishlist ---

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_mark_the_correct_list_as_default(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        // test_wishlists.sql: wishlist 1 is not default, wishlist 2 is default
        let id = "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string();
        set_default_wishlist_inner(&state, id.clone()).await?;

        let lists = get_wishlists_inner(&state).await?;
        let target = lists.iter().find(|w| w.id.to_string() == id).unwrap();
        assert!(target.is_default);
        Ok(())
    }

    // --- add_to_wishlist ---

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_append_an_item_to_the_wishlist(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let args = AddToWishlistArgs {
            wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
            railway_model_id: "trn:railway-model:acme:60100".to_string(),
            priority: None,
            status: None,
            desired_price_amount: Some(9900),
            desired_price_currency: Some("EUR".to_string()),
            notes: None,
            added_date: None,
        };
        let item = add_to_wishlist_inner(&state, args).await?;
        assert_eq!(
            item.railway_model_id.to_string(),
            "trn:railway-model:acme:60100"
        );
        assert_eq!(item.added_date, chrono::Local::now().date_naive());

        // Verify count increased
        let id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let view = get_wishlist_by_id_inner(&state, &id, Language::English)
            .await?
            .unwrap();
        assert_eq!(view.items.unwrap().len(), 2);
        Ok(())
    }

    // --- remove_from_wishlist ---

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_remove_an_item_from_the_wishlist(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let item_id = "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25".to_string();
        remove_from_wishlist_inner(&state, item_id).await?;

        let id = WishlistId::try_from("trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9")?;
        let view = get_wishlist_by_id_inner(&state, &id, Language::English)
            .await?
            .unwrap();
        assert!(view.items.unwrap().is_empty());
        Ok(())
    }

    // --- move_item_to_list ---

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_move_an_item_to_another_list(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let args = MoveWishlistItemArgs {
            item_id: "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25".to_string(),
            destination_wishlist_id: "trn:wishlist:c9950910-96e1-47ae-8097-cd0ebbaa83f5"
                .to_string(),
            wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
        };
        move_item_to_list_inner(&state, args).await?;

        let dest_id = WishlistId::try_from("trn:wishlist:c9950910-96e1-47ae-8097-cd0ebbaa83f5")?;
        let dest = get_wishlist_by_id_inner(&state, &dest_id, Language::English)
            .await?
            .unwrap();
        // destination had 2 items, now has 3
        assert_eq!(dest.items.unwrap().len(), 3);
        Ok(())
    }

    // --- update_wishlist_item ---

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_change_the_priority_of_an_item(pool: SqlitePool) -> Result<()> {
        use crate::wishlists::domain::wishlist_priority::WishlistPriority;

        let state = app_state(pool);
        let args = UpdateWishlistItemArgs {
            wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
            item_id: "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25".to_string(),
            priority: Some(WishlistPriority::High),
            status: None,
            desired_price_amount: None,
            desired_price_currency: None,
            added_date: None,
            notes: None,
        };
        let item = update_wishlist_item_inner(&state, args).await?;
        assert_eq!(item.priority, WishlistPriority::High);
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlist.sql")
    )]
    async fn it_should_store_keep_and_clear_item_notes(pool: SqlitePool) -> Result<()> {
        use crate::wishlists::domain::wishlist_priority::WishlistPriority;

        let item_id = "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25";
        let state = app_state(pool.clone());
        let args = |priority, notes| UpdateWishlistItemArgs {
            wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
            item_id: item_id.to_string(),
            priority,
            status: None,
            desired_price_amount: None,
            desired_price_currency: None,
            added_date: None,
            notes,
        };
        let text = Some("With sound".to_string());

        for (priority, notes, stored) in [
            (None, Some(text.clone()), text.clone()),
            // Changing another field must not touch the notes
            (Some(WishlistPriority::High), None, text),
            (None, Some(None), None),
        ] {
            update_wishlist_item_inner(&state, args(priority, notes)).await?;
            let saved: Option<String> =
                sqlx::query_scalar("SELECT notes FROM wishlist_items WHERE id = ?")
                    .bind(item_id)
                    .fetch_one(&pool)
                    .await?;
            assert_eq!(saved, stored);
        }
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_wishlists.sql")
    )]
    async fn it_should_buy_a_model_without_a_price(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool.clone());
        let bought = [
            (
                "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25",
                None,
                Some("Fixture item notes"),
            ),
            (
                "trn:wishlist-item:d3aae962-b6da-45a2-addd-9f58dee5951b",
                Some(String::new()),
                None,
            ),
        ];

        for (item_id, notes, stored) in bought {
            let args = PurchaseWishlistArgs {
                wishlist_id: "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string(),
                wishlist_item_id: item_id.to_string(),
                price_amount: 0,
                // No rate is needed without a price
                price_currency: "CHF".to_string(),
                purchase_date: chrono::NaiveDate::from_ymd_opt(2025, 12, 27).expect("valid date"),
                seller_id: None,
                purchase_condition: None,
                model_condition: None,
                box_condition: None,
                notes,
            };
            purchase_wishlist_item_inner(&state, args).await?;

            let price: Option<i64> = sqlx::query_scalar(
                "SELECT purchased_price_amount FROM wishlist_items WHERE id = ?",
            )
            .bind(item_id)
            .fetch_one(&pool)
            .await?;
            assert_eq!(price, None);
            let (price, notes): (Option<i64>, Option<String>) = sqlx::query_as(
                "SELECT pi.purchased_price_amount, ci.notes FROM collection_items ci
                 JOIN purchase_infos pi ON pi.collection_item_id = ci.id
                 ORDER BY ci.rowid DESC LIMIT 1",
            )
            .fetch_one(&pool)
            .await?;
            assert_eq!((price, notes.as_deref()), (None, stored));
        }
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_wishlist.sql",
            "../../../fixtures/test_railway_company.sql"
        )
    )]
    async fn it_should_insert_a_new_item_for_a_railway_model(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let wishlist_id = "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9".to_string();
        let args = AddRailwayModelToWishListArgs {
            railway_model: SimplifiedRailwayModelArgs {
                manufacturer_id: "trn:manufacturer:acme".to_string(),
                product_code: "WL-NEW-100".to_string(),
                description: LocalizedText::in_language(
                    Language::Italian,
                    "Wishlist model from handler test",
                ),
                category: "LOCOMOTIVES".to_string(),
                scale: "H0".to_string(),
                epoch: "IV".to_string(),
                power_method: "DC".to_string(),
                rolling_stocks: vec![RollingStockInput {
                    road_number: Some("E.900.001".to_string()),
                    rolling_stock_type: Some("ELECTRIC_LOCOMOTIVE".to_string()),
                    ..RollingStockInput::for_test(RollingStockCategory::Locomotive, "E.900")
                }],
                details: LocalizedText::default(),
                delivery_date: None,
                availability_status: None,
            },
            wishlist_id: wishlist_id.clone(),
            priority: None,
            status: None,
            desired_price_amount: Some(15000),
            desired_price_currency: Some("EUR".to_string()),
            notes: Some("added by add_railway_model_to_wish_list test".to_string()),
            added_date: Some(chrono::NaiveDate::from_ymd_opt(2025, 2, 14).expect("valid date")),
        };

        add_railway_model_to_wish_list_inner(&state, args).await?;

        let id = WishlistId::try_from(wishlist_id.as_str())?;
        let updated = get_wishlist_by_id_inner(&state, &id, Language::English)
            .await?
            .expect("wishlist should exist");
        let items = updated.items.expect("wishlist items should be present");
        assert_eq!(items.len(), 2);

        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_wishlist.sql",
            "../../../fixtures/test_railway_company.sql"
        )
    )]
    async fn it_should_fill_in_only_what_a_stored_model_is_missing(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool.clone());
        let args = |scale: &str, epoch: &str, category: &str, power_method: &str| {
            serde_json::from_value::<AddRailwayModelToWishListArgs>(serde_json::json!({
                "railwayModel": {
                    "manufacturerId": "trn:manufacturer:acme",
                    "productCode": "QA-1001",
                    "description": { "en": category },
                    "category": category,
                    "scale": scale,
                    "epoch": epoch,
                    "powerMethod": power_method,
                    "rollingStocks": []
                },
                "wishlistId": "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9"
            }))
        };

        let first = args("H0", "IV", "LOCOMOTIVES", "DC")?;
        let result = add_railway_model_to_wish_list_inner(&state, first).await?;
        assert!(!result.model_already_existed);
        let mut second = args("N", "VI", "FREIGHT_CARS", "AC")?;
        second.railway_model.delivery_date = Some("2019/05".to_string());
        let result = add_railway_model_to_wish_list_inner(&state, second).await?;
        assert!(result.model_already_existed);
        assert_eq!(
            result.filled_details,
            vec![RailwayModelDetail::DeliveryDate]
        );

        let stored: String = sqlx::query_scalar(
            "SELECT json_array(scale, epoch, category, power_method, delivery_date)
             FROM railway_models WHERE product_code = 'QA-1001'",
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(stored, r#"["H0","IV","LOCOMOTIVES","DC","2019/05"]"#);
        Ok(())
    }

    // --- track_wishlist_price / remove_wishlist_price ---

    const WISHLIST_1: &str = "trn:wishlist:58fb6f1d-d838-44b5-b65c-21e5388ca4c9";
    const WISHLIST_2: &str = "trn:wishlist:c9950910-96e1-47ae-8097-cd0ebbaa83f5";
    const ITEM: &str = "trn:wishlist-item:2af7578c-8857-4894-8c93-0be4b579ff25";

    fn price_args(amount: i64, day: u32) -> TrackWishlistPriceArgs {
        TrackWishlistPriceArgs {
            wishlist_id: WISHLIST_1.to_string(),
            item_id: ITEM.to_string(),
            seller_id: "trn:seller:model-train-shop".to_string(),
            price_amount: amount,
            price_currency: "EUR".to_string(),
            observed_on: chrono::NaiveDate::from_ymd_opt(2025, 3, day).expect("valid date"),
        }
    }

    async fn stored_item(state: &AppState, wishlist_id: &str) -> Result<Vec<i64>> {
        let view = get_wishlist_by_id_inner(
            state,
            &WishlistId::try_from(wishlist_id)?,
            Language::English,
        )
        .await?
        .expect("wishlist");
        let item = view
            .items
            .expect("items")
            .into_iter()
            .find(|i| i.id.as_ref() == ITEM)
            .expect("item");
        assert_eq!(item.desired_price.map(|p| p.amount), Some(17500));
        Ok(item.tracked_prices.iter().map(|p| p.price.amount).collect())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_wishlists.sql",
            "../../../fixtures/test_seller.sql"
        )
    )]
    async fn it_should_add_keep_and_remove_tracked_prices(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool.clone());
        for (amount, day) in [(22000, 5), (23500, 10), (23500, 10)] {
            track_wishlist_price_inner(&state, price_args(amount, day)).await?;
        }
        let item = track_wishlist_price_inner(&state, price_args(25000, 1)).await?;
        let amounts: Vec<i64> = item.tracked_prices.iter().map(|p| p.price.amount).collect();
        assert_eq!(amounts, [23500, 23500, 22000, 25000]);
        assert_eq!(stored_item(&state, WISHLIST_1).await?, amounts);

        let removal = RemoveWishlistPriceArgs {
            wishlist_id: WISHLIST_1.to_string(),
            item_id: ITEM.to_string(),
            price_id: item.tracked_prices[0].id.to_string(),
        };
        remove_wishlist_price_inner(&state, removal.clone()).await?;
        assert_eq!(
            stored_item(&state, WISHLIST_1).await?,
            [23500, 22000, 25000]
        );
        assert!(remove_wishlist_price_inner(&state, removal).await.is_err());

        // The history follows the item to another list, and goes away with it
        move_item_to_list_inner(
            &state,
            MoveWishlistItemArgs {
                item_id: ITEM.to_string(),
                wishlist_id: WISHLIST_1.to_string(),
                destination_wishlist_id: WISHLIST_2.to_string(),
            },
        )
        .await?;
        assert_eq!(
            stored_item(&state, WISHLIST_2).await?,
            [23500, 22000, 25000]
        );
        remove_from_wishlist_inner(&state, ITEM.to_string()).await?;
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM wishlist_item_prices")
            .fetch_one(&pool)
            .await?;
        assert_eq!(left, 0);
        Ok(())
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_wishlists.sql",
            "../../../fixtures/test_seller.sql"
        )
    )]
    async fn it_should_reject_invalid_price_tracking_args(pool: SqlitePool) -> Result<()> {
        let state = app_state(pool);
        let valid = price_args(100, 1);
        for args in [
            price_args(0, 1),
            TrackWishlistPriceArgs {
                price_currency: "XXX".to_string(),
                ..valid.clone()
            },
            TrackWishlistPriceArgs {
                seller_id: String::new(),
                ..valid.clone()
            },
            TrackWishlistPriceArgs {
                seller_id: "trn:seller:unknown".to_string(),
                ..valid.clone()
            },
            TrackWishlistPriceArgs {
                observed_on: chrono::NaiveDate::from_ymd_opt(2099, 1, 1).expect("valid date"),
                ..valid
            },
        ] {
            assert!(track_wishlist_price_inner(&state, args).await.is_err());
        }
        assert!(stored_item(&state, WISHLIST_1).await?.is_empty());
        Ok(())
    }
}
