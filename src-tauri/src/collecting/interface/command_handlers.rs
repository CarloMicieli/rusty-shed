use crate::app_uow::AppUnitOfWork;
use crate::catalog::application::{SaveRailwayModel, SaveRailwayModelInput};
use crate::catalog::interface::AddRailwayModelResult;
use crate::collecting::application::AddCollectionItemInput as DomainAddCollectionItemInput;
use crate::collecting::application::{
    AddCollectionItem, FindStoredModel, GetCollection, GetOtherItemCounts, ReceivePreorder,
    ReceivePreorderInput, RemoveCollectionItem, SellCollectionItem,
    SellCollectionItemInput as DomainSellCollectionItemInput, UpdateCollectionItem,
};
use crate::collecting::domain::CollectionUowExt;
use crate::collecting::domain::{
    BoxCondition, CollectionItemUpdate, ModelCondition, PreOrderInfo, PurchaseCondition, SaleTerms,
    UpdateCollectionItemInput,
};
use crate::collecting::domain::{
    CollectionItemId, CollectionView, OtherItemCounts, StoredModelView,
};
use crate::collecting::interface::command_args::{
    AddRailwayModelToCollectionArgs, ReceivePreorderArgs, SellCollectionItemArgs,
};
use crate::collecting::interface::{
    AddCollectionItemArgs, CollectionItemUpdateArgs, RemoveCollectionItemArgs, SaleArgs,
    UpdateCollectionItemArgs,
};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Currency, Language, MonetaryAmount};
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::purchases::application::{PurchaseQuote, ValuePurchase};
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::sellers::application::favourite_frequent_seller::FavouriteFrequentSeller;
use crate::sellers::domain::seller_id::SellerId;
use crate::state::AppState;
use chrono::NaiveDate;
use garde::Validate;
use std::convert::TryFrom;
use tracing::info;

#[derive(serde::Serialize, specta::Type)]
pub struct DetailedCollectionItemView {
    pub model: Option<crate::catalog::domain::railway_model::RailwayModelView>,
    pub seller: Option<crate::sellers::application::seller_view::SellerView>,
}

pub async fn get_collection_item_details_inner(
    state: &AppState,
    railway_model_id: String,
    seller_id: Option<String>,
    lang: Language,
) -> Result<DetailedCollectionItemView, CommandError> {
    let r_id =
        crate::catalog::domain::railway_model::RailwayModelId::try_from(railway_model_id.as_str())
            .map_err(|_| CommandError::validation_field("railway_model_id", "invalid format"))?;

    let model = crate::catalog::interface::command_handlers::get_railway_model_by_id_inner(
        state, r_id, lang,
    )
    .await?;

    let seller = match seller_id {
        Some(ref s) => {
            let s_id = SellerId::try_from(s.as_str())
                .map_err(|_| CommandError::validation_field("seller_id", "invalid format"))?;
            crate::sellers::interface::command_handlers::get_seller_by_id_inner(state, s_id).await?
        }
        None => None,
    };

    Ok(DetailedCollectionItemView { model, seller })
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_collection_item_details(
    state: tauri::State<'_, AppState>,
    railway_model_id: String,
    seller_id: Option<String>,
    lang: Language,
) -> Result<DetailedCollectionItemView, CommandError> {
    get_collection_item_details_inner(&state, railway_model_id, seller_id, lang).await
}

pub async fn find_stored_model_inner(
    state: &AppState,
    manufacturer_id: &str,
    product_code: &str,
    lang: Language,
) -> Result<Option<StoredModelView>, CommandError> {
    info!("Looking for a stored model: {manufacturer_id} {product_code}");
    let mut session = state.read_session().await?;
    Ok(FindStoredModel::execute(&mut session, manufacturer_id, product_code, lang).await?)
}

/// Find the model with this manufacturer and product code, if the catalog has it, and the copies
/// of it in the collection.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn find_stored_model(
    state: tauri::State<'_, AppState>,
    manufacturer_id: String,
    product_code: String,
    lang: Language,
) -> Result<Option<StoredModelView>, CommandError> {
    find_stored_model_inner(&state, &manufacturer_id, &product_code, lang).await
}

pub async fn get_other_item_counts_inner(
    state: &AppState,
) -> Result<OtherItemCounts, CommandError> {
    info!("get_other_item_counts");
    let mut session = state.read_session().await?;
    Ok(GetOtherItemCounts::execute(&mut session).await?)
}

/// Count the publications, track and scenery kits of the user.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_other_item_counts(
    state: tauri::State<'_, AppState>,
) -> Result<OtherItemCounts, CommandError> {
    get_other_item_counts_inner(&state).await
}

pub async fn get_collection_inner(
    state: &AppState,
    lang: Language,
) -> Result<CollectionView, CommandError> {
    info!("Fetching collection");

    let mut session = state.read_session().await?;

    let collection = GetCollection::execute(&mut session, lang).await?;

    Ok(collection)
}

/// Tauri command to retrieve the default collection.
///
/// This handler constructs the repository and query handler, executes the query
/// asynchronously and returns the `CollectionView` on success. On failure, it
/// converts the error into a `CommandError` preserving the error
/// message for logging/debugging.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
/// * `lang`: the language of liveries and series.
///
/// Returns:
/// - `Ok(CollectionView)` when retrieval succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_collection(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<CollectionView, CommandError> {
    get_collection_inner(&state, lang).await
}

fn parse_remove_collection_item_input(
    args: RemoveCollectionItemArgs,
) -> Result<(CollectionItemId, NaiveDate), CommandError> {
    args.validate().map_err(CommandError::from)?;

    let collection_item_id = CollectionItemId::try_from(args.collection_item_id)
        .map_err(|_| CommandError::validation_field("collection_item_id", "invalid"))?;

    let removed_date = NaiveDate::parse_from_str(&args.removed_date, "%Y-%m-%d")
        .map_err(|_| CommandError::validation_field("removed_date", "invalid"))?;

    Ok((collection_item_id, removed_date))
}

pub async fn remove_collection_item_inner(
    state: &AppState,
    args: RemoveCollectionItemArgs,
) -> Result<CollectionItemId, CommandError> {
    info!("Removing collection item: {:?}", args);
    let (item_id, removed_date) = parse_remove_collection_item_input(args)?;

    let mut unit_of_work = state.unit_of_work().await?;

    let removed_id =
        RemoveCollectionItem::execute(&mut unit_of_work, item_id, removed_date).await?;
    unit_of_work.commit().await?;

    Ok(removed_id)
}

/// Tauri command to remove an item from the collection.
///
/// This handler constructs the repository and command handler, executes the command
/// asynchronously and returns the removed `CollectionItemId` on success. On failure, it
/// converts the error into a `CommandError` preserving the error
/// message for logging/debugging.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
/// * `args`: Input parameters for removing the collection item.
///
/// Returns:
/// - `Ok(CollectionItemId)` when removal succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn remove_collection_item(
    state: tauri::State<'_, AppState>,
    args: RemoveCollectionItemArgs,
) -> Result<CollectionItemId, CommandError> {
    remove_collection_item_inner(&state, args).await
}

pub async fn sell_collection_item_inner(
    state: &AppState,
    args: SellCollectionItemArgs,
) -> Result<(), CommandError> {
    info!("Selling collection item: {:?}", args);

    args.validate().map_err(CommandError::from)?;

    let collection_item_id = CollectionItemId::try_from(args.item_id)
        .map_err(|_| CommandError::validation_field("item_id", "invalid"))?;

    let sale_date = NaiveDate::parse_from_str(&args.sale_date, "%Y-%m-%d")
        .map_err(|_| CommandError::validation_field("sale_date", "invalid"))?;

    let currency = Currency::from_code(&args.currency)
        .map_err(|_| CommandError::validation_field("currency", "invalid"))?;

    let sale_price = MonetaryAmount::new(args.amount, currency);

    let domain_input = DomainSellCollectionItemInput {
        collection_item_id,
        sale_date,
        sale_price,
        buyer_id: args.buyer_id,
    };

    let mut unit_of_work = state.unit_of_work().await?;
    SellCollectionItem::execute(&mut unit_of_work, domain_input).await?;
    unit_of_work.commit().await?;

    Ok(())
}

