use crate::core::domain::{IdProvider, Language};
use crate::core::infrastructure::error::CommandError;
use crate::core::infrastructure::runtime_id_provider::RuntimeIdProvider;
use crate::dcc_management::application::change_dcc_address::ChangeDccAddressInput;
use crate::dcc_management::application::change_decoder::ChangeDecoderInput;
use crate::dcc_management::application::new_digital_rolling_stock::NewDigitalRollingStockInput;
use crate::dcc_management::application::remove_decoder::RemoveDecoderInput;
use crate::dcc_management::application::{
    AddDecoderPurchaseUseCase, ChangeDccAddressUseCase, ChangeDecoderUseCase,
    CheckDuplicateAddressResult, CheckDuplicateAddressUseCase, DecoderPurchaseView,
    DecoderStockView, DeleteDecoderPurchaseUseCase, DigitalRollingStockView, DigitalSummary,
    GetDecoderInventoryQuery, GetDecoderPurchasesQuery, GetDecodersUseCase,
    GetDigitalRollingStocksUseCase, GetDigitalSummaryUseCase, GetInstallableRollingStocksUseCase,
    InstallableRollingStockView, NewDigitalRollingStockUseCase, RemoveDecoderUseCase,
    UpdateDecoderPurchaseUseCase,
};
use crate::dcc_management::domain::{DccAddress, DecoderPurchaseId, DigitalRollingStockId};
use crate::dcc_management::interface::command_args::{
    ChangeDccAddressArgs, ChangeDecoderArgs, CheckDccAddressDuplicateArgs, Decoder as DecoderDto,
    DecoderPurchaseArgs, NewDigitalRollingStockArgs, RemoveDecoderArgs,
    ResponseNewDigitalRollingStock,
};
use crate::purchases::application::ValuePurchase;
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::state::AppState;
use garde::Validate;
use tracing::info;
use uuid::Uuid;

/// An ID provider for digital rolling stocks.
struct DigitalRollingStockIdProvider;

impl IdProvider<DigitalRollingStockId> for DigitalRollingStockIdProvider {
    fn next_id(&self) -> DigitalRollingStockId {
        DigitalRollingStockId::from_uuid(Uuid::new_v4())
    }
}

pub async fn new_digital_rolling_stock_inner(
    state: &AppState,
    args: NewDigitalRollingStockArgs,
) -> Result<ResponseNewDigitalRollingStock, CommandError> {
    let domain_cmd = NewDigitalRollingStockInput::try_from(args).map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    let id_provider = DigitalRollingStockIdProvider;
    let id =
        NewDigitalRollingStockUseCase::execute(&mut unit_of_work, id_provider, domain_cmd).await?;
    unit_of_work.commit().await?;
    Ok(ResponseNewDigitalRollingStock { id })
}

