use crate::catalog::application::{
    AddRailwayModel, AddRollingStockToModel, AddRollingStockToModelInput, DeleteRollingStock,
    GetCouplerTypes, GetCouplerTypesInput, GetRailwayModelTranslations, GetRailwayModelViewById,
    SearchRailwayModels, SetRollingStockCoupler, UpdateRailwayModelClassification,
    UpdateRailwayModelDeliveryDate, UpdateRailwayModelText, UpdateRailwayModelTexts,
    UpdateRailwayModelTotalLength, UpdateRollingStock, UpdateRollingStockDcc,
    UpdateRollingStockIdentification, UpdateRollingStockPrototype,
    UpdateRollingStockSpecifications,
};
use crate::catalog::domain::railway_model::RailwayModelId;
use crate::catalog::domain::railway_model::RailwayModelView;
use crate::catalog::domain::railway_model::railway_model_translation::RailwayModelTranslations;
use crate::catalog::domain::railway_model::{CouplerType, CouplingSocket};
use crate::catalog::interface::{
    AddRollingStockResult, AddRollingStockToModelArgs, CreateRailwayModelArgs,
    DeleteRollingStockArgs, SearchRailwayModelsArgs, SetRollingStockCouplerArgs,
    UpdateRailwayModelClassificationArgs, UpdateRailwayModelDeliveryDateArgs,
    UpdateRailwayModelTextArgs, UpdateRailwayModelTextsArgs, UpdateRailwayModelTotalLengthArgs,
    UpdateRollingStockArgs, UpdateRollingStockDccArgs, UpdateRollingStockIdentificationArgs,
    UpdateRollingStockPrototypeArgs, UpdateRollingStockSpecificationsArgs,
};
use crate::collecting::domain::CollectionUowExt;
use crate::core::domain::Language;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use garde::Validate;
use tracing::info;

// ---------------------------------------------------------------------------
// Inner (testable) implementations – take &AppState directly
// ---------------------------------------------------------------------------

/// Retrieve a railway model by its identifier.
pub async fn get_railway_model_by_id_inner(
    state: &AppState,
    railway_model_id: RailwayModelId,
    lang: Language,
) -> Result<Option<RailwayModelView>, CommandError> {
    info!("Fetching railway model with ID: {}", railway_model_id);
    let mut session = state.read_session().await?;
    let railway_model =
        GetRailwayModelViewById::execute(&mut session, &railway_model_id, lang).await?;
    Ok(railway_model)
}

/// Tauri command to retrieve a railway model by its identifier.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_railway_model_by_id(
    state: tauri::State<'_, AppState>,
    railway_model_id: RailwayModelId,
    lang: Language,
) -> Result<Option<RailwayModelView>, CommandError> {
    get_railway_model_by_id_inner(&state, railway_model_id, lang).await
}

/// Create a new railway model along with its associated rolling stocks.
pub async fn create_railway_model_inner(
    state: &AppState,
    args: CreateRailwayModelArgs,
) -> Result<RailwayModelId, CommandError> {
    info!("Creating railway model: {:?}", args);
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    let railway_model_input = args.into();
    let railway_model_id = AddRailwayModel::execute(&mut uow, railway_model_input).await?;
    uow.commit().await?;
    Ok(railway_model_id)
}

/// Tauri command to create a new railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_railway_model(
    state: tauri::State<'_, AppState>,
    args: CreateRailwayModelArgs,
) -> Result<RailwayModelId, CommandError> {
    create_railway_model_inner(&state, args).await
}