/// Tauri command to sell an item from the collection.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn sell_collection_item(
    state: tauri::State<'_, AppState>,
    args: SellCollectionItemArgs,
) -> Result<(), CommandError> {
    sell_collection_item_inner(&state, args).await
}

pub async fn update_collection_item_inner(
    state: &AppState,
    args: UpdateCollectionItemArgs,
) -> Result<(), CommandError> {
    info!("Updating collection item: {:?}", args);

    args.validate().map_err(CommandError::from)?;

    let collection_item_id = parse_collection_item_id(args.collection_item_id)?;

    let update = match args.update {
        CollectionItemUpdateArgs::Seller { seller_id } => {
            CollectionItemUpdate::Seller(parse_optional_seller_id(seller_id)?)
        }
        CollectionItemUpdateArgs::Price { amount, currency } => {
            CollectionItemUpdate::Price(parse_optional_price(amount, currency)?)
        }
        CollectionItemUpdateArgs::PurchaseDate { purchase_date } => {
            CollectionItemUpdate::PurchaseDate(purchase_date)
        }
        CollectionItemUpdateArgs::Preorder {
            deposit_amount,
            total_amount,
            currency,
            expected_date,
        } => CollectionItemUpdate::Preorder {
            deposit: parse_price(&currency, deposit_amount)?,
            total_price: parse_price(&currency, total_amount)?,
            expected_date,
        },
        CollectionItemUpdateArgs::Sale { sale } => {
            CollectionItemUpdate::Sale(sale.map(parse_sale).transpose()?)
        }
        CollectionItemUpdateArgs::AddedDate { added_date } => {
            CollectionItemUpdate::AddedDate(added_date)
        }
        CollectionItemUpdateArgs::Notes { notes } => CollectionItemUpdate::Notes(notes),
        CollectionItemUpdateArgs::PurchaseCondition { purchase_condition } => {
            CollectionItemUpdate::PurchaseCondition(parse_optional_purchase_condition(
                purchase_condition,
            )?)
        }
        CollectionItemUpdateArgs::ModelCondition { model_condition } => {
            CollectionItemUpdate::ModelCondition(parse_optional_model_condition(model_condition)?)
        }
        CollectionItemUpdateArgs::BoxCondition { box_condition } => {
            CollectionItemUpdate::BoxCondition(parse_optional_box_condition(box_condition)?)
        }
    };

    // A new price or date needs another value
    let quote = match &update {
        CollectionItemUpdate::Price(_) | CollectionItemUpdate::PurchaseDate(_) => {
            Some(quote_item_change(state, &collection_item_id, &update).await?)
        }
        _ => None,
    };

    let new_seller_id = match &update {
        CollectionItemUpdate::Seller(seller_id) => seller_id.clone(),
        _ => None,
    };

    let mut unit_of_work = state.unit_of_work().await?;
    let input = UpdateCollectionItemInput {
        collection_item_id: collection_item_id.clone(),
        update,
    };

    UpdateCollectionItem::execute(&mut unit_of_work, input).await?;
    if let Some(quote) = quote {
        value_item(&mut unit_of_work, &collection_item_id, &quote).await?;
    }
    FavouriteFrequentSeller::execute(&mut unit_of_work, new_seller_id.as_ref()).await?;
    unit_of_work.commit().await?;

    Ok(())
}

/// Prepares the value of an item whose price or purchase date changes.
async fn quote_item_change(
    state: &AppState,
    id: &CollectionItemId,
    update: &CollectionItemUpdate,
) -> Result<PurchaseQuote, CommandError> {
    let current = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find(PurchaseKind::RailwayModel, id.as_ref())
        .await?;
    let mut currency = current
        .as_ref()
        .and_then(|current| Some(current.paid.as_ref()?.currency));
    let mut date = current.as_ref().map(|current| current.purchase_date);
    match update {
        CollectionItemUpdate::Price(price) => {
            currency = price.as_ref().map(|price| price.currency);
        }
        CollectionItemUpdate::PurchaseDate(purchase_date) => date = purchase_date.or(date),
        _ => {}
    }
    let pricing = state.pricing();
    Ok(match (currency, date) {
        (Some(currency), Some(date)) => {
            pricing
                .quote_change(current.as_ref(), currency, date)
                .await?
        }
        // Without a price there is nothing to convert
        _ => pricing.quote([], NaiveDate::default()).await?,
    })
}

async fn value_item(
    unit_of_work: &mut Box<dyn AppUnitOfWork>,
    id: &CollectionItemId,
    quote: &PurchaseQuote,
) -> Result<(), CommandError> {
    ValuePurchase::execute(unit_of_work, PurchaseKind::RailwayModel, id.as_ref(), quote).await?;
    Ok(())
}

/// Tauri command to update mutable fields of an existing collection item.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_collection_item(
    state: tauri::State<'_, AppState>,
    args: UpdateCollectionItemArgs,
) -> Result<(), CommandError> {
    update_collection_item_inner(&state, args).await
}

pub async fn add_collection_item_inner(
    state: &AppState,
    args: AddCollectionItemArgs,
) -> Result<CollectionItemId, CommandError> {
    info!("Adding collection item: {:?}", args);

    args.validate().map_err(CommandError::from)?;

    let domain_cmd = match DomainAddCollectionItemInput::try_from(args) {
        Ok(v) => v,
        Err(e) => return Err(CommandError::from(e)),
    };
    let quote = state
        .pricing()
        .quote(
            (domain_cmd.price.amount > 0).then_some(domain_cmd.price.currency),
            domain_cmd.purchase_date,
        )
        .await?;
    let seller_id = domain_cmd.seller_id.clone();
    let mut unit_of_work = state.unit_of_work().await?;

    let id_provider = RuntimeIdProvider::new();
    let purchase_info_provider = RuntimeIdProvider::new();

    let item_id = AddCollectionItem::execute(
        &mut unit_of_work,
        id_provider,
        purchase_info_provider,
        domain_cmd,
    )
    .await?;
    value_item(&mut unit_of_work, &item_id, &quote).await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;

    unit_of_work.commit().await?;

    Ok(item_id)
}

/// Tauri command to add a new item to the collection.
///
/// This handler constructs the repository and command handler, executes the command
/// asynchronously and returns the newly created `CollectionItemId` on success. On failure, it
/// converts the error into a `CommandError` preserving the error
/// message for logging/debugging.
///
/// Parameters:
/// * `state`: Tauri-managed application state which provides a database pool.
/// * `args`: Input parameters for adding the collection item.
///
/// Returns:
/// - `Ok(CollectionItemId)` when addition succeeds.
/// - `Err(CommandError)` when the use-case returns an error.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_collection_item(
    state: tauri::State<'_, AppState>,
    args: AddCollectionItemArgs,
) -> Result<CollectionItemId, CommandError> {
    add_collection_item_inner(&state, args).await
}