pub async fn change_dcc_address_inner(
    state: &AppState,
    args: ChangeDccAddressArgs,
) -> Result<(), CommandError> {
    let domain_cmd = ChangeDccAddressInput::try_from(args).map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    ChangeDccAddressUseCase::execute(&mut unit_of_work, domain_cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn change_decoder_inner(
    state: &AppState,
    args: ChangeDecoderArgs,
) -> Result<(), CommandError> {
    let domain_cmd = ChangeDecoderInput::try_from(args).map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    ChangeDecoderUseCase::execute(&mut unit_of_work, domain_cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn remove_decoder_inner(
    state: &AppState,
    args: RemoveDecoderArgs,
) -> Result<(), CommandError> {
    let domain_cmd = RemoveDecoderInput::try_from(args).map_err(CommandError::from)?;
    let mut unit_of_work = state.unit_of_work().await?;
    RemoveDecoderUseCase::execute(&mut unit_of_work, domain_cmd).await?;
    unit_of_work.commit().await?;
    Ok(())
}

pub async fn get_digital_rolling_stocks_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<DigitalRollingStockView>, CommandError> {
    let mut session = state.read_session().await?;
    let list = GetDigitalRollingStocksUseCase::execute(&mut session, lang).await?;
    Ok(list)
}

pub async fn get_digital_summary_inner(state: &AppState) -> Result<DigitalSummary, CommandError> {
    let mut session = state.read_session().await?;
    let summary = GetDigitalSummaryUseCase::execute(&mut session).await?;
    Ok(summary)
}

pub async fn get_decoders_inner(state: &AppState) -> Result<Vec<DecoderDto>, CommandError> {
    let mut session = state.read_session().await?;
    let decoders = GetDecodersUseCase::execute(&mut session).await?;
    Ok(decoders.into_iter().map(DecoderDto::from).collect())
}

pub async fn check_dcc_address_duplicate_inner(
    state: &AppState,
    args: CheckDccAddressDuplicateArgs,
) -> Result<CheckDuplicateAddressResult, CommandError> {
    let dcc_address = DccAddress::new(args.dcc_address).map_err(CommandError::from)?;
    let exclude_id = if let Some(id_str) = args.exclude_id {
        let id = DigitalRollingStockId::try_from(id_str.as_str())
            .map_err(|e| CommandError::unknown(e.to_string()))?;
        Some(id)
    } else {
        None
    };
    let mut session = state.read_session().await?;
    let result =
        CheckDuplicateAddressUseCase::execute(&mut session, dcc_address, exclude_id).await?;
    Ok(result)
}

pub async fn get_installable_rolling_stocks_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<InstallableRollingStockView>, CommandError> {
    let mut session = state.read_session().await?;
    let list = GetInstallableRollingStocksUseCase::execute(&mut session, lang).await?;
    Ok(list)
}

/// A command handler to create a new digital rolling stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn new_digital_rolling_stock(
    state: tauri::State<'_, AppState>,
    args: NewDigitalRollingStockArgs,
) -> Result<ResponseNewDigitalRollingStock, CommandError> {
    info!("Creating digital rolling stock: {:?}", args);
    new_digital_rolling_stock_inner(&state, args).await
}

/// A command handler to change the DCC address of a digital rolling stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn change_dcc_address(
    state: tauri::State<'_, AppState>,
    args: ChangeDccAddressArgs,
) -> Result<(), CommandError> {
    info!("Change DCC address: {:?}", args);
    change_dcc_address_inner(&state, args).await
}

/// A command handler to change the decoder of a digital rolling stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn change_decoder(
    state: tauri::State<'_, AppState>,
    args: ChangeDecoderArgs,
) -> Result<(), CommandError> {
    info!("Change decoder: {:?}", args);
    change_decoder_inner(&state, args).await
}

/// A command handler to remove the decoder of a digital rolling stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn remove_decoder(
    state: tauri::State<'_, AppState>,
    args: RemoveDecoderArgs,
) -> Result<(), CommandError> {
    info!("Remove decoder: {:?}", args);
    remove_decoder_inner(&state, args).await
}

/// A command handler to retrieve all digital rolling stocks.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_digital_rolling_stocks(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<DigitalRollingStockView>, CommandError> {
    info!("Getting digital rolling stocks");
    get_digital_rolling_stocks_inner(&state, lang).await
}

/// A command handler to get the digital rolling stock summary.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_digital_summary(
    state: tauri::State<'_, AppState>,
) -> Result<DigitalSummary, CommandError> {
    info!("Getting digital summary");
    get_digital_summary_inner(&state).await
}

/// A command handler to get all available decoders.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_decoders(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<DecoderDto>, CommandError> {
    info!("Getting decoders");
    get_decoders_inner(&state).await
}

/// A command handler to check if a DCC address is a duplicate.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn check_dcc_address_duplicate(
    state: tauri::State<'_, AppState>,
    args: CheckDccAddressDuplicateArgs,
) -> Result<CheckDuplicateAddressResult, CommandError> {
    info!("Checking DCC address duplicate: {:?}", args);
    check_dcc_address_duplicate_inner(&state, args).await
}

/// A command handler to get all installable rolling stocks.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_installable_rolling_stocks(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<InstallableRollingStockView>, CommandError> {
    info!("Getting installable rolling stocks");
    get_installable_rolling_stocks_inner(&state, lang).await
}