/// Update a single free-text field (description or details) of a railway model.
pub async fn update_railway_model_text_inner(
    state: &AppState,
    args: UpdateRailwayModelTextArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating railway model text field {:?} for {}",
        args.field, args.railway_model_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRailwayModelText::execute(&mut uow, args.into()).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to update a text field of a railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_model_text(
    state: tauri::State<'_, AppState>,
    args: UpdateRailwayModelTextArgs,
) -> Result<(), CommandError> {
    update_railway_model_text_inner(&state, args).await
}

/// Update the identification fields of a single rolling stock unit.
pub async fn update_rolling_stock_identification_inner(
    state: &AppState,
    args: UpdateRollingStockIdentificationArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating rolling stock identification for {} / {}",
        args.railway_model_id, args.rolling_stock_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRollingStockIdentification::execute(&mut uow, args.into()).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to update the identification fields of a rolling stock unit.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_rolling_stock_identification(
    state: tauri::State<'_, AppState>,
    args: UpdateRollingStockIdentificationArgs,
) -> Result<(), CommandError> {
    update_rolling_stock_identification_inner(&state, args).await
}

/// Update the constrained classification fields (scale and/or epoch) of a railway model.
pub async fn update_railway_model_classification_inner(
    state: &AppState,
    args: UpdateRailwayModelClassificationArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating railway model classification for {}",
        args.railway_model_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRailwayModelClassification::execute(&mut uow, args.into()).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to update the classification of a railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_model_classification(
    state: tauri::State<'_, AppState>,
    args: UpdateRailwayModelClassificationArgs,
) -> Result<(), CommandError> {
    update_railway_model_classification_inner(&state, args).await
}

/// Update the delivery date of a railway model.
pub async fn update_railway_model_delivery_date_inner(
    state: &AppState,
    args: UpdateRailwayModelDeliveryDateArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating delivery date for railway model {}",
        args.railway_model_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRailwayModelDeliveryDate::execute(&mut uow, args.try_into()?).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to update the delivery date of a railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_model_delivery_date(
    state: tauri::State<'_, AppState>,
    args: UpdateRailwayModelDeliveryDateArgs,
) -> Result<(), CommandError> {
    update_railway_model_delivery_date_inner(&state, args).await
}

/// Record or clear the length of a whole set.
pub async fn update_railway_model_total_length_inner(
    state: &AppState,
    args: UpdateRailwayModelTotalLengthArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating total length for railway model {}",
        args.railway_model_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRailwayModelTotalLength::execute(&mut uow, args.try_into()?).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to record or clear the length of a whole set.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_model_total_length(
    state: tauri::State<'_, AppState>,
    args: UpdateRailwayModelTotalLengthArgs,
) -> Result<(), CommandError> {
    update_railway_model_total_length_inner(&state, args).await
}

/// Change the prototype and the livery of a rolling stock, and what differs from the prototype.
pub async fn update_rolling_stock_prototype_inner(
    state: &AppState,
    args: UpdateRollingStockPrototypeArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating rolling stock prototype for {} / {}",
        args.railway_model_id, args.rolling_stock_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRollingStockPrototype::execute(&mut uow, args.into()).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to change the prototype and the livery of a rolling stock.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_rolling_stock_prototype(
    state: tauri::State<'_, AppState>,
    args: UpdateRollingStockPrototypeArgs,
) -> Result<(), CommandError> {
    update_rolling_stock_prototype_inner(&state, args).await
}

/// Update the control type, DCC interface, and length of a single rolling stock unit.
pub async fn update_rolling_stock_dcc_inner(
    state: &AppState,
    args: UpdateRollingStockDccArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating DCC/length for rolling stock {} / {}",
        args.railway_model_id, args.rolling_stock_id
    );
    let mut uow = state.unit_of_work().await?;
    UpdateRollingStockDcc::execute(&mut uow, args.into()).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to update DCC/length fields of a rolling stock unit.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_rolling_stock_dcc(
    state: tauri::State<'_, AppState>,
    args: UpdateRollingStockDccArgs,
) -> Result<(), CommandError> {
    update_rolling_stock_dcc_inner(&state, args).await
}

/// Update the full technical specifications of a single rolling stock unit (drawer save).
pub async fn update_rolling_stock_specifications_inner(
    state: &AppState,
    args: UpdateRollingStockSpecificationsArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating rolling stock specifications for {} / {}",
        args.railway_model_id, args.rolling_stock_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRollingStockSpecifications::execute(&mut uow, args.try_into()?).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to update the full technical specifications of a rolling stock unit.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_rolling_stock_specifications(
    state: tauri::State<'_, AppState>,
    args: UpdateRollingStockSpecificationsArgs,
) -> Result<(), CommandError> {
    update_rolling_stock_specifications_inner(&state, args).await
}

/// Save everything that changed of a rolling stock unit, or nothing when a part is refused.
pub async fn update_rolling_stock_inner(
    state: &AppState,
    args: UpdateRollingStockArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating rolling stock {} / {}",
        args.railway_model_id, args.rolling_stock_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRollingStock::execute(&mut uow, args.try_into()?).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to save everything that changed of a rolling stock unit.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_rolling_stock(
    state: tauri::State<'_, AppState>,
    args: UpdateRollingStockArgs,
) -> Result<(), CommandError> {
    update_rolling_stock_inner(&state, args).await
}

/// Retrieve all stored translations for a railway model.
pub async fn get_railway_model_translations_inner(
    state: &AppState,
    railway_model_id: RailwayModelId,
) -> Result<Option<RailwayModelTranslations>, CommandError> {
    info!(
        "Fetching translations for railway model {}",
        railway_model_id
    );
    let mut session = state.read_session().await?;
    let translations =
        GetRailwayModelTranslations::execute(&mut session, &railway_model_id).await?;
    Ok(translations)
}

/// Tauri command to retrieve all translations for a railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_railway_model_translations(
    state: tauri::State<'_, AppState>,
    railway_model_id: RailwayModelId,
) -> Result<Option<RailwayModelTranslations>, CommandError> {
    get_railway_model_translations_inner(&state, railway_model_id).await
}

/// Replace the texts of a railway model in every language.
pub async fn update_railway_model_texts_inner(
    state: &AppState,
    args: UpdateRailwayModelTextsArgs,
) -> Result<(), CommandError> {
    info!(
        "Updating the texts of railway model {}",
        args.railway_model_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    UpdateRailwayModelTexts::execute(&mut uow, args.into()).await?;
    uow.commit().await?;

    Ok(())
}

/// Tauri command to replace the texts of a railway model in every language.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_railway_model_texts(
    state: tauri::State<'_, AppState>,
    args: UpdateRailwayModelTextsArgs,
) -> Result<(), CommandError> {
    update_railway_model_texts_inner(&state, args).await
}

/// Search railway models using FTS5 full-text search across all language translations.
pub async fn search_railway_models_inner(
    state: &AppState,
    args: SearchRailwayModelsArgs,
) -> Result<Vec<RailwayModelId>, CommandError> {
    info!("Searching railway models with query: {}", args.query);
    args.validate().map_err(CommandError::from)?;
    let mut session = state.read_session().await?;
    let ids = SearchRailwayModels::execute(&mut session, args.into()).await?;
    Ok(ids)
}

/// Tauri command to search railway models.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn search_railway_models(
    state: tauri::State<'_, AppState>,
    args: SearchRailwayModelsArgs,
) -> Result<Vec<RailwayModelId>, CommandError> {
    search_railway_models_inner(&state, args).await
}

/// Add a new rolling stock variant to an existing Railway Model.
pub async fn add_rolling_stock_to_model_inner(
    state: &AppState,
    args: AddRollingStockToModelArgs,
) -> Result<AddRollingStockResult, CommandError> {
    info!("Adding rolling stock to model {}", args.railway_model_id);
    args.validate().map_err(CommandError::from)?;
    let input = AddRollingStockToModelInput::from(args);
    let railway_model_id = input.railway_model_id.clone();
    let mut uow = state.unit_of_work().await?;
    let rs_id = AddRollingStockToModel::execute(&mut uow, input).await?;

    let owned_ids = uow
        .collections_repository()
        .add_owned_rolling_stock_for_collection_items(&railway_model_id, &rs_id)
        .await
        .map_err(CommandError::from)?;

    uow.commit().await?;

    let owned_rolling_stock_id = owned_ids.into_iter().next();

    Ok(AddRollingStockResult {
        rolling_stock_id: rs_id,
        owned_rolling_stock_id,
    })
}

/// Tauri command to add a rolling stock variant to a railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_rolling_stock_to_model(
    state: tauri::State<'_, AppState>,
    args: AddRollingStockToModelArgs,
) -> Result<AddRollingStockResult, CommandError> {
    add_rolling_stock_to_model_inner(&state, args).await
}

/// Delete a rolling stock variant from an existing Railway Model.
pub async fn delete_rolling_stock_inner(
    state: &AppState,
    args: DeleteRollingStockArgs,
) -> Result<(), CommandError> {
    info!(
        "Deleting rolling stock {} from model {}",
        args.rolling_stock_id, args.railway_model_id
    );
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    DeleteRollingStock::execute(&mut uow, args.into()).await?;
    uow.commit().await?;
    Ok(())
}

/// Tauri command to delete a rolling stock variant from a railway model.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_rolling_stock(
    state: tauri::State<'_, AppState>,
    args: DeleteRollingStockArgs,
) -> Result<(), CommandError> {
    delete_rolling_stock_inner(&state, args).await
}

/// Return the coupler type catalogue, optionally filtered to a specific coupling socket.
///
/// When `socket` is provided (e.g. `"NEM_362"`), only couplers compatible with that
/// socket are returned. When omitted, the full catalogue is returned.
///
/// # Arguments
/// * `state` - Tauri-managed application `AppState` providing the database pool.
/// * `socket` - Optional coupling socket filter string.
///
/// # Returns
/// - `Ok(Vec<CouplerType>)` on success.
/// - `Err(CommandError::DatabaseError)` on persistence failure.
pub async fn get_coupler_types_inner(
    state: &AppState,
    socket: Option<String>,
) -> Result<Vec<CouplerType>, CommandError> {
    let socket_filter = socket
        .as_deref()
        .map(|s| s.parse::<CouplingSocket>())
        .transpose()
        .map_err(|_| CommandError::validation_field("socket", "Invalid coupling socket value"))?;

    let mut session = state.read_session().await?;
    let result = GetCouplerTypes::execute(
        &mut session,
        GetCouplerTypesInput {
            socket: socket_filter,
        },
    )
    .await?;
    Ok(result)
}

/// # Returns
/// - `Ok(Vec<CouplerType>)` on success.
/// - `Err(CommandError::DatabaseError)` on persistence failure.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_coupler_types(
    state: tauri::State<'_, AppState>,
    socket: Option<String>,
) -> Result<Vec<CouplerType>, CommandError> {
    get_coupler_types_inner(&state, socket).await
}

/// Set (or clear) the installed coupler on an owned rolling stock.
///
/// After updating `current_coupler_id`, a `CouplerChange` maintenance event is
/// automatically recorded on the rolling stock's maintenance card if one exists.
///
/// # Arguments
/// * `state` - Tauri-managed application `AppState` providing the database pool.
/// * `args` - The owned rolling stock id and the coupler type id to install (or `null`).
///
/// # Returns
/// - `Ok(())` on success.
/// - `Err(CommandError::DatabaseError)` on persistence failure.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_rolling_stock_coupler(
    state: tauri::State<'_, AppState>,
    args: SetRollingStockCouplerArgs,
) -> Result<(), CommandError> {
    info!(
        "Setting coupler {:?} on owned rolling stock {}",
        args.coupler_type_id, args.owned_rolling_stock_id
    );

    let mut unit_of_work = state.unit_of_work().await?;
    SetRollingStockCoupler::execute(&mut unit_of_work, args.into()).await?;
    unit_of_work.commit().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::railway_model::{
        Control, PrototypeDescription, PrototypeSelection, RollingStockInput, RollingStockView,
    };
    use crate::catalog::interface::{
        RollingStockLengthArgs, RollingStockPrototypeArgs, RollingStockSpecificationsArgs,
    };
    use crate::core::domain::LocalizedText;
    use crate::prototypes::interface::prototypes::get_prototypes_inner;
    use pretty_assertions::{assert_eq, assert_ne};
    use sqlx::SqlitePool;

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    // ── create_railway_model_inner ─────────────────────────────────────────

    /// Validation is enforced before any database access: an empty manufacturer_id
    /// must immediately return a `ValidationError`, not a `DatabaseError`.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_empty_manufacturer_id(pool: SqlitePool) {
        let state = app_state(pool);
        let args = CreateRailwayModelArgs {
            manufacturer_id: String::new(),
            product_code: "60100".to_string(),
            description: LocalizedText::in_language(Language::English, "Some locomotive"),
            details: LocalizedText::default(),
            power_method: "DC".to_string(),
            scale: "H0".to_string(),
            epoch: "VI".to_string(),
            category: "LOCOMOTIVES".to_string(),
            delivery_date: None,
            availability_status: None,
            rolling_stocks: vec![],
        };
        let result = create_railway_model_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    /// An invalid scale string must be caught by validation before the DB is touched.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_scale(pool: SqlitePool) {
        let state = app_state(pool);
        let args = CreateRailwayModelArgs {
            manufacturer_id: "trn:manufacturer:acme".to_string(),
            product_code: "60100".to_string(),
            description: LocalizedText::in_language(Language::English, "Some locomotive"),
            details: LocalizedText::default(),
            power_method: "DC".to_string(),
            scale: "INVALID_SCALE".to_string(),
            epoch: "VI".to_string(),
            category: "LOCOMOTIVES".to_string(),
            delivery_date: None,
            availability_status: None,
            rolling_stocks: vec![],
        };
        let result = create_railway_model_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    /// An empty rolling_stocks list must fail validation (at least one required).
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_empty_rolling_stocks(pool: SqlitePool) {
        let state = app_state(pool);
        let args = CreateRailwayModelArgs {
            manufacturer_id: "trn:manufacturer:acme".to_string(),
            product_code: "60100".to_string(),
            description: LocalizedText::in_language(Language::English, "Some locomotive"),
            details: LocalizedText::default(),
            power_method: "DC".to_string(),
            scale: "H0".to_string(),
            epoch: "VI".to_string(),
            category: "LOCOMOTIVES".to_string(),
            delivery_date: None,
            availability_status: None,
            rolling_stocks: vec![],
        };
        let result = create_railway_model_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_updating_text_of_a_missing_model(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateRailwayModelTextArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:missing")
                .expect("valid railway model id"),
            field: crate::catalog::application::RailwayModelTextField::Description,
            value: "Updated description".to_string(),
            lang: Language::English,
        };

        let result = update_railway_model_text_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_identifying_stock_of_a_missing_model(
        pool: SqlitePool,
    ) {
        let state = app_state(pool);
        let args = UpdateRollingStockIdentificationArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:missing")
                .expect("valid railway model id"),
            rolling_stock_id: crate::catalog::domain::railway_model::RollingStockId::default(),
            road_number: Some("001".to_string()),
            depot: Some("Roma".to_string()),
        };

        let result = update_rolling_stock_identification_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_classifying_a_missing_model(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateRailwayModelClassificationArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:missing")
                .expect("valid railway model id"),
            scale: Some(crate::catalog::domain::scale::Scale::H0),
            epoch: None,
            category: None,
            power_method: None,
            availability_status: None,
        };

        let result = update_railway_model_classification_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_updating_texts_of_a_missing_model(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateRailwayModelTextsArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:missing")
                .expect("valid railway model id"),
            description: LocalizedText::in_language(Language::Italian, "Descrizione"),
            details: LocalizedText::default(),
        };

        let result = update_railway_model_texts_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_a_too_short_query(pool: SqlitePool) {
        let state = app_state(pool);
        let args = SearchRailwayModelsArgs {
            query: "x".to_string(),
        };

        let result = search_railway_models_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_deleting_stock_of_a_missing_model(pool: SqlitePool) {
        let state = app_state(pool);
        let args = DeleteRollingStockArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:missing")
                .expect("valid railway model id"),
            rolling_stock_id: crate::catalog::domain::railway_model::RollingStockId::default(),
        };

        let result = delete_rolling_stock_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::NotFound { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_socket(pool: SqlitePool) {
        let state = app_state(pool);
        let result = get_coupler_types_inner(&state, Some("not-a-socket".to_string())).await;
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_coupler_types_without_a_filter(pool: SqlitePool) {
        let state = app_state(pool);
        let result = get_coupler_types_inner(&state, None).await;
        assert!(result.is_ok());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_delivery_date(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateRailwayModelDeliveryDateArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:60100")
                .expect("valid railway model id"),
            delivery_date: Some("not-a-delivery-date".to_string()),
        };

        let result = update_railway_model_delivery_date_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_total_lengths_that_are_not_positive(pool: SqlitePool) {
        let state = app_state(pool);
        for total_length_millimeters in [0.0, -1.0] {
            let args = UpdateRailwayModelTotalLengthArgs {
                railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:60100")
                    .expect("valid railway model id"),
                total_length_millimeters: Some(total_length_millimeters),
            };

            let result = update_railway_model_total_length_inner(&state, args).await;
            assert!(matches!(result, Err(CommandError::ValidationError { .. })));
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_invalid_body_shell(pool: SqlitePool) {
        let state = app_state(pool);
        let args = UpdateRollingStockSpecificationsArgs {
            railway_model_id: RailwayModelId::try_from("trn:railway-model:acme:60100")
                .expect("valid railway model id"),
            rolling_stock_id: crate::catalog::domain::railway_model::RollingStockId::default(),
            specifications: RollingStockSpecificationsArgs {
                road_number: None,
                depot: None,
                flywheel_fitted: None,
                body_shell: Some("NotARealBodyShell".to_string()),
                chassis: None,
                interior_lights: None,
                lights: None,
                sprung_buffers: None,
                dcc_interface: None,
                control: None,
                coupling_socket: None,
                close_couplers: None,
                digital_shunting: None,
                is_dummy: None,
                minimum_radius: None,
            },
        };

        let result = update_rolling_stock_specifications_inner(&state, args).await;
        assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    }

    // ── the whole rolling stock ────────────────────────────────────────────

    async fn first_vehicle(state: &AppState) -> RollingStockView {
        get_railway_model_by_id_inner(state, model_id(), Language::Italian)
            .await
            .expect("query should succeed")
            .expect("model should exist")
            .rolling_stock
            .remove(0)
    }

    fn content(vehicle: &RollingStockView) -> serde_json::Value {
        serde_json::to_value(vehicle).expect("serializable")
    }

    fn whole_vehicle(vehicle: &RollingStockView) -> UpdateRollingStockArgs {
        UpdateRollingStockArgs {
            railway_model_id: model_id(),
            rolling_stock_id: vehicle.id.clone(),
            prototype: Some(RollingStockPrototypeArgs {
                prototype_id: "trn:prototype:fs-e444".try_into().expect("valid id"),
                livery_id: None,
                rolling_stock_type: None,
                service_level: None,
                friendly_name: Some("Pirata".to_string()),
            }),
            specifications: RollingStockSpecificationsArgs {
                road_number: Some("E444 999".to_string()),
                control: Some(Control::DccReady),
                ..RollingStockSpecificationsArgs::default()
            },
            length: Some(RollingStockLengthArgs {
                millimeters: Some(193.5),
            }),
            coupler: None,
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_save_every_part_of_a_rolling_stock(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        let before = first_vehicle(&state).await;

        update_rolling_stock_inner(&state, whole_vehicle(&before))
            .await
            .expect("should save");

        let after = first_vehicle(&state).await;
        assert_eq!(after.friendly_name.as_deref(), Some("Pirata"));
        assert_eq!(after.road_number.as_deref(), Some("E444 999"));
        assert_eq!(after.control, Some(Control::DccReady));
        assert_ne!(after.length_over_buffer, None);

        // Without a length, the one it has stays
        let mut args = whole_vehicle(&before);
        args.length = None;
        update_rolling_stock_inner(&state, args)
            .await
            .expect("should save again");
        assert_eq!(content(&first_vehicle(&state).await), content(&after));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_save_nothing_of_a_rolling_stock_when_the_last_part_fails(pool: SqlitePool) {
        let state = AppState::for_test(pool);
        let before = first_vehicle(&state).await;
        let mut args = whole_vehicle(&before);
        args.coupler = Some(SetRollingStockCouplerArgs {
            owned_rolling_stock_id: crate::collecting::domain::OwnedRollingStockId::from_uuid(
                &uuid::Uuid::new_v4(),
            ),
            coupler_type_id: None,
        });

        let result = update_rolling_stock_inner(&state, args).await;

        assert!(matches!(result, Err(CommandError::NotFound { .. })));
        assert_eq!(content(&first_vehicle(&state).await), content(&before));
    }

    // ── prototypes and liveries of the rolling stocks ──────────────────────

    fn model_id() -> RailwayModelId {
        RailwayModelId::try_from("trn:railway-model:acme:60100").expect("valid id")
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_refuse_a_livery_of_another_company(pool: SqlitePool) {
        for sql in [
            "INSERT INTO railway_companies (id, name) VALUES ('trn:railway-company:db', 'DB')",
            "INSERT INTO liveries (id, railway_company_id, code) VALUES ('trn:livery:db-red', 'trn:railway-company:db', 'red')",
        ] {
            sqlx::query(sql)
                .execute(&pool)
                .await
                .expect("should insert");
        }
        let state = AppState::for_test(pool);
        let model = get_railway_model_by_id_inner(&state, model_id(), Language::Italian)
            .await
            .expect("query should succeed")
            .expect("model should exist");
        let args = UpdateRollingStockPrototypeArgs {
            railway_model_id: model_id(),
            rolling_stock_id: model.rolling_stock[0].id.clone(),
            prototype: RollingStockPrototypeArgs {
                prototype_id: "trn:prototype:fs-e444".try_into().expect("valid id"),
                livery_id: Some("trn:livery:db-red".try_into().expect("valid id")),
                rolling_stock_type: None,
                service_level: None,
                friendly_name: None,
            },
        };

        let result = update_rolling_stock_prototype_inner(&state, args).await;

        assert!(matches!(result, Err(CommandError::BusinessRule { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_railway_model.sql")
    )]
    async fn it_should_create_what_is_missing_when_adding_a_described_rolling_stock(
        pool: SqlitePool,
    ) {
        let state = AppState::for_test(pool);
        let input: RollingStockInput = serde_json::from_value(serde_json::json!({
            "prototype": {
                "kind": "described",
                "railwayCompanyId": "trn:railway-company:fs",
                "category": "RAILCAR",
                "seriesCode": "ALn 668",
                "series": "1a serie",
                "language": "it"
            },
            "livery": { "kind": "described", "name": "Verde lichene", "language": "it" },
            "roadNumber": "ALn 668.1001"
        }))
        .expect("valid input");
        assert!(matches!(
            &input.prototype,
            PrototypeSelection::Described(PrototypeDescription {
                series: Some(_),
                ..
            })
        ));

        for _ in 0..2 {
            add_rolling_stock_to_model_inner(
                &state,
                AddRollingStockToModelArgs {
                    railway_model_id: model_id(),
                    rolling_stock: input.clone(),
                },
            )
            .await
            .expect("should add");
        }

        let added = get_prototypes_inner(&state, Language::Italian)
            .await
            .expect("should list")
            .into_iter()
            .filter(|prototype| prototype.is_custom)
            .collect::<Vec<_>>();
        assert_eq!(added.len(), 1, "the second one is linked");
        assert_eq!(added[0].series_label.as_deref(), Some("1a serie"));
        assert_eq!(added[0].usage_count, 2);
    }
}