pub async fn add_railway_model_to_collection_inner(
    state: &AppState,
    args: AddRailwayModelToCollectionArgs,
) -> Result<AddRailwayModelResult, CommandError> {
    info!("add_railway_model_to_collection (collecting): {:?}", args);

    args.validate().map_err(CommandError::from)?;

    let price = parse_price(&args.price_currency, args.price_amount)?;
    // A pre-order is converted when it is received, and an unknown price never
    let is_preorder = args.purchase_type.as_deref() == Some("PREORDER");
    let preorder = is_preorder
        .then(|| parse_preorder_amounts(&args))
        .transpose()?;
    let to_convert = (!is_preorder && price.amount > 0).then_some(price.currency);
    let quote = state
        .pricing()
        .quote(to_convert, args.purchase_date)
        .await?;

    let mut unit_of_work = state.unit_of_work().await?;

    let save_input: SaveRailwayModelInput = args.railway_model.try_into()?;

    let railway_model = SaveRailwayModel::execute(&mut unit_of_work, save_input).await?;

    let seller_id = parse_optional_seller_id(args.seller_id.clone())?;
    let purchase_condition = parse_optional_purchase_condition(args.purchase_condition.clone())?;
    let model_condition = parse_optional_model_condition(args.model_condition.clone())?;
    let box_condition = parse_optional_box_condition(args.box_condition.clone())?;

    let add_input = DomainAddCollectionItemInput {
        railway_model_id: railway_model.id.clone(),
        price,
        seller_id: seller_id.clone(),
        added_date: args.added_date,
        purchase_date: args.purchase_date,
        purchase_condition,
        model_condition,
        box_condition,
        notes: args.notes,
    };

    let id_provider = RuntimeIdProvider::new();
    let purchase_info_provider = RuntimeIdProvider::new();

    let item_id = AddCollectionItem::execute(
        &mut unit_of_work,
        id_provider,
        purchase_info_provider,
        add_input,
    )
    .await?;

    // If the user added a preorder, patch the purchase_info row with preorder details
    if let Some((deposit, total_price)) = preorder {
        unit_of_work
            .collections_repository()
            .convert_to_preorder(
                &item_id,
                deposit.amount,
                deposit.currency.to_code(),
                total_price.amount,
                total_price.currency.to_code(),
                args.expected_date,
            )
            .await?;
    }
    value_item(&mut unit_of_work, &item_id, &quote).await?;
    FavouriteFrequentSeller::execute(&mut unit_of_work, seller_id.as_ref()).await?;

    unit_of_work.commit().await?;

    Ok(railway_model.into())
}

fn parse_collection_item_id(raw: String) -> Result<CollectionItemId, CommandError> {
    CollectionItemId::try_from(raw)
        .map_err(|_| CommandError::validation_field("collection_item_id", "invalid"))
}

fn parse_optional_seller_id(raw: Option<String>) -> Result<Option<SellerId>, CommandError> {
    match raw {
        Some(value) => SellerId::try_from(value.as_str())
            .map(Some)
            .map_err(|_| CommandError::validation_field("seller_id", "invalid")),
        None => Ok(None),
    }
}

fn parse_sale(args: SaleArgs) -> Result<SaleTerms, CommandError> {
    Ok(SaleTerms {
        sale_date: args.sale_date,
        sale_price: parse_price(&args.currency, args.amount)?,
        buyer_id: parse_optional_seller_id(args.buyer_id)?,
    })
}

fn parse_price(price_currency: &str, price_amount: i64) -> Result<MonetaryAmount, CommandError> {
    let currency = Currency::from_code(price_currency)
        .map_err(|e| CommandError::from(DomainError::validation(e.to_string())))?;
    Ok(MonetaryAmount::new(price_amount, currency))
}

/// The deposit and the total price of a new pre-order.
fn parse_preorder_amounts(
    args: &AddRailwayModelToCollectionArgs,
) -> Result<(MonetaryAmount, MonetaryAmount), CommandError> {
    let deposit = parse_price(
        args.deposit_currency
            .as_deref()
            .unwrap_or(&args.price_currency),
        args.deposit_amount.unwrap_or(0),
    )?;
    let total_price = parse_price(
        args.preorder_total_currency
            .as_deref()
            .unwrap_or(&args.price_currency),
        args.preorder_total_amount.unwrap_or(args.price_amount),
    )?;
    PreOrderInfo::validate_deposit(&deposit, &total_price)?;
    Ok((deposit, total_price))
}

fn parse_optional_price(
    amount: Option<i64>,
    currency: Option<String>,
) -> Result<Option<MonetaryAmount>, CommandError> {
    match (amount, currency) {
        (Some(raw_amount), Some(raw_currency)) => {
            if raw_amount < 0 {
                return Err(CommandError::validation_field("amount", "must_be_positive"));
            }
            let parsed_currency = Currency::from_code(&raw_currency)
                .map_err(|_| CommandError::validation_field("currency", "invalid"))?;
            // Zero means that the price is not known
            Ok(Some(MonetaryAmount::new(raw_amount, parsed_currency))
                .filter(|price| price.amount != 0))
        }
        (None, None) => Ok(None),
        _ => Err(CommandError::validation_field(
            "price",
            "amount_and_currency_must_be_both_present_or_null",
        )),
    }
}

fn parse_optional_purchase_condition(
    raw: Option<String>,
) -> Result<Option<PurchaseCondition>, CommandError> {
    match raw {
        Some(value) => value
            .parse::<PurchaseCondition>()
            .map(Some)
            .map_err(|_| CommandError::validation_field("purchase_condition", "invalid")),
        None => Ok(None),
    }
}

fn parse_optional_model_condition(
    raw: Option<String>,
) -> Result<Option<ModelCondition>, CommandError> {
    match raw {
        Some(value) => value
            .parse::<ModelCondition>()
            .map(Some)
            .map_err(|_| CommandError::validation_field("model_condition", "invalid")),
        None => Ok(None),
    }
}

fn parse_optional_box_condition(raw: Option<String>) -> Result<Option<BoxCondition>, CommandError> {
    match raw {
        Some(value) => value
            .parse::<BoxCondition>()
            .map(Some)
            .map_err(|_| CommandError::validation_field("box_condition", "invalid")),
        None => Ok(None),
    }
}

/// Simplified flow: create the railway model, or fill in what the stored one is missing, and add it to the default collection.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_railway_model_to_collection(
    state: tauri::State<'_, AppState>,
    args: AddRailwayModelToCollectionArgs,
) -> Result<AddRailwayModelResult, CommandError> {
    add_railway_model_to_collection_inner(&state, args).await
}

pub async fn receive_preorder_inner(
    state: &AppState,
    args: ReceivePreorderArgs,
) -> Result<(), CommandError> {
    info!("receive_preorder (collecting): {:?}", args);
    args.validate().map_err(CommandError::from)?;

    let item_id = CollectionItemId::try_from(args.item_id.as_str())
        .map_err(|_| CommandError::validation_field("item_id", "invalid"))?;
    let received_date = NaiveDate::parse_from_str(&args.received_date, "%Y-%m-%d")
        .map_err(|_| CommandError::validation_field("received_date", "invalid date format"))?;

    let currency = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find_preorder_currency(item_id.as_ref())
        .await?;
    let quote = state.pricing().quote(currency, received_date).await?;

    let mut uow = state.unit_of_work().await?;
    ReceivePreorder::execute(
        &mut uow,
        ReceivePreorderInput {
            collection_item_id: item_id.clone(),
            received_date,
        },
    )
    .await?;
    value_item(&mut uow, &item_id, &quote).await?;
    uow.commit().await?;
    Ok(())
}