pub async fn add_decoder_purchase_inner(
    state: &AppState,
    args: DecoderPurchaseArgs,
) -> Result<DecoderPurchaseId, CommandError> {
    args.validate()?;
    let quote = state
        .pricing()
        .quote([args.unit_price.currency], args.purchase_date)
        .await?;
    let mut unit_of_work = state.unit_of_work().await?;
    let result = AddDecoderPurchaseUseCase::execute(
        &mut unit_of_work,
        RuntimeIdProvider::new(),
        args.into(),
    )
    .await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::Decoder,
        result.as_ref(),
        &quote,
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Record a purchase of decoders, adding its units to the stock, and return its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_decoder_purchase(
    state: tauri::State<'_, AppState>,
    args: DecoderPurchaseArgs,
) -> Result<DecoderPurchaseId, CommandError> {
    info!("add_decoder_purchase");
    add_decoder_purchase_inner(&state, args).await
}

pub async fn update_decoder_purchase_inner(
    state: &AppState,
    purchase_id: DecoderPurchaseId,
    args: DecoderPurchaseArgs,
) -> Result<(), CommandError> {
    args.validate()?;
    let current = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find(PurchaseKind::Decoder, purchase_id.as_ref())
        .await?;
    let quote = state
        .pricing()
        .quote_change(
            current.as_ref(),
            args.unit_price.currency,
            args.purchase_date,
        )
        .await?;
    let mut unit_of_work = state.unit_of_work().await?;
    UpdateDecoderPurchaseUseCase::execute(&mut unit_of_work, purchase_id.clone(), args.into())
        .await?;
    ValuePurchase::execute(
        &mut unit_of_work,
        PurchaseKind::Decoder,
        purchase_id.as_ref(),
        &quote,
    )
    .await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Correct a purchase of decoders.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_decoder_purchase(
    state: tauri::State<'_, AppState>,
    purchase_id: DecoderPurchaseId,
    args: DecoderPurchaseArgs,
) -> Result<(), CommandError> {
    info!("update_decoder_purchase");
    update_decoder_purchase_inner(&state, purchase_id, args).await
}

pub async fn delete_decoder_purchase_inner(
    state: &AppState,
    purchase_id: DecoderPurchaseId,
) -> Result<(), CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    DeleteDecoderPurchaseUseCase::execute(&mut unit_of_work, &purchase_id).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Delete a purchase of decoders and take its units out of the stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_decoder_purchase(
    state: tauri::State<'_, AppState>,
    purchase_id: DecoderPurchaseId,
) -> Result<(), CommandError> {
    info!("delete_decoder_purchase");
    delete_decoder_purchase_inner(&state, purchase_id).await
}

pub async fn get_decoder_inventory_inner(
    state: &AppState,
) -> Result<Vec<DecoderStockView>, CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    let result = GetDecoderInventoryQuery::execute(&mut unit_of_work).await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Get the stock of the decoders that were bought.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_decoder_inventory(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<DecoderStockView>, CommandError> {
    info!("get_decoder_inventory");
    get_decoder_inventory_inner(&state).await
}

pub async fn get_decoder_purchases_inner(
    state: &AppState,
) -> Result<Vec<DecoderPurchaseView>, CommandError> {
    let mut unit_of_work = state.unit_of_work().await?;
    let result = GetDecoderPurchasesQuery::execute(&mut unit_of_work).await?;
    unit_of_work.commit().await?;
    Ok(result)
}

/// Get all the purchases of decoders, most recent first.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_decoder_purchases(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<DecoderPurchaseView>, CommandError> {
    info!("get_decoder_purchases");
    get_decoder_purchases_inner(&state).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::{MockAppUow, OneShotFactory};
    use crate::collecting::domain::OwnedRollingStockId;
    use crate::dcc_management::application::testing::stock_of;
    use crate::dcc_management::domain::MockDigitalRollingStockRepository;
    use crate::dcc_management::domain::{DecoderId, DigitalRollingStock};
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;
    use std::sync::Arc;
    use uuid::Uuid;

    /// Helper: build an `AppState` backed by an in-memory pool (not used for
    /// UoW) with the given pre-configured mock unit of work.
    async fn state_with_uow(uow: MockAppUow) -> AppState {
        let pool = SqlitePool::connect(":memory:")
            .await
            .expect("in-memory pool");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .expect("enable foreign keys");
        AppState::new_with_factory(pool, Arc::new(OneShotFactory::new(uow)))
    }

    #[tokio::test]
    async fn it_should_return_an_empty_decoder_list() {
        let mut repo = MockDigitalRollingStockRepository::new();
        repo.expect_find_all_decoders()
            .times(1)
            .returning(|| Ok(vec![]));

        let uow = MockAppUow::new().with_dcc_management(repo);
        let state = state_with_uow(uow).await;

        let result = get_decoders_inner(&state).await.expect("should succeed");
        assert!(result.is_empty());
    }

    #[tokio::test]
    async fn it_should_propagate_a_repository_error() {
        let mut repo = MockDigitalRollingStockRepository::new();
        repo.expect_find_all_decoders().times(1).returning(|| {
            Err(
                crate::core::domain::domain_error::DomainError::infrastructure(
                    "db down".to_string(),
                ),
            )
        });

        let uow = MockAppUow::new().with_dcc_management(repo);
        let state = state_with_uow(uow).await;

        let result = get_decoders_inner(&state).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn it_should_return_the_created_id() {
        let mut repo = MockDigitalRollingStockRepository::new();
        repo.expect_check_address_exists()
            .times(1)
            .returning(|_, _| {
                Ok(CheckDuplicateAddressResult {
                    is_duplicate: false,
                    existing_rolling_stock_id: None,
                })
            });
        repo.expect_save().times(1).returning(|_| Ok(()));

        let uow = MockAppUow::new()
            .with_dcc_management(repo)
            .with_decoder_stock(stock_of(1));
        let state = state_with_uow(uow).await;

        let owned_uuid = Uuid::new_v4();
        let args = NewDigitalRollingStockArgs {
            owned_rolling_stock_id: format!("trn:owned-rolling-stock:{owned_uuid}"),
            dcc_address: 123,
            decoder_id: "trn:decoder:acme:d-100".to_string(),
        };

        let result = new_digital_rolling_stock_inner(&state, args)
            .await
            .expect("create digital rolling stock should succeed");

        assert_eq!(
            result.id.to_string(),
            format!("trn:owned-rolling-stock:{owned_uuid}")
        );
    }

    #[tokio::test]
    async fn it_should_change_the_dcc_address_of_an_existing_rolling_stock() {
        let id = DigitalRollingStockId::from_uuid(Uuid::new_v4());
        let existing = DigitalRollingStock::reconstitute(
            id.clone(),
            OwnedRollingStockId::from(Uuid::new_v4()),
            DccAddress::new(10).expect("valid dcc address"),
            DecoderId::try_from("trn:decoder:acme:d-100").expect("valid decoder id"),
        );

        let expected_id = id.clone();
        let expected_new_addr = DccAddress::new(500).expect("valid dcc address");

        let mut repo = MockDigitalRollingStockRepository::new();
        repo.expect_check_address_exists()
            .times(1)
            .returning(|_, _| {
                Ok(CheckDuplicateAddressResult {
                    is_duplicate: false,
                    existing_rolling_stock_id: None,
                })
            });
        repo.expect_find_by_id()
            .times(1)
            .withf(move |input_id| *input_id == expected_id)
            .returning(move |_| Ok(Some(existing.clone())));
        repo.expect_save()
            .times(1)
            .withf(move |drs: &DigitalRollingStock| drs.dcc_address == expected_new_addr)
            .returning(|_| Ok(()));

        let uow = MockAppUow::new().with_dcc_management(repo);
        let state = state_with_uow(uow).await;

        let args = ChangeDccAddressArgs {
            id: id.to_string(),
            new_dcc_address: 500,
        };

        change_dcc_address_inner(&state, args)
            .await
            .expect("change dcc address should succeed");
    }

    #[tokio::test]
    async fn it_should_change_the_decoder_of_an_existing_rolling_stock() {
        let id = DigitalRollingStockId::from_uuid(Uuid::new_v4());
        let existing = DigitalRollingStock::reconstitute(
            id.clone(),
            OwnedRollingStockId::from(Uuid::new_v4()),
            DccAddress::new(10).expect("valid dcc address"),
            DecoderId::try_from("trn:decoder:acme:d-100").expect("valid decoder id"),
        );

        let expected_id = id.clone();
        let expected_decoder =
            DecoderId::try_from("trn:decoder:acme:d-200").expect("valid decoder id");

        let mut repo = MockDigitalRollingStockRepository::new();
        repo.expect_find_by_id()
            .times(1)
            .withf(move |input_id| *input_id == expected_id)
            .returning(move |_| Ok(Some(existing.clone())));
        repo.expect_save()
            .times(1)
            .withf(move |drs: &DigitalRollingStock| drs.decoder_id == expected_decoder)
            .returning(|_| Ok(()));

        let uow = MockAppUow::new()
            .with_dcc_management(repo)
            .with_decoder_stock(stock_of(1));
        let state = state_with_uow(uow).await;

        let args = ChangeDecoderArgs {
            id: id.to_string(),
            decoder_id: "trn:decoder:acme:d-200".to_string(),
        };

        change_decoder_inner(&state, args)
            .await
            .expect("change decoder should succeed");
    }

    #[sqlx::test]
    async fn it_should_return_an_unknown_error_for_an_invalid_exclude_id(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        let args = CheckDccAddressDuplicateArgs {
            dcc_address: 3,
            exclude_id: Some("not-a-digital-rolling-stock-id".to_string()),
        };

        let result = check_dcc_address_duplicate_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::Unknown { .. })));
    }
}