#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn receive_preorder(
    state: tauri::State<'_, AppState>,
    args: ReceivePreorderArgs,
) -> Result<(), CommandError> {
    receive_preorder_inner(&state, args).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::Category;
    use crate::catalog::domain::railway_model::{RailwayModelDetail, RollingStockInput};
    use crate::catalog::interface::SimplifiedRailwayModelArgs;
    use crate::collecting::domain::PurchaseInfo;
    use crate::core::domain::{Language, LocalizedText};
    use crate::prototypes::domain::classification::RollingStockCategory;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;
    use sqlx::{Row, SqlitePool};

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    // ── remove_collection_item_inner ─────────────────────────────────────

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_count_nothing_besides_models_in_an_empty_database(pool: SqlitePool) {
        let counts = get_other_item_counts_inner(&app_state(pool))
            .await
            .expect("query should succeed");

        assert_eq!(counts, OtherItemCounts::default());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_count_publications_by_status_and_the_pieces_in_every_inventory(
        pool: SqlitePool,
    ) {
        for sql in [
            "INSERT INTO manufacturers (id, name, status) \
             VALUES ('trn:manufacturer:acme', 'ACME', 'ACTIVE')",
            "INSERT INTO publications (id, type, language) \
             VALUES ('p1', 'BOOK', 'en'), ('p2', 'BOOK', 'en'), ('p3', 'BOOK', 'en'), \
                    ('neither', 'BOOK', 'en')",
            "INSERT INTO user_publications (publication_id, status) \
             VALUES ('p1', 'OWNED'), ('p2', 'OWNED'), ('p3', 'WANTED')",
            "INSERT INTO track_products (id, track_id, manufacturer_id, product_code) \
             VALUES ('1', 't1', 'trn:manufacturer:acme', '1'), \
                    ('2', 't2', 'trn:manufacturer:acme', '2')",
            "INSERT INTO track_inventories (id, name) VALUES ('a', 'A'), ('b', 'B')",
            "INSERT INTO track_inventory_items (inventory_id, track_id, quantity, required) \
             VALUES ('a', 't1', 10, 50), ('a', 't2', 0, 5), ('b', 't1', 7, 0)",
            "INSERT INTO scenery_products (id, manufacturer_id, product_code, scale) \
             VALUES ('s1', 'trn:manufacturer:acme', '1', 'NEUTRAL')",
            "INSERT INTO scenery_inventories (id, name) VALUES ('a', 'A'), ('b', 'B')",
            "INSERT INTO scenery_inventory_items (inventory_id, scenery_id, quantity) \
             VALUES ('a', 's1', 2), ('b', 's1', 3)",
        ] {
            sqlx::query(sql).execute(&pool).await.expect("seed");
        }

        let counts = get_other_item_counts_inner(&app_state(pool))
            .await
            .expect("query should succeed");

        assert_eq!(
            counts,
            OtherItemCounts {
                owned_publications: 2,
                wanted_publications: 1,
                track_pieces: 17,
                scenery_kits: 5,
            }
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_when_removing_an_empty_id(pool: SqlitePool) {
        let state = app_state(pool);
        let args = RemoveCollectionItemArgs {
            collection_item_id: String::new(),
            removed_date: "2025-01-01".to_string(),
        };
        let result = remove_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_remove_an_item_and_count_it_no_more(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let item_id = "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730";
        let args = RemoveCollectionItemArgs {
            collection_item_id: item_id.to_string(),
            removed_date: "2025-01-01".to_string(),
        };

        let removed_id = remove_collection_item_inner(&state, args)
            .await
            .expect("the item should be removed");

        assert_eq!(removed_id.to_string(), item_id);
        let removed_date: Option<String> =
            sqlx::query_scalar("SELECT removed_date FROM collection_items WHERE id = ?1")
                .bind(item_id)
                .fetch_one(&pool)
                .await
                .expect("the item is kept with its date");
        assert_eq!(removed_date.as_deref(), Some("2025-01-01"));
        let collection = get_collection_inner(&state, Language::English)
            .await
            .expect("the collection should load");
        assert_eq!(
            collection.items[0].railway_model.category,
            Category::Locomotives
        );
        assert_eq!(collection.summary.locomotives_count, 0);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_return_not_found_when_removing_a_missing_item(pool: SqlitePool) {
        let args = RemoveCollectionItemArgs {
            collection_item_id: CollectionItemId::default().to_string(),
            removed_date: "2025-01-01".to_string(),
        };

        let result = remove_collection_item_inner(&app_state(pool), args).await;

        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "{result:?}"
        );
    }

    // ── update_collection_item_inner ────────────────────────────────────

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_when_updating_an_empty_id(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: String::new(),
            update: CollectionItemUpdateArgs::Notes { notes: None },
        };
        let result = update_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    fn preorder_update(deposit_amount: i64) -> UpdateCollectionItemArgs {
        UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730"
                .to_string(),
            update: CollectionItemUpdateArgs::Preorder {
                deposit_amount,
                total_amount: 30000,
                currency: "CHF".to_string(),
                expected_date: NaiveDate::from_ymd_opt(2030, 5, 1),
            },
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_change_the_terms_of_a_preorder(pool: SqlitePool) {
        let state = app_state(pool);
        let item_id = parse_collection_item_id(preorder_update(0).collection_item_id)
            .expect("the id is valid");
        let mut unit_of_work = state.unit_of_work().await.expect("a unit of work");
        unit_of_work
            .collections_repository()
            .convert_to_preorder(&item_id, 2000, "EUR", 19900, "EUR", None)
            .await
            .expect("the item becomes a pre-order");
        unit_of_work.commit().await.expect("commit");

        update_collection_item_inner(&state, preorder_update(5000))
            .await
            .expect("the pre-order should change");
        let too_high = update_collection_item_inner(&state, preorder_update(30001)).await;

        assert!(
            matches!(too_high, Err(CommandError::BusinessRule { .. })),
            "{too_high:?}"
        );
        let collection = get_collection_inner(&state, Language::English)
            .await
            .expect("the collection should load");
        let Some(PurchaseInfo::PreOrdered(preorder)) = &collection.items[0].purchase_info else {
            panic!("the item should still be a pre-order");
        };
        assert_eq!(preorder.deposit, MonetaryAmount::new(5000, Currency::CHF));
        assert_eq!(
            preorder.total_price,
            MonetaryAmount::new(30000, Currency::CHF)
        );
        assert_eq!(preorder.expected_date, NaiveDate::from_ymd_opt(2030, 5, 1));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_not_give_the_terms_of_a_preorder_to_a_purchase(pool: SqlitePool) {
        let result = update_collection_item_inner(&app_state(pool), preorder_update(5000)).await;
        assert!(
            matches!(result, Err(CommandError::NotFound { .. })),
            "{result:?}"
        );
    }

    fn sale_update(sale: Option<SaleArgs>) -> UpdateCollectionItemArgs {
        UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730"
                .to_string(),
            update: CollectionItemUpdateArgs::Sale { sale },
        }
    }

    fn sale_on(sale_date: NaiveDate) -> SaleArgs {
        SaleArgs {
            sale_date,
            amount: 12345,
            currency: "CHF".to_string(),
            buyer_id: None,
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_correct_a_sale_and_undo_it(pool: SqlitePool) {
        let state = app_state(pool);
        let collection = || async {
            get_collection_inner(&state, Language::English)
                .await
                .expect("the collection should load")
        };
        let before = collection().await;
        let Some(PurchaseInfo::Purchased(purchase)) = before.items[0].purchase_info.clone() else {
            panic!("the item should start as a purchase");
        };
        sell_collection_item_inner(
            &state,
            SellCollectionItemArgs {
                item_id: before.items[0].id.to_string(),
                sale_date: "2026-01-02".to_string(),
                amount: 100,
                currency: "EUR".to_string(),
                buyer_id: None,
            },
        )
        .await
        .expect("the item should be sold");

        let sold_on = purchase.purchase_date + chrono::Days::new(1);
        update_collection_item_inner(&state, sale_update(Some(sale_on(sold_on))))
            .await
            .expect("the sale should change");
        let too_early = purchase.purchase_date - chrono::Days::new(1);
        let refused =
            update_collection_item_inner(&state, sale_update(Some(sale_on(too_early)))).await;

        assert!(
            matches!(refused, Err(CommandError::ValidationError { .. })),
            "{refused:?}"
        );
        let corrected = collection().await;
        let Some(PurchaseInfo::Sold(sale)) = &corrected.items[0].purchase_info else {
            panic!("the item should still be sold");
        };
        assert_eq!(sale.sale_date, sold_on);
        assert_eq!(sale.sale_price, MonetaryAmount::new(12345, Currency::CHF));
        assert_eq!(corrected.items[0].removed_date, Some(sold_on));

        update_collection_item_inner(&state, sale_update(None))
            .await
            .expect("the sale should be undone");

        let after = collection().await;
        let Some(PurchaseInfo::Purchased(restored)) = &after.items[0].purchase_info else {
            panic!("the item should be a purchase again");
        };
        assert_eq!(restored.price, purchase.price);
        assert_eq!(restored.purchase_date, purchase.purchase_date);
        assert_eq!(after.items[0].removed_date, None);
        assert_eq!(corrected.summary.locomotives_count, 0);
        assert_eq!(after.summary.locomotives_count, 1);
        assert_eq!(after.total_value, purchase.price);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_not_correct_a_sale_that_was_never_made(pool: SqlitePool) {
        let state = app_state(pool);
        let sale = sale_on(NaiveDate::from_ymd_opt(2026, 1, 2).expect("a valid date"));

        for sale in [Some(sale), None] {
            let result = update_collection_item_inner(&state, sale_update(sale)).await;
            assert!(
                matches!(result, Err(CommandError::NotFound { .. })),
                "{result:?}"
            );
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_seller_id(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:some-id".to_string(),
            update: CollectionItemUpdateArgs::Seller {
                seller_id: Some("not-a-valid-trn".to_string()),
            },
        };
        let result = update_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_return_a_validation_error_for_an_amount_without_currency(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730"
                .to_string(),
            update: CollectionItemUpdateArgs::Price {
                amount: Some(1000),
                currency: None,
            },
        };
        let result = update_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_return_a_validation_error_for_a_currency_without_amount(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730"
                .to_string(),
            update: CollectionItemUpdateArgs::Price {
                amount: None,
                currency: Some("EUR".to_string()),
            },
        };
        let result = update_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_persist_the_item_notes(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730"
                .to_string(),
            update: CollectionItemUpdateArgs::Notes {
                notes: Some("Updated notes from test".to_string()),
            },
        };

        let result = update_collection_item_inner(&state, args).await;
        assert!(result.is_ok(), "Expected success, got: {:?}", result);

        let notes: Option<String> =
            sqlx::query_scalar("SELECT notes FROM collection_items WHERE id = ?1")
                .bind("trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730")
                .fetch_one(&pool)
                .await
                .expect("notes should be queryable");

        assert_eq!(notes.as_deref(), Some("Updated notes from test"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_fail_to_update_the_purchase_date_of_a_missing_item(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:11111111-1111-1111-1111-111111111111"
                .to_string(),
            update: CollectionItemUpdateArgs::PurchaseDate {
                purchase_date: NaiveDate::from_ymd_opt(2025, 2, 1),
            },
        };

        let result = update_collection_item_inner(&state, args).await;
        assert!(
            result.is_err(),
            "Expected error for missing item, got success"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_fail_to_update_the_added_date_of_a_missing_item(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:22222222-2222-2222-2222-222222222222"
                .to_string(),
            update: CollectionItemUpdateArgs::AddedDate {
                added_date: NaiveDate::from_ymd_opt(2025, 2, 2),
            },
        };

        let result = update_collection_item_inner(&state, args).await;
        assert!(
            result.is_err(),
            "Expected error for missing item, got success"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_purchase_condition(
        pool: SqlitePool,
    ) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:33333333-3333-3333-3333-333333333333"
                .to_string(),
            update: CollectionItemUpdateArgs::PurchaseCondition {
                purchase_condition: Some("UNKNOWN".to_string()),
            },
        };

        let result = update_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_model_condition(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:44444444-4444-4444-4444-444444444444"
                .to_string(),
            update: CollectionItemUpdateArgs::ModelCondition {
                model_condition: Some("BROKEN".to_string()),
            },
        };

        let result = update_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_box_condition(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateCollectionItemArgs {
            collection_item_id: "trn:collection-item:55555555-5555-5555-5555-555555555555"
                .to_string(),
            update: CollectionItemUpdateArgs::BoxCondition {
                box_condition: Some("WORN".to_string()),
            },
        };

        let result = update_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    // ── add_collection_item_inner ────────────────────────────────────────

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_a_bad_currency(pool: SqlitePool) {
        let state = app_state(pool);
        let args = AddCollectionItemArgs {
            railway_model_id: "trn:railway-model:acme:60100".to_string(),
            price_amount: 1000,
            price_currency: "TOOSHORT".to_string(), // Must be exactly 3 chars — "TOO SHORT"
            seller_id: None,
            added_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            purchase_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            purchase_condition: None,
            model_condition: None,
            box_condition: None,
            notes: None,
        };
        let result = add_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_a_negative_price(pool: SqlitePool) {
        let state = app_state(pool);
        let args = AddCollectionItemArgs {
            railway_model_id: "trn:railway-model:acme:60100".to_string(),
            price_amount: -1,
            price_currency: "EUR".to_string(),
            seller_id: None,
            added_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            purchase_date: NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            purchase_condition: None,
            model_condition: None,
            box_condition: None,
            notes: None,
        };
        let result = add_collection_item_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    fn catalogue_model_args(product_code: &str) -> AddRailwayModelToCollectionArgs {
        serde_json::from_value(serde_json::json!({
            "railwayModel": {
                "manufacturerId": "trn:manufacturer:acme",
                "productCode": product_code,
                "description": { "it": "Modello del catalogo", "en": "Model from the catalogue" },
                "category": "TRAIN_SETS",
                "scale": "H0",
                "epoch": "IV",
                "powerMethod": "DC",
                "details": { "en": "Limited edition" },
                "deliveryDate": "2019/05",
                "availabilityStatus": "DISCONTINUED",
                "rollingStocks": [
                    {
                        "prototype": {
                            "kind": "described",
                            "railwayCompanyId": "trn:railway-company:fs",
                            "category": "ELECTRIC_MULTIPLE_UNIT",
                            "seriesCode": "ALe 601",
                            "language": "en"
                        },
                        "livery": { "kind": "described", "name": "TEE", "language": "en" },
                        "rollingStockType": "TRAILER_CAR",
                        "roadNumber": "ALe 601 001",
                        "depot": "Roma",
                        "isDummy": true,
                        "lengthOverBuffers": { "inches": null, "millimeters": 315 },
                        "control": "DCC_READY",
                        "dccInterface": "PLUX_22",
                        "technicalSpecifications": {
                            "minimum_radius": 360,
                            "coupling": {
                                "socket": null,
                                "close_couplers": "YES",
                                "digital_shunting": "NO"
                            },
                            "chassis": "METAL_DIE_CAST",
                            "interior_lights": "YES"
                        }
                    },
                    {
                        "prototype": {
                            "kind": "described",
                            "railwayCompanyId": "trn:railway-company:fs",
                            "category": "PASSENGER_CAR",
                            "seriesCode": "UIC-X",
                            "language": "en"
                        },
                        "serviceLevel": "FIRST_SECOND",
                        "technicalSpecifications": { "sprung_buffers": "NO" }
                    }
                ]
            },
            "priceAmount": 25000,
            "priceCurrency": "EUR",
            "addedDate": "2025-02-01",
            "purchaseDate": "2025-02-01"
        }))
        .expect("arguments should deserialize")
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_collection.sql",
            "../../../fixtures/test_seller.sql"
        )
    )]
    async fn it_should_find_the_copies_of_a_stored_model_that_are_still_owned(pool: SqlitePool) {
        let state = app_state(pool);
        let manufacturer_id = catalogue_model_args("CAT 1").railway_model.manufacturer_id;
        let find = async |code: &str| {
            find_stored_model_inner(&state, &manufacturer_id, code, Language::English)
                .await
                .expect("the search should work")
        };
        assert!(find("CAT 1").await.is_none());

        for _ in 0..3 {
            add_railway_model_to_collection_inner(&state, catalogue_model_args("CAT 1"))
                .await
                .expect("model should be added");
        }
        let mut preorder = catalogue_model_args("CAT 1");
        preorder.purchase_type = Some("PREORDER".to_string());
        preorder.deposit_amount = Some(0);
        preorder.deposit_currency = Some("EUR".to_string());
        preorder.preorder_total_amount = Some(1000);
        preorder.preorder_total_currency = Some("EUR".to_string());
        add_railway_model_to_collection_inner(&state, preorder)
            .await
            .expect("pre-order should be added");

        // Typed in another way, as when it is saved
        let stored = find(" cat 1 ").await.expect("the model is stored");
        assert_eq!(stored.model.product_code.to_string(), "CAT 1");
        assert_eq!(stored.copies.len(), 4);
        assert_eq!(
            stored.copies.iter().filter(|copy| copy.is_preorder).count(),
            1
        );

        let owned: Vec<_> = stored
            .copies
            .iter()
            .filter(|copy| !copy.is_preorder)
            .collect();
        let sold = SellCollectionItemArgs {
            item_id: owned[0].collection_item_id.to_string(),
            sale_date: "2025-12-26".to_string(),
            amount: 5000,
            currency: "EUR".to_string(),
            buyer_id: None,
        };
        sell_collection_item_inner(&state, sold)
            .await
            .expect("the item should be sold");
        let removed = RemoveCollectionItemArgs {
            collection_item_id: owned[1].collection_item_id.to_string(),
            removed_date: "2025-12-26".to_string(),
        };
        remove_collection_item_inner(&state, removed)
            .await
            .expect("the item should be removed");

        let left = find("CAT 1").await.expect("the model is stored").copies;
        assert_eq!(left.len(), 2);
        assert!(
            left.iter()
                .any(|copy| copy.collection_item_id == owned[2].collection_item_id)
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_collection.sql",
            "../../../fixtures/test_seller.sql"
        )
    )]
    async fn it_should_save_the_catalogue_details_of_an_added_model(pool: SqlitePool) {
        let state = app_state(pool.clone());

        let result = add_railway_model_to_collection_inner(&state, catalogue_model_args("CAT-1"))
            .await
            .expect("model should be added");
        assert!(!result.model_already_existed);

        let model: (String, String, String) = sqlx::query_as(
            "SELECT m.delivery_date, m.availability_status, t.details
             FROM railway_models m JOIN railway_model_translations t ON t.railway_model_id = m.id
             WHERE m.product_code = 'CAT-1' AND t.language_code = 'en'",
        )
        .fetch_one(&pool)
        .await
        .expect("model should be queryable");
        assert_eq!(
            model,
            (
                "2019/05".to_string(),
                "DISCONTINUED".to_string(),
                "Limited edition".to_string()
            )
        );

        let unit = sqlx::query(
            "SELECT rs.*, d.livery, d.service_level FROM rolling_stocks rs
             JOIN railway_models m ON m.id = rs.railway_model_id
             JOIN rolling_stock_details d
               ON d.rolling_stock_id = rs.id AND d.language_code = 'en'
             WHERE m.product_code = 'CAT-1' AND d.series_code = 'ALe 601'",
        )
        .fetch_one(&pool)
        .await
        .expect("rolling stock should be queryable");
        for (column, expected) in [
            ("livery", "TEE"),
            ("depot", "Roma"),
            ("control", "DCC_READY"),
            ("dcc_interface", "PLUX_22"),
            ("technical_coupling_close_couplers", "YES"),
            ("technical_chassis", "METAL_DIE_CAST"),
            ("technical_interior_lights", "YES"),
        ] {
            assert_eq!(unit.get::<String, _>(column), expected, "{column}");
        }
        assert_eq!(
            unit.get::<Option<String>, _>("technical_coupling_socket"),
            None
        );
        assert_eq!(unit.get::<f64, _>("length_millimeters"), 315.0);
        assert_eq!(unit.get::<f64, _>("technical_minimum_radius_mm"), 360.0);
        assert!(unit.get::<bool, _>("is_dummy"));

        let car = sqlx::query(
            "SELECT rs.*, d.livery, d.service_level FROM rolling_stocks rs
             JOIN railway_models m ON m.id = rs.railway_model_id
             JOIN rolling_stock_details d
               ON d.rolling_stock_id = rs.id AND d.language_code = 'en'
             WHERE m.product_code = 'CAT-1' AND d.series_code = 'UIC-X'",
        )
        .fetch_one(&pool)
        .await
        .expect("rolling stock should be queryable");
        assert_eq!(car.get::<String, _>("service_level"), "FIRST_SECOND");
        assert_eq!(car.get::<String, _>("technical_sprung_buffers"), "NO");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_collection.sql",
            "../../../fixtures/test_seller.sql"
        )
    )]
    async fn it_should_fill_in_only_what_an_existing_model_is_missing(pool: SqlitePool) {
        async fn stored_model(pool: &SqlitePool) -> (String, Vec<String>, i64) {
            const ID: &str = "trn:railway-model:acme:60100";
            let model = sqlx::query_scalar(
                "SELECT json_array(scale, epoch, category, power_method, delivery_date,
                                   availability_status, total_length_mm)
                 FROM railway_models WHERE id = ?1",
            )
            .bind(ID)
            .fetch_one(pool)
            .await
            .expect("model should be queryable");
            let texts = sqlx::query_scalar(
                "SELECT json_array(language_code, description, details)
                 FROM railway_model_translations WHERE railway_model_id = ?1
                 ORDER BY language_code",
            )
            .bind(ID)
            .fetch_all(pool)
            .await
            .expect("texts should be queryable");
            let rolling_stocks = sqlx::query_scalar(
                "SELECT COUNT(*) FROM rolling_stocks WHERE railway_model_id = ?1",
            )
            .bind(ID)
            .fetch_one(pool)
            .await
            .expect("rolling stocks should be queryable");
            (model, texts, rolling_stocks)
        }
        async fn copies(pool: &SqlitePool) -> i64 {
            sqlx::query_scalar(
                "SELECT COUNT(*) FROM collection_items
                 WHERE railway_model_id = 'trn:railway-model:acme:60100'",
            )
            .fetch_one(pool)
            .await
            .expect("items should be queryable")
        }

        let state = app_state(pool.clone());
        let owned = copies(&pool).await;
        let mut args = catalogue_model_args("60100");
        args.railway_model.scale = "N".to_string();
        args.railway_model.epoch = "VI".to_string();
        args.railway_model.power_method = "AC".to_string();

        let result = add_railway_model_to_collection_inner(&state, args)
            .await
            .expect("model should be added");

        assert!(result.model_already_existed);
        assert_eq!(
            result.filled_details,
            vec![
                RailwayModelDetail::Description,
                RailwayModelDetail::Details,
                RailwayModelDetail::DeliveryDate,
            ]
        );
        // Only the delivery date, the Italian description and the English details are new
        let model = r#"["H0","IV","LOCOMOTIVES","DC","2019/05","AVAILABLE",null]"#;
        let texts = [
            r#"["en","Locomotiva elettrica E.444.005 Tartaruga","Limited edition"]"#,
            r#"["it","Modello del catalogo",null]"#,
        ];
        let expected = (model.to_string(), texts.map(str::to_string).to_vec(), 1);
        assert_eq!(stored_model(&pool).await, expected);
        assert_eq!(copies(&pool).await, owned + 1);

        let again = add_railway_model_to_collection_inner(&state, catalogue_model_args("60100"))
            .await
            .expect("model should be added");
        assert_eq!(again.filled_details, vec![]);
        assert_eq!(stored_model(&pool).await, expected);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_collection.sql",
            "../../../fixtures/test_seller.sql"
        )
    )]
    async fn it_should_insert_an_item_when_adding_a_model(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let args = AddRailwayModelToCollectionArgs {
            railway_model: SimplifiedRailwayModelArgs {
                manufacturer_id: "trn:manufacturer:acme".to_string(),
                product_code: "NEW-100".to_string(),
                description: LocalizedText::in_language(
                    Language::Italian,
                    "New model from handler test",
                ),
                category: "LOCOMOTIVES".to_string(),
                scale: "H0".to_string(),
                epoch: "IV".to_string(),
                power_method: "DC".to_string(),
                rolling_stocks: vec![RollingStockInput {
                    road_number: Some("E.999.001".to_string()),
                    rolling_stock_type: Some("ELECTRIC_LOCOMOTIVE".to_string()),
                    ..RollingStockInput::for_test(RollingStockCategory::Locomotive, "E.999")
                }],
                details: LocalizedText::default(),
                delivery_date: None,
                availability_status: None,
            },
            price_amount: 25000,
            price_currency: "EUR".to_string(),
            seller_id: Some("trn:seller:model-train-shop".to_string()),
            added_date: NaiveDate::from_ymd_opt(2025, 2, 1).expect("valid date"),
            purchase_date: NaiveDate::from_ymd_opt(2025, 2, 1).expect("valid date"),
            purchase_condition: Some("NEW".to_string()),
            model_condition: Some("MINT".to_string()),
            box_condition: Some("ORIGINAL_MINT".to_string()),
            notes: Some("Created from add_railway_model_to_collection_inner test".to_string()),
            purchase_type: None,
            deposit_amount: None,
            deposit_currency: None,
            preorder_total_amount: None,
            preorder_total_currency: None,
            expected_date: None,
        };

        let result = add_railway_model_to_collection_inner(&state, args).await;
        assert!(result.is_ok(), "Expected success, got: {:?}", result);

        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(1) FROM collection_items WHERE added_date = ?1")
                .bind("2025-02-01")
                .fetch_one(&pool)
                .await
                .expect("collection_items should be queryable");

        assert!(count >= 1, "expected at least one inserted collection item");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures(
            "../../../fixtures/test_collection.sql",
            "../../../fixtures/test_seller.sql"
        )
    )]
    async fn it_should_update_the_purchase_type_of_a_preorder(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let args = AddRailwayModelToCollectionArgs {
            railway_model: SimplifiedRailwayModelArgs {
                manufacturer_id: "trn:manufacturer:acme".to_string(),
                product_code: "NEW-101".to_string(),
                description: LocalizedText::in_language(
                    Language::Italian,
                    "Preorder model from handler test",
                ),
                category: "LOCOMOTIVES".to_string(),
                scale: "H0".to_string(),
                epoch: "IV".to_string(),
                power_method: "DC".to_string(),
                rolling_stocks: vec![RollingStockInput {
                    road_number: Some("E.998.001".to_string()),
                    rolling_stock_type: Some("ELECTRIC_LOCOMOTIVE".to_string()),
                    ..RollingStockInput::for_test(RollingStockCategory::Locomotive, "E.998")
                }],
                details: LocalizedText::default(),
                delivery_date: None,
                availability_status: None,
            },
            price_amount: 1000,
            price_currency: "EUR".to_string(),
            seller_id: Some("trn:seller:model-train-shop".to_string()),
            added_date: NaiveDate::from_ymd_opt(2025, 3, 1).expect("valid date"),
            purchase_date: NaiveDate::from_ymd_opt(2025, 3, 1).expect("valid date"),
            purchase_condition: Some("NEW".to_string()),
            model_condition: Some("MINT".to_string()),
            box_condition: Some("ORIGINAL_MINT".to_string()),
            notes: Some("Preorder test".to_string()),
            purchase_type: Some("PREORDER".to_string()),
            deposit_amount: Some(200),
            deposit_currency: Some("EUR".to_string()),
            preorder_total_amount: Some(1000),
            preorder_total_currency: Some("EUR".to_string()),
            expected_date: Some(NaiveDate::from_ymd_opt(2026, 1, 1).expect("valid date")),
        };

        let result = add_railway_model_to_collection_inner(&state, args).await;
        assert!(result.is_ok(), "Expected success, got: {:?}", result);

        let purchase_type: Option<String> = sqlx::query_scalar(
            "SELECT purchase_type FROM purchase_infos ORDER BY ROWID DESC LIMIT 1",
        )
        .fetch_one(&pool)
        .await
        .expect("purchase_infos should be queryable");

        assert_eq!(purchase_type.as_deref(), Some("PREORDER"));
    }

    // ── purchases without a price ──────────────────────────────────────

    /// Type, amount and currency of the purchase added last.
    async fn last_purchase(pool: &SqlitePool) -> (String, Option<i64>, Option<String>) {
        sqlx::query_as(
            "SELECT purchase_type, purchased_price_amount, purchased_price_currency \
             FROM purchase_infos ORDER BY ROWID DESC LIMIT 1",
        )
        .fetch_one(pool)
        .await
        .expect("purchase_infos should be queryable")
    }

    fn args_without_price() -> AddRailwayModelToCollectionArgs {
        let date = NaiveDate::from_ymd_opt(2025, 2, 1).expect("valid date");
        AddRailwayModelToCollectionArgs {
            railway_model: SimplifiedRailwayModelArgs {
                manufacturer_id: "trn:manufacturer:acme".to_string(),
                product_code: "NEW-102".to_string(),
                description: LocalizedText::in_language(Language::Italian, "Model without a price"),
                category: "LOCOMOTIVES".to_string(),
                scale: "H0".to_string(),
                epoch: "IV".to_string(),
                power_method: "DC".to_string(),
                rolling_stocks: vec![],
                details: LocalizedText::default(),
                delivery_date: None,
                availability_status: None,
            },
            price_amount: 0,
            price_currency: "EUR".to_string(),
            seller_id: None,
            added_date: date,
            purchase_date: date,
            purchase_condition: None,
            model_condition: None,
            box_condition: None,
            notes: None,
            purchase_type: None,
            deposit_amount: None,
            deposit_currency: None,
            preorder_total_amount: None,
            preorder_total_currency: None,
            expected_date: None,
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_add_a_model_without_a_price(pool: SqlitePool) {
        let state = app_state(pool.clone());

        add_railway_model_to_collection_inner(&state, args_without_price())
            .await
            .expect("a price is not required");

        assert_eq!(
            last_purchase(&pool).await,
            ("PURCHASED".to_string(), None, None)
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_receive_a_preorder_without_a_price(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let args = AddRailwayModelToCollectionArgs {
            purchase_type: Some("PREORDER".to_string()),
            ..args_without_price()
        };
        add_railway_model_to_collection_inner(&state, args)
            .await
            .expect("a price is not required");
        let item_id: String =
            sqlx::query_scalar("SELECT id FROM collection_items ORDER BY ROWID DESC LIMIT 1")
                .fetch_one(&pool)
                .await
                .expect("collection_items should be queryable");

        receive_preorder_inner(
            &state,
            ReceivePreorderArgs {
                item_id,
                received_date: "2025-03-01".to_string(),
            },
        )
        .await
        .expect("a price is not required");

        assert_eq!(
            last_purchase(&pool).await,
            ("PURCHASED".to_string(), None, None)
        );
    }

    fn preorder_args(deposit: i64, total: i64) -> AddRailwayModelToCollectionArgs {
        AddRailwayModelToCollectionArgs {
            purchase_type: Some("PREORDER".to_string()),
            deposit_amount: Some(deposit),
            preorder_total_amount: Some(total),
            ..args_without_price()
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_only_accept_the_expected_date_in_the_future(pool: SqlitePool) {
        let state = app_state(pool);
        let future = NaiveDate::from_ymd_opt(2099, 12, 31).expect("valid date");

        for args in [args_without_price(), preorder_args(1000, 5000)] {
            let args = AddRailwayModelToCollectionArgs {
                purchase_date: future,
                ..args
            };
            let result = add_railway_model_to_collection_inner(&state, args).await;
            assert!(matches!(result, Err(CommandError::ValidationError { .. })));
        }

        let args = AddRailwayModelToCollectionArgs {
            expected_date: Some(future),
            ..preorder_args(1000, 5000)
        };
        add_railway_model_to_collection_inner(&state, args)
            .await
            .expect("a pre-order arrives in the future");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_refuse_a_deposit_higher_than_the_total(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let count = || async {
            sqlx::query_scalar::<_, i64>(
                "SELECT (SELECT COUNT(*) FROM collection_items) \
                 + (SELECT COUNT(*) FROM railway_models)",
            )
            .fetch_one(&pool)
            .await
            .expect("the tables should be queryable")
        };
        let before = count().await;

        let result = add_railway_model_to_collection_inner(&state, preorder_args(400, 150)).await;

        assert!(
            matches!(result, Err(CommandError::BusinessRule { .. })),
            "Expected BusinessRule, got: {result:?}"
        );
        assert_eq!(count().await, before);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_load_and_receive_a_stored_preorder_with_a_higher_deposit(pool: SqlitePool) {
        let state = app_state(pool.clone());
        add_railway_model_to_collection_inner(&state, preorder_args(150, 150))
            .await
            .expect("a deposit equal to the total is valid");
        sqlx::query(
            "UPDATE purchase_infos SET deposit_amount = 400 WHERE purchase_type = 'PREORDER'",
        )
        .execute(&pool)
        .await
        .expect("store a deposit higher than the total");

        let collection = get_collection_inner(&state, Language::English)
            .await
            .expect("the collection should load");
        let (item_id, preorder) = collection
            .items
            .iter()
            .find_map(|item| match &item.purchase_info {
                Some(PurchaseInfo::PreOrdered(preorder)) => Some((item.id.to_string(), preorder)),
                _ => None,
            })
            .expect("the pre-order should be in the collection");
        assert_eq!(
            (preorder.deposit.amount, preorder.total_price.amount),
            (400, 150)
        );

        receive_preorder_inner(
            &state,
            ReceivePreorderArgs {
                item_id,
                received_date: "2025-03-01".to_string(),
            },
        )
        .await
        .expect("the pre-order should be received");
        assert_eq!(
            last_purchase(&pool).await,
            ("PURCHASED".to_string(), Some(150), Some("EUR".to_string()))
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_clear_a_price_set_to_zero(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let args = AddRailwayModelToCollectionArgs {
            price_amount: 5000,
            ..args_without_price()
        };
        add_railway_model_to_collection_inner(&state, args)
            .await
            .expect("the model should be added");
        let collection_item_id: String =
            sqlx::query_scalar("SELECT id FROM collection_items ORDER BY ROWID DESC LIMIT 1")
                .fetch_one(&pool)
                .await
                .expect("collection_items should be queryable");

        update_collection_item_inner(
            &state,
            UpdateCollectionItemArgs {
                collection_item_id,
                update: CollectionItemUpdateArgs::Price {
                    amount: Some(0),
                    currency: Some("EUR".to_string()),
                },
            },
        )
        .await
        .expect("a price is not required");

        assert_eq!(
            last_purchase(&pool).await,
            ("PURCHASED".to_string(), None, None)
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_model_id(pool: SqlitePool) {
        let state = app_state(pool);

        let result = get_collection_item_details_inner(
            &state,
            "not-a-railway-model-id".to_string(),
            None,
            Language::English,
        )
        .await;

        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_pass_valid_sell_args_to_the_domain_layer(pool: SqlitePool) {
        let state = app_state(pool);
        let args = SellCollectionItemArgs {
            item_id: "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730".to_string(),
            sale_date: "2025-12-26".to_string(),
            amount: 5000,
            currency: "EUR".to_string(),
            buyer_id: None,
        };

        let result = sell_collection_item_inner(&state, args).await;
        assert!(
            !matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected non-validation result, got: {:?}",
            result
        );
    }

    const ITEM_ID: &str = "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730";

    async fn stored_dates(pool: &SqlitePool) -> (String, Option<String>) {
        sqlx::query_as(
            "SELECT purchase_date, sale_date FROM purchase_infos WHERE collection_item_id = ?1",
        )
        .bind(ITEM_ID)
        .fetch_one(pool)
        .await
        .expect("purchase_infos should be queryable")
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_refuse_a_sale_before_the_purchase(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let args = SellCollectionItemArgs {
            item_id: ITEM_ID.to_string(),
            sale_date: "2025-12-25".to_string(),
            amount: 5500,
            currency: "EUR".to_string(),
            buyer_id: None,
        };

        let result = sell_collection_item_inner(&state, args).await;

        assert!(
            matches!(&result, Err(CommandError::ValidationError { fields, .. })
                if fields.contains_key("sale_date")),
            "got: {result:?}"
        );
        assert_eq!(stored_dates(&pool).await, ("2025-12-26".to_string(), None));
    }

    /// A sale stored before the order was checked can still be read and corrected.
    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_correct_a_stored_sale_before_the_purchase(pool: SqlitePool) {
        sqlx::query(
            "UPDATE purchase_infos SET purchase_type = 'SOLD', sale_date = '2025-11-10', \
             sale_price_amount = 5500, sale_price_currency = 'EUR' WHERE collection_item_id = ?1",
        )
        .bind(ITEM_ID)
        .execute(&pool)
        .await
        .expect("store a sale before the purchase");
        sqlx::query("UPDATE collection_items SET removed_date = '2025-11-10' WHERE id = ?1")
            .bind(ITEM_ID)
            .execute(&pool)
            .await
            .expect("remove the sold item");
        let state = app_state(pool.clone());
        let bought_on = |day| UpdateCollectionItemArgs {
            collection_item_id: ITEM_ID.to_string(),
            update: CollectionItemUpdateArgs::PurchaseDate {
                purchase_date: NaiveDate::from_ymd_opt(2025, 11, day),
            },
        };

        let view = state
            .unit_of_work()
            .await
            .expect("unit of work")
            .collections_repository()
            .find_view(Language::English)
            .await
            .expect("the sale should be readable");
        assert_eq!(view.items.len(), 1);

        let refused = update_collection_item_inner(&state, bought_on(11)).await;
        assert!(
            matches!(&refused, Err(CommandError::ValidationError { fields, .. })
                if fields.contains_key("purchase_date")),
            "got: {refused:?}"
        );
        assert_eq!(stored_dates(&pool).await.0, "2025-12-26");

        update_collection_item_inner(&state, bought_on(10))
            .await
            .expect("the day of the sale is accepted");
        assert_eq!(
            stored_dates(&pool).await,
            ("2025-11-10".to_string(), Some("2025-11-10".to_string()))
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_collection.sql")
    )]
    async fn it_should_pass_valid_preorder_args_to_the_domain_layer(pool: SqlitePool) {
        let state = app_state(pool);
        let args = ReceivePreorderArgs {
            item_id: "trn:collection-item:d20a1a95-1ae4-4970-9e87-b4c84676e730".to_string(),
            received_date: "2025-06-01".to_string(),
        };

        let result = receive_preorder_inner(&state, args).await;
        assert!(
            !matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected non-validation result, got: {:?}",
            result
        );
    }
}
