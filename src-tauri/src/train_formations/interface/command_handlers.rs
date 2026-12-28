use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use crate::train_formations::application::formation_sources::{
    AddFormationSourceUseCase, DeleteFormationSourceUseCase, GetSourceAddressUseCase,
    UpdateFormationSourceUseCase,
};
use crate::train_formations::application::get_missing_models::GetMissingModelsUseCase;
use crate::train_formations::application::{
    add_formation_element::{AddFormationElementUseCase, NewPlaces},
    assign_rolling_stock_to_element::AssignRollingStockToElementUseCase,
    create_formation_category::CreateFormationCategoryUseCase,
    create_train_formation::CreateTrainFormationUseCase,
    delete_formation_category::DeleteFormationCategoryUseCase,
    delete_train_formation::DeleteTrainFormationUseCase,
    duplicate_train_formation::DuplicateTrainFormationUseCase,
    get_formation_candidates::GetFormationCandidatesUseCase,
    get_formation_categories::GetFormationCategoriesUseCase,
    get_formation_usages::GetFormationUsagesUseCase,
    get_train_formation::GetTrainFormationUseCase,
    get_train_formations::GetTrainFormationsUseCase,
    move_rolling_stock_to_element::MoveRollingStockToElementUseCase,
    remove_formation_element::RemoveFormationElementUseCase,
    rename_formation_category::RenameFormationCategoryUseCase,
    reorder_formation_elements::ReorderFormationElementsUseCase,
    restore_formation_element::RestoreFormationElementUseCase,
    set_match_rule::SetMatchRuleUseCase,
    set_place_details::SetPlaceDetailsUseCase,
    set_traction_override::SetTractionOverrideUseCase,
    set_wagon_loads::SetWagonLoadsUseCase,
    update_train_formation::UpdateTrainFormationUseCase,
};
use crate::train_formations::domain::formation::formation_element::RemovedElement;
use crate::train_formations::domain::formation::formation_source::{
    FormationSource, SourceContent,
};
use crate::train_formations::domain::missing_models::MissingModelView;
use crate::train_formations::domain::{
    FormationCandidateView, FormationCategoryView, FormationElementView, FormationUsageView,
    TrainFormationDetail, TrainFormationSummary, TrainFormationView,
};
use crate::train_formations::interface::command_args::{
    AddFormationElementArgs, AssignRollingStockToElementArgs, CreateFormationCategoryArgs,
    CreateTrainFormationArgs, DuplicateTrainFormationArgs, MoveRollingStockToElementArgs,
    RenameFormationCategoryArgs, ReorderFormationElementsArgs, SetMatchRuleArgs,
    SetPlaceDetailsArgs, SetTractionOverrideArgs, SetWagonLoadsArgs, UpdateTrainFormationArgs,
};
use garde::Validate;
use tracing::info;

pub async fn create_train_formation_inner(
    state: &AppState,
    args: CreateTrainFormationArgs,
) -> Result<TrainFormationView, CommandError> {
    info!("Creating train formation: {:?}", args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = CreateTrainFormationUseCase::execute(
        &mut uow,
        args.name,
        args.category_id,
        args.start_year.map(|y| y.value()),
        args.end_year.map(|y| y.value()),
        args.epoch,
        args.notes,
        args.route,
    )
    .await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn update_train_formation_inner(
    state: &AppState,
    id: String,
    args: UpdateTrainFormationArgs,
) -> Result<TrainFormationView, CommandError> {
    info!("Updating train formation {}: {:?}", id, args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = UpdateTrainFormationUseCase::execute(
        &mut uow,
        id,
        args.name,
        args.category_id,
        args.start_year.map(|y| y.value()),
        args.end_year.map(|y| y.value()),
        args.epoch,
        args.notes,
        args.route,
    )
    .await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn duplicate_train_formation_inner(
    state: &AppState,
    id: String,
    args: DuplicateTrainFormationArgs,
) -> Result<TrainFormationView, CommandError> {
    info!("Duplicating train formation {}: {:?}", id, args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = DuplicateTrainFormationUseCase::execute(&mut uow, id, args.with_models).await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn delete_train_formation_inner(
    state: &AppState,
    id: String,
) -> Result<(), CommandError> {
    info!("Deleting train formation {}", id);

    let mut uow = state.unit_of_work().await?;
    DeleteTrainFormationUseCase::execute(&mut uow, id).await?;
    uow.commit().await?;
    Ok(())
}

pub async fn get_train_formation_inner(
    state: &AppState,
    id: String,
    lang: Language,
) -> Result<TrainFormationDetail, CommandError> {
    info!("Getting train formation {}", id);

    let mut session = state.read_session().await?;
    let result = GetTrainFormationUseCase::execute(&mut session, id, lang).await?;
    Ok(result)
}

pub async fn get_train_formations_inner(
    state: &AppState,
) -> Result<Vec<TrainFormationSummary>, CommandError> {
    info!("Listing train formations");

    let mut session = state.read_session().await?;
    let result = GetTrainFormationsUseCase::execute(&mut session).await?;
    Ok(result)
}

pub async fn add_formation_element_inner(
    state: &AppState,
    formation_id: String,
    args: AddFormationElementArgs,
    lang: Language,
) -> Result<Vec<FormationElementView>, CommandError> {
    info!("Adding element to formation {}: {:?}", formation_id, args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = AddFormationElementUseCase::execute(
        &mut uow,
        formation_id,
        NewPlaces {
            prototype_id: args.prototype_id,
            owned_rolling_stock_id: args.owned_rolling_stock_id,
            match_rule: args.match_rule.unwrap_or_default(),
            count: args.count.unwrap_or(1) as usize,
            position: args.position.map(|position| position as usize),
        },
        lang,
    )
    .await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn remove_formation_element_inner(
    state: &AppState,
    element_id: String,
) -> Result<RemovedElement, CommandError> {
    info!("Removing formation element {}", element_id);

    let mut uow = state.unit_of_work().await?;
    let removed = RemoveFormationElementUseCase::execute(&mut uow, element_id).await?;
    uow.commit().await?;
    Ok(removed)
}

pub async fn restore_formation_element_inner(
    state: &AppState,
    removed: RemovedElement,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    info!("Restoring a formation element: {:?}", removed);

    let mut uow = state.unit_of_work().await?;
    let result = RestoreFormationElementUseCase::execute(&mut uow, removed, lang).await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn reorder_formation_elements_inner(
    state: &AppState,
    formation_id: String,
    args: ReorderFormationElementsArgs,
    lang: Language,
) -> Result<TrainFormationDetail, CommandError> {
    info!(
        "Reordering elements in formation {}: {:?}",
        formation_id, args
    );

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result =
        ReorderFormationElementsUseCase::execute(&mut uow, formation_id, args.element_ids, lang)
            .await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn assign_rolling_stock_to_element_inner(
    state: &AppState,
    element_id: String,
    args: AssignRollingStockToElementArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    info!(
        "Assigning rolling stock to element {}: {:?}",
        element_id, args
    );

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = AssignRollingStockToElementUseCase::execute(
        &mut uow,
        element_id,
        args.owned_rolling_stock_id,
        lang,
    )
    .await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn move_rolling_stock_to_element_inner(
    state: &AppState,
    element_id: String,
    args: MoveRollingStockToElementArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    info!("Moving rolling stock to element {}: {:?}", element_id, args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = MoveRollingStockToElementUseCase::execute(
        &mut uow,
        element_id,
        args.owned_rolling_stock_id,
        lang,
    )
    .await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn get_formation_usages_inner(
    state: &AppState,
) -> Result<Vec<FormationUsageView>, CommandError> {
    let mut session = state.read_session().await?;
    Ok(GetFormationUsagesUseCase::execute(&mut session).await?)
}

pub async fn get_formation_candidates_inner(
    state: &AppState,
    element_id: String,
    lang: Language,
) -> Result<Vec<FormationCandidateView>, CommandError> {
    let mut session = state.read_session().await?;
    Ok(GetFormationCandidatesUseCase::execute(&mut session, element_id, lang).await?)
}

pub async fn set_match_rule_inner(
    state: &AppState,
    element_id: String,
    args: SetMatchRuleArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    info!("Setting match rule for element {}: {:?}", element_id, args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = SetMatchRuleUseCase::execute(&mut uow, element_id, args.match_rule, lang).await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn set_place_details_inner(
    state: &AppState,
    element_id: String,
    args: SetPlaceDetailsArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    info!("Setting the details of element {element_id}");

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = SetPlaceDetailsUseCase::execute(&mut uow, element_id, args.into(), lang).await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn set_wagon_loads_inner(
    state: &AppState,
    element_id: String,
    args: SetWagonLoadsArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    info!("Setting the loads of element {element_id}");

    args.validate().map_err(CommandError::from)?;
    let loads = args.loads.into_iter().map(Into::into).collect();

    let mut uow = state.unit_of_work().await?;
    let result = SetWagonLoadsUseCase::execute(&mut uow, element_id, loads, lang).await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn set_traction_override_inner(
    state: &AppState,
    element_id: String,
    args: SetTractionOverrideArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    info!(
        "Setting traction override for element {}: {:?}",
        element_id, args
    );

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result =
        SetTractionOverrideUseCase::execute(&mut uow, element_id, args.traction_override, lang)
            .await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn get_formation_categories_inner(
    state: &AppState,
) -> Result<Vec<FormationCategoryView>, CommandError> {
    info!("Getting formation categories");

    let mut session = state.read_session().await?;
    let result = GetFormationCategoriesUseCase::execute(&mut session).await?;
    Ok(result)
}

pub async fn create_formation_category_inner(
    state: &AppState,
    args: CreateFormationCategoryArgs,
) -> Result<FormationCategoryView, CommandError> {
    info!("Creating formation category: {:?}", args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = CreateFormationCategoryUseCase::execute(&mut uow, args.name).await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn rename_formation_category_inner(
    state: &AppState,
    id: String,
    args: RenameFormationCategoryArgs,
) -> Result<FormationCategoryView, CommandError> {
    info!("Renaming formation category {}: {:?}", id, args);

    args.validate().map_err(CommandError::from)?;

    let mut uow = state.unit_of_work().await?;
    let result = RenameFormationCategoryUseCase::execute(&mut uow, id, args.name).await?;
    uow.commit().await?;
    Ok(result)
}

pub async fn delete_formation_category_inner(
    state: &AppState,
    id: String,
) -> Result<(), CommandError> {
    info!("Deleting formation category {}", id);

    let mut uow = state.unit_of_work().await?;
    DeleteFormationCategoryUseCase::execute(&mut uow, id).await?;
    uow.commit().await?;
    Ok(())
}

/// Create a new train formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_train_formation(
    state: tauri::State<'_, AppState>,
    args: CreateTrainFormationArgs,
) -> Result<TrainFormationView, CommandError> {
    create_train_formation_inner(&state, args).await
}

/// Update the metadata of an existing train formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_train_formation(
    state: tauri::State<'_, AppState>,
    id: String,
    args: UpdateTrainFormationArgs,
) -> Result<TrainFormationView, CommandError> {
    update_train_formation_inner(&state, id, args).await
}

/// Copy a train formation with its places, under a free name.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn duplicate_train_formation(
    state: tauri::State<'_, AppState>,
    id: String,
    args: DuplicateTrainFormationArgs,
) -> Result<TrainFormationView, CommandError> {
    duplicate_train_formation_inner(&state, id, args).await
}

/// Delete a train formation by ID.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_train_formation(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    delete_train_formation_inner(&state, id).await
}

/// Get a single train formation with full element detail.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_train_formation(
    state: tauri::State<'_, AppState>,
    id: String,
    lang: Language,
) -> Result<TrainFormationDetail, CommandError> {
    get_train_formation_inner(&state, id, lang).await
}

/// List all train formations as summaries.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_train_formations(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<TrainFormationSummary>, CommandError> {
    get_train_formations_inner(&state).await
}

/// Add a prototype element to a train formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_formation_element(
    state: tauri::State<'_, AppState>,
    formation_id: String,
    args: AddFormationElementArgs,
    lang: Language,
) -> Result<Vec<FormationElementView>, CommandError> {
    add_formation_element_inner(&state, formation_id, args, lang).await
}

/// Remove an element from a train formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn remove_formation_element(
    state: tauri::State<'_, AppState>,
    element_id: String,
) -> Result<RemovedElement, CommandError> {
    remove_formation_element_inner(&state, element_id).await
}

/// Put back an element that was removed from a train formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn restore_formation_element(
    state: tauri::State<'_, AppState>,
    removed: RemovedElement,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    restore_formation_element_inner(&state, removed, lang).await
}

/// Reorder the elements within a train formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn reorder_formation_elements(
    state: tauri::State<'_, AppState>,
    formation_id: String,
    args: ReorderFormationElementsArgs,
    lang: Language,
) -> Result<TrainFormationDetail, CommandError> {
    reorder_formation_elements_inner(&state, formation_id, args, lang).await
}

/// Assign or unassign an owned rolling stock to a formation element.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn assign_rolling_stock_to_element(
    state: tauri::State<'_, AppState>,
    element_id: String,
    args: AssignRollingStockToElementArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    assign_rolling_stock_to_element_inner(&state, element_id, args, lang).await
}

/// Assign an owned rolling stock to a formation element and free its slots in other formations.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn move_rolling_stock_to_element(
    state: tauri::State<'_, AppState>,
    element_id: String,
    args: MoveRollingStockToElementArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    move_rolling_stock_to_element_inner(&state, element_id, args, lang).await
}

/// List which formations use which owned rolling stocks.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_formation_usages(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<FormationUsageView>, CommandError> {
    get_formation_usages_inner(&state).await
}

/// Compare the vehicles at home with what a formation element asks for.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_formation_candidates(
    state: tauri::State<'_, AppState>,
    element_id: String,
    lang: Language,
) -> Result<Vec<FormationCandidateView>, CommandError> {
    get_formation_candidates_inner(&state, element_id, lang).await
}

/// Note what the real train had at a formation element.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_place_details(
    state: tauri::State<'_, AppState>,
    element_id: String,
    args: SetPlaceDetailsArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    set_place_details_inner(&state, element_id, args, lang).await
}

/// Put containers on the wagon of a formation element, in place of those that it has.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_wagon_loads(
    state: tauri::State<'_, AppState>,
    element_id: String,
    args: SetWagonLoadsArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    set_wagon_loads_inner(&state, element_id, args, lang).await
}

/// Choose which vehicles are the right ones for a formation element.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_match_rule(
    state: tauri::State<'_, AppState>,
    element_id: String,
    args: SetMatchRuleArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    set_match_rule_inner(&state, element_id, args, lang).await
}

/// Override the traction status of a formation element.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_traction_override(
    state: tauri::State<'_, AppState>,
    element_id: String,
    args: SetTractionOverrideArgs,
    lang: Language,
) -> Result<FormationElementView, CommandError> {
    set_traction_override_inner(&state, element_id, args, lang).await
}

/// List all formation categories.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_formation_categories(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<FormationCategoryView>, CommandError> {
    get_formation_categories_inner(&state).await
}

/// Create a new custom formation category.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_formation_category(
    state: tauri::State<'_, AppState>,
    args: CreateFormationCategoryArgs,
) -> Result<FormationCategoryView, CommandError> {
    create_formation_category_inner(&state, args).await
}

/// Rename a category of the user.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn rename_formation_category(
    state: tauri::State<'_, AppState>,
    id: String,
    args: RenameFormationCategoryArgs,
) -> Result<FormationCategoryView, CommandError> {
    rename_formation_category_inner(&state, id, args).await
}

/// Delete a category of the user that no formation has.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_formation_category(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    delete_formation_category_inner(&state, id).await
}

pub async fn add_formation_source_inner(
    state: &AppState,
    formation_id: String,
    args: SourceContent,
) -> Result<FormationSource, CommandError> {
    info!("Adding a source to formation {}", formation_id);
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    let source = AddFormationSourceUseCase::execute(&mut uow, formation_id, args).await?;
    uow.commit().await?;
    Ok(source)
}

pub async fn update_formation_source_inner(
    state: &AppState,
    id: String,
    args: SourceContent,
) -> Result<FormationSource, CommandError> {
    info!("Updating formation source {}", id);
    args.validate().map_err(CommandError::from)?;
    let mut uow = state.unit_of_work().await?;
    let source = UpdateFormationSourceUseCase::execute(&mut uow, id, args).await?;
    uow.commit().await?;
    Ok(source)
}

pub async fn delete_formation_source_inner(
    state: &AppState,
    id: String,
) -> Result<(), CommandError> {
    info!("Deleting formation source {}", id);
    let mut uow = state.unit_of_work().await?;
    DeleteFormationSourceUseCase::execute(&mut uow, id).await?;
    uow.commit().await?;
    Ok(())
}

/// Adds a source to a formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn add_formation_source(
    state: tauri::State<'_, AppState>,
    formation_id: String,
    args: SourceContent,
) -> Result<FormationSource, CommandError> {
    add_formation_source_inner(&state, formation_id, args).await
}

/// Changes a source of a formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_formation_source(
    state: tauri::State<'_, AppState>,
    id: String,
    args: SourceContent,
) -> Result<FormationSource, CommandError> {
    update_formation_source_inner(&state, id, args).await
}

/// Deletes a source of a formation.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_formation_source(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    delete_formation_source_inner(&state, id).await
}

/// Opens the page that a source links to in the browser of the system.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn open_formation_source(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    let mut uow = state.unit_of_work().await?;
    let address = GetSourceAddressUseCase::execute(&mut uow, id).await?;
    tauri_plugin_opener::open_url(address, None::<&str>)
        .map_err(|e| DomainError::infrastructure(e.to_string()))?;
    Ok(())
}

pub async fn get_missing_models_inner(
    state: &AppState,
    lang: Language,
) -> Result<Vec<MissingModelView>, CommandError> {
    let mut uow = state.unit_of_work().await?;
    Ok(GetMissingModelsUseCase::execute(&mut uow, lang).await?)
}

/// Lists the vehicles that the formations still need a model of.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn get_missing_models(
    state: tauri::State<'_, AppState>,
    lang: Language,
) -> Result<Vec<MissingModelView>, CommandError> {
    get_missing_models_inner(&state, lang).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::calendar::Year;
    use crate::core::domain::domain_error::RefusalReason;
    use crate::train_formations::domain::formation::matching::{MatchOutcome, MatchRule};
    use crate::train_formations::domain::formation::place_details::Evidence;
    use crate::train_formations::domain::formation::train_route::TrainRoute;
    use crate::train_formations::domain::formation::wagon_load::{ContainerSize, WagonLoad};
    use crate::train_formations::interface::command_args::WagonLoadArgs;
    use pretty_assertions::{assert_eq, assert_ne};
    use sqlx::SqlitePool;

    /// A locomotive of a company that is not in the seeds; returns its id.
    async fn insert_prototype(pool: &SqlitePool) -> String {
        sqlx::raw_sql(
            "INSERT INTO railway_companies (id, name, status)
             VALUES ('trn:railway-company:test-co', 'Test Railway Co', 'ACTIVE');
             INSERT INTO prototypes
               (id, railway_company_id, series_code, specification_type, locomotive_type, is_motorized)
             VALUES ('trn:prototype:test-loc', 'trn:railway-company:test-co', 'TEST-LOC',
               'LOCOMOTIVE', 'ELECTRIC_LOCOMOTIVE', 1);",
        )
        .execute(pool)
        .await
        .expect("prototype should be inserted");
        "trn:prototype:test-loc".to_string()
    }

    /// The locomotive `ors` at home, and the prototype `coach`; returns the prototype of the first.
    async fn insert_vehicle(pool: &SqlitePool) -> String {
        let loco = insert_prototype(pool).await;
        sqlx::raw_sql(
            "INSERT INTO prototypes
               (id, railway_company_id, series_code, specification_type, is_motorized)
             VALUES ('coach', 'trn:railway-company:test-co', 'COACH', 'PASSENGER_CAR', 0);
             INSERT INTO manufacturers (id, name, status) VALUES ('mf', 'Maker', 'ACTIVE');
             INSERT INTO railway_models
               (id, manufacturer_id, product_code, power_method, scale, epoch, category)
             VALUES ('rm', 'mf', '1', 'DC', 'H0', 'IV', 'LOCOMOTIVES');
             INSERT INTO rolling_stocks (id, railway_model_id, prototype_id, is_dummy)
             VALUES ('rs', 'rm', 'trn:prototype:test-loc', 0);
             INSERT INTO collections (id, name) VALUES ('col', 'Mine');
             INSERT INTO collection_items (id, collection_id, railway_model_id, added_date)
             VALUES ('ci', 'col', 'rm', '2024-01-01');
             INSERT INTO owned_rolling_stocks (id, collection_item_id, rolling_stock_id)
             VALUES ('ors', 'ci', 'rs');",
        )
        .execute(pool)
        .await
        .expect("insert the vehicle");
        loco
    }

    fn app_state(pool: SqlitePool) -> AppState {
        AppState::for_test(pool)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_empty_formation_name(pool: SqlitePool) {
        let state = app_state(pool);
        let args = CreateTrainFormationArgs {
            name: String::new(),
            category_id: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
        };
        let result = create_train_formation_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_return_a_validation_error_for_valid_args(pool: SqlitePool) {
        let state = app_state(pool);
        let args = CreateTrainFormationArgs {
            name: "IC 700".to_string(),
            category_id: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
        };
        let result = create_train_formation_inner(&state, args).await;
        assert!(
            !matches!(result, Err(CommandError::ValidationError { .. })),
            "Did not expect ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_update_an_existing_formation(pool: SqlitePool) {
        let state = app_state(pool);

        let created = create_train_formation_inner(
            &state,
            CreateTrainFormationArgs {
                name: "Original Name".to_string(),
                category_id: None,
                start_year: None,
                end_year: None,
                epoch: None,
                notes: None,
                route: TrainRoute::default(),
            },
        )
        .await
        .expect("create formation should succeed");

        let updated = update_train_formation_inner(
            &state,
            created.id.clone(),
            UpdateTrainFormationArgs {
                name: Some("Updated Name".to_string()),
                category_id: None,
                start_year: None,
                end_year: None,
                epoch: None,
                notes: Some("Updated in test".to_string()),
                route: TrainRoute::default(),
            },
        )
        .await
        .expect("update formation should succeed");

        assert_eq!(updated.id, created.id);
        assert_eq!(updated.name, "Updated Name");
        assert_eq!(updated.notes.as_deref(), Some("Updated in test"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_an_element_to_an_existing_formation(pool: SqlitePool) {
        let state = app_state(pool.clone());

        let formation = create_train_formation_inner(
            &state,
            CreateTrainFormationArgs {
                name: "Element Test Formation".to_string(),
                category_id: None,
                start_year: None,
                end_year: None,
                epoch: None,
                notes: None,
                route: TrainRoute::default(),
            },
        )
        .await
        .expect("create formation should succeed");

        let prototype_id = insert_prototype(&pool).await;

        let added = add_formation_element_inner(
            &state,
            formation.id.clone(),
            AddFormationElementArgs {
                prototype_id: prototype_id.clone(),
                owned_rolling_stock_id: None,
                match_rule: None,
                count: None,
                position: None,
            },
            Language::English,
        )
        .await
        .expect("add element should succeed")
        .remove(0);

        assert_eq!(added.position_order, 0);
        assert_eq!(added.prototype.id.to_string(), prototype_id);

        let detail = get_train_formation_inner(&state, formation.id, Language::English)
            .await
            .expect("read formation detail should succeed");
        assert_eq!(detail.elements.len(), 1);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_update_an_existing_element_on_assignment(pool: SqlitePool) {
        let state = app_state(pool.clone());

        let prototype_id = insert_prototype(&pool).await;

        let formation = create_train_formation_inner(
            &state,
            CreateTrainFormationArgs {
                name: "Assign Element Test Formation".to_string(),
                category_id: None,
                start_year: None,
                end_year: None,
                epoch: None,
                notes: None,
                route: TrainRoute::default(),
            },
        )
        .await
        .expect("create formation should succeed");

        let element = add_formation_element_inner(
            &state,
            formation.id,
            AddFormationElementArgs {
                prototype_id,
                owned_rolling_stock_id: None,
                match_rule: None,
                count: None,
                position: None,
            },
            Language::English,
        )
        .await
        .expect("add element should succeed")
        .remove(0);

        let assigned = assign_rolling_stock_to_element_inner(
            &state,
            element.id.clone(),
            AssignRollingStockToElementArgs {
                owned_rolling_stock_id: None,
            },
            Language::English,
        )
        .await
        .expect("assign rolling stock should succeed");

        assert_eq!(assigned.id, element.id);
        assert!(assigned.owned_rolling_stock_id.is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_empty_reorder_list(pool: SqlitePool) {
        let state = app_state(pool);
        let args = ReorderFormationElementsArgs {
            element_ids: vec![],
        };
        let result = reorder_formation_elements_inner(
            &state,
            "some-id".to_string(),
            args,
            Language::English,
        )
        .await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_out_of_range_override(pool: SqlitePool) {
        let state = app_state(pool);
        let args = SetTractionOverrideArgs {
            traction_override: 2, // Valid range: -1..=1
        };
        let result = set_traction_override_inner(
            &state,
            "some-element-id".to_string(),
            args,
            Language::English,
        )
        .await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_a_negative_override(pool: SqlitePool) {
        let state = app_state(pool);
        let args = SetTractionOverrideArgs {
            traction_override: -2, // Valid range: -1..=1
        };
        let result = set_traction_override_inner(
            &state,
            "some-element-id".to_string(),
            args,
            Language::English,
        )
        .await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_a_validation_error_for_an_empty_category_name(pool: SqlitePool) {
        let state = app_state(pool);
        let args = CreateFormationCategoryArgs {
            name: String::new(),
        };
        let result = create_formation_category_inner(&state, args).await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "Expected ValidationError, got: {:?}",
            result
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_return_a_validation_error_for_a_valid_category_name(pool: SqlitePool) {
        let state = app_state(pool);
        let args = CreateFormationCategoryArgs {
            name: "Intercity".to_string(),
        };
        let result = create_formation_category_inner(&state, args).await;
        assert!(
            !matches!(result, Err(CommandError::ValidationError { .. })),
            "Did not expect ValidationError, got: {:?}",
            result
        );
    }

    async fn category(state: &AppState, name: &str) -> Result<FormationCategoryView, CommandError> {
        create_formation_category_inner(state, CreateFormationCategoryArgs { name: name.into() })
            .await
    }

    async fn rename(state: &AppState, id: &str, name: &str) -> Result<String, CommandError> {
        let args = RenameFormationCategoryArgs { name: name.into() };
        rename_formation_category_inner(state, id.into(), args)
            .await
            .map(|category| category.name)
    }

    fn refusal<T: std::fmt::Debug>(result: Result<T, CommandError>) -> RefusalReason {
        match result {
            Err(CommandError::BusinessRule { reason, .. }) => reason,
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_rename_and_delete_a_category_of_the_user(pool: SqlitePool) {
        let state = app_state(pool);
        let night = category(&state, "  Night ").await.expect("create");
        assert_eq!((night.name.as_str(), night.is_custom), ("Night", true));

        // The case of its own name can change
        assert_eq!(rename(&state, &night.id, "NIGHT").await.unwrap(), "NIGHT");
        delete_formation_category_inner(&state, night.id.clone())
            .await
            .expect("delete");

        let left = get_formation_categories_inner(&state).await.expect("list");
        assert!(left.is_empty(), "{left:?}");
        assert!(matches!(
            rename(&state, &night.id, "Night").await,
            Err(CommandError::NotFound { .. })
        ));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_the_name_of_another_category(pool: SqlitePool) {
        let state = app_state(pool);
        let night = category(&state, "Notte È").await.expect("create");
        let day = category(&state, "Day").await.expect("create");

        assert_eq!(
            refusal(category(&state, "notte è").await),
            RefusalReason::DuplicateName
        );
        assert_eq!(
            refusal(rename(&state, &day.id, &night.name).await),
            RefusalReason::DuplicateName
        );
        assert!(matches!(
            category(&state, "   ").await,
            Err(CommandError::ValidationError { .. })
        ));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_change_a_category_that_comes_with_the_app(pool: SqlitePool) {
        sqlx::raw_sql("INSERT INTO formation_categories (id, name) VALUES ('built-in', 'Express')")
            .execute(&pool)
            .await
            .expect("insert");
        let state = app_state(pool);

        assert_eq!(
            refusal(rename(&state, "built-in", "Fast").await),
            RefusalReason::Protected
        );
        assert_eq!(
            refusal(delete_formation_category_inner(&state, "built-in".into()).await),
            RefusalReason::Protected
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_delete_a_category_that_a_formation_has(pool: SqlitePool) {
        let state = app_state(pool);
        let night = category(&state, "Night").await.expect("create");
        let args = CreateTrainFormationArgs {
            name: "T1".to_string(),
            category_id: Some(night.id.clone()),
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
        };
        create_train_formation_inner(&state, args)
            .await
            .expect("create");

        assert_eq!(
            refusal(delete_formation_category_inner(&state, night.id.clone()).await),
            RefusalReason::InUse
        );
        rename(&state, &night.id, "Overnight")
            .await
            .expect("rename");

        let formations = get_train_formations_inner(&state).await.expect("list");
        let listed = formations[0].category.as_ref().expect("category");
        assert_eq!(
            (listed.name.as_str(), listed.is_custom),
            ("Overnight", true)
        );
    }

    /// A place that can't take the model must not cost the model the place it has.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_old_slot_when_a_move_is_refused(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let loco = insert_vehicle(&pool).await;

        let mut slots = Vec::new();
        for name in ["Old", "New"] {
            let formation = create_train_formation_inner(
                &state,
                CreateTrainFormationArgs {
                    name: name.into(),
                    category_id: None,
                    start_year: None,
                    end_year: None,
                    epoch: None,
                    notes: None,
                    route: TrainRoute::default(),
                },
            )
            .await
            .expect("create the formation");
            for prototype_id in [loco.as_str(), "coach"] {
                let slot = add_formation_element_inner(
                    &state,
                    formation.id.clone(),
                    AddFormationElementArgs {
                        prototype_id: prototype_id.into(),
                        owned_rolling_stock_id: None,
                        match_rule: None,
                        count: None,
                        position: None,
                    },
                    Language::English,
                )
                .await
                .expect("add the slot")
                .remove(0);
                slots.push(slot.id);
            }
        }
        let (old_loco, new_loco, new_coach) = (&slots[0], &slots[2], &slots[3]);
        let move_to = async |slot: &str| {
            move_rolling_stock_to_element_inner(
                &state,
                slot.into(),
                MoveRollingStockToElementArgs {
                    owned_rolling_stock_id: "ors".into(),
                },
                Language::English,
            )
            .await
        };
        let users = async || {
            get_formation_usages_inner(&state)
                .await
                .expect("list the usages")
                .into_iter()
                .map(|usage| usage.formation_name)
                .collect::<Vec<_>>()
        };

        move_to(old_loco).await.expect("a free model");
        assert_eq!(users().await, ["Old"]);

        assert!(move_to(new_coach).await.is_err());
        assert_eq!(users().await, ["Old"]);

        move_to(new_loco).await.expect("move");
        assert_eq!(users().await, ["New"]);
    }

    fn args_named(name: &str) -> CreateTrainFormationArgs {
        CreateTrainFormationArgs {
            name: name.into(),
            category_id: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
        }
    }

    fn renamed(name: Option<&str>) -> UpdateTrainFormationArgs {
        UpdateTrainFormationArgs {
            name: name.map(Into::into),
            category_id: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: Some("Edited".into()),
            route: TrainRoute::default(),
        }
    }

    fn is_name_taken(result: &Result<TrainFormationView, CommandError>) -> bool {
        matches!(
            result,
            Err(CommandError::BusinessRule {
                reason: RefusalReason::DuplicateName,
                ..
            })
        )
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_a_name_that_differs_only_in_case(pool: SqlitePool) {
        let state = app_state(pool);
        let first = create_train_formation_inner(&state, args_named("Città T1"))
            .await
            .expect("create");
        let other = create_train_formation_inner(&state, args_named("Other"))
            .await
            .expect("create another");

        let result = create_train_formation_inner(&state, args_named("CITTÀ t1 ")).await;
        assert!(is_name_taken(&result), "{result:?}");
        let result =
            update_train_formation_inner(&state, other.id, renamed(Some("città t1"))).await;
        assert!(is_name_taken(&result), "{result:?}");

        // Only its own case changes
        let result = update_train_formation_inner(&state, first.id, renamed(Some("CITTÀ T1")))
            .await
            .expect("rename");
        assert_eq!(result.name, "CITTÀ T1");
    }

    /// Nothing renames or deletes them; each can be edited, and renamed to a free name.
    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_stored_formations_whose_names_differ_only_in_case(pool: SqlitePool) {
        sqlx::raw_sql("INSERT INTO train_formations (id, name) VALUES ('a', 'T1'), ('b', 't1')")
            .execute(&pool)
            .await
            .expect("insert");
        let state = app_state(pool);

        for (id, name) in [("a", "T1"), ("b", "t1")] {
            // The drawer sends the name also when it didn't change
            let result = update_train_formation_inner(&state, id.into(), renamed(Some(name)))
                .await
                .expect("edit");
            assert_eq!(result.name, name);
        }
        let result = update_train_formation_inner(&state, "a".into(), renamed(Some("t1"))).await;
        assert!(is_name_taken(&result), "{result:?}");
        update_train_formation_inner(&state, "b".into(), renamed(Some("T2")))
            .await
            .expect("rename to a free name");
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_an_epoch_that_does_not_exist(pool: SqlitePool) {
        let state = app_state(pool);
        let result = create_train_formation_inner(
            &state,
            CreateTrainFormationArgs {
                epoch: Some("banana".into()),
                ..args_named("IC 700")
            },
        )
        .await;
        assert!(
            matches!(result, Err(CommandError::ValidationError { .. })),
            "{result:?}"
        );
    }

    /// Adds places to a formation, and returns their IDs.
    async fn add_places(
        state: &AppState,
        formation_id: &str,
        args: AddFormationElementArgs,
    ) -> Result<Vec<String>, CommandError> {
        let added =
            add_formation_element_inner(state, formation_id.into(), args, Language::English)
                .await?;
        Ok(added.into_iter().map(|element| element.id).collect())
    }

    fn places_of(prototype_id: &str) -> AddFormationElementArgs {
        AddFormationElementArgs {
            prototype_id: prototype_id.into(),
            owned_rolling_stock_id: None,
            match_rule: None,
            count: None,
            position: None,
        }
    }

    async fn detail_of(state: &AppState, id: &str) -> TrainFormationDetail {
        get_train_formation_inner(state, id.into(), Language::English)
            .await
            .expect("read the formation")
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_add_several_places_at_a_position(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let loco = insert_vehicle(&pool).await;
        let id = create_train_formation_inner(&state, args_named("IC 700"))
            .await
            .expect("create")
            .id;
        let mut expected = add_places(&state, &id, places_of("coach"))
            .await
            .expect("add");
        expected.extend(
            add_places(&state, &id, places_of("coach"))
                .await
                .expect("add at the end"),
        );

        let args = AddFormationElementArgs {
            owned_rolling_stock_id: Some("ors".into()),
            count: Some(3),
            position: Some(1),
            ..places_of(&loco)
        };
        let added = add_places(&state, &id, args.clone())
            .await
            .expect("add three");
        assert_eq!(added.len(), 3);
        expected.splice(1..1, added);

        let elements = detail_of(&state, &id).await.elements;
        let ids: Vec<_> = elements.iter().map(|e| e.id.clone()).collect();
        assert_eq!(ids, expected);
        let positions: Vec<_> = elements.iter().map(|e| e.position_order).collect();
        assert_eq!(positions, [0, 1, 2, 3, 4]);
        // The model has one of the places only
        let models: Vec<_> = elements
            .iter()
            .map(|e| e.owned_rolling_stock_id.as_deref())
            .collect();
        assert_eq!(models, [None, Some("ors"), None, None, None]);

        assert!(add_places(&state, &id, args).await.is_err());
        for count in [0, 51] {
            let args = AddFormationElementArgs {
                count: Some(count),
                ..places_of("coach")
            };
            let result = add_places(&state, &id, args).await;
            assert!(
                matches!(result, Err(CommandError::ValidationError { .. })),
                "{result:?}"
            );
        }
        assert_eq!(detail_of(&state, &id).await.elements.len(), 5);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_duplicate_a_formation_under_a_free_name(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let loco = insert_vehicle(&pool).await;
        let args = CreateTrainFormationArgs {
            start_year: Year::try_from(1974).ok(),
            epoch: Some("IV".into()),
            notes: Some("Classic".into()),
            route: TrainRoute {
                origin: Some(" Milano ".into()),
                destination: Some("  ".into()),
                train_number: Some("TEE 57".into()),
            },
            ..args_named("Gottardo")
        };
        let id = create_train_formation_inner(&state, args)
            .await
            .expect("create")
            .id;
        let args = AddFormationElementArgs {
            owned_rolling_stock_id: Some("ors".into()),
            ..places_of(&loco)
        };
        let engine = add_places(&state, &id, args)
            .await
            .expect("add the engine")
            .remove(0);
        add_places(&state, &id, places_of("coach"))
            .await
            .expect("add the coach");
        set_place_details_inner(
            &state,
            engine.clone(),
            SetPlaceDetailsArgs {
                service_level: None,
                livery_id: None,
                road_number: Some("E.444.005".into()),
                note: None,
                evidence: None,
            },
            Language::English,
        )
        .await
        .expect("describe the engine");

        for (with_models, name) in [(true, "Gottardo (2)"), (false, "Gottardo (3)")] {
            let copy = duplicate_train_formation_inner(
                &state,
                id.clone(),
                DuplicateTrainFormationArgs { with_models },
            )
            .await
            .expect("duplicate");
            assert_eq!(copy.name, name);

            let copy = detail_of(&state, &copy.id).await;
            assert_eq!(copy.start_year, Some(1974));
            assert_eq!(copy.epoch.as_deref(), Some("IV"));
            assert_eq!(copy.notes.as_deref(), Some("Classic"));
            assert_eq!(
                copy.route,
                TrainRoute {
                    origin: Some("Milano".into()),
                    destination: None,
                    train_number: Some("TEE 57".into()),
                }
            );
            assert_eq!(copy.elements.len(), 2);
            let place = &copy.elements[0];
            assert_ne!(place.id, engine);
            assert_eq!(place.details.road_number.as_deref(), Some("E.444.005"));
            assert_eq!(place.assigned_vehicle.is_some(), with_models);
        }

        // The original keeps its own places and its model
        let original = detail_of(&state, &id).await;
        assert_eq!(original.elements.len(), 2);
        assert!(original.elements[0].assigned_vehicle.is_some());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_undo_the_removal_of_a_place(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let loco = insert_vehicle(&pool).await;
        let id = create_train_formation_inner(&state, args_named("IC 700"))
            .await
            .expect("create")
            .id;
        add_places(&state, &id, places_of("coach"))
            .await
            .expect("add");
        let args = AddFormationElementArgs {
            owned_rolling_stock_id: Some("ors".into()),
            ..places_of(&loco)
        };
        let engine = add_places(&state, &id, args).await.expect("add").remove(0);
        add_places(&state, &id, places_of("coach"))
            .await
            .expect("add");
        set_place_details_inner(
            &state,
            engine.clone(),
            SetPlaceDetailsArgs {
                service_level: None,
                livery_id: None,
                road_number: Some("E.444.005".into()),
                note: Some("From a photo".into()),
                evidence: Some(Evidence::Documented),
            },
            Language::English,
        )
        .await
        .expect("describe the engine");
        set_traction_override_inner(
            &state,
            engine.clone(),
            SetTractionOverrideArgs {
                traction_override: -1,
            },
            Language::English,
        )
        .await
        .expect("change the traction");
        let before = detail_of(&state, &id).await;

        let removed = remove_formation_element_inner(&state, engine)
            .await
            .expect("remove");
        assert_eq!(detail_of(&state, &id).await.elements.len(), 2);

        // It travels through the interface and back
        let json = serde_json::to_string(&removed).expect("serialize");
        let removed = serde_json::from_str(&json).expect("deserialize");
        let restored = restore_formation_element_inner(&state, removed, Language::English)
            .await
            .expect("restore");
        assert_eq!(restored.position_order, 1);
        let vehicle = restored.assigned_vehicle.expect("the model is back");
        assert_eq!(vehicle.epoch.as_deref(), Some("IV"));

        let after = detail_of(&state, &id).await;
        assert_eq!(format!("{after:?}"), format!("{before:?}"));
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_route_and_the_loads_in_a_copy(pool: SqlitePool) {
        let state = app_state(pool.clone());
        insert_vehicle(&pool).await;
        sqlx::query(
            "UPDATE prototypes SET specification_type = 'FREIGHT_CAR', family_code = 'Sgns' WHERE id = 'coach'",
        )
            .execute(&pool)
            .await
            .expect("make it a wagon");
        let route = TrainRoute {
            origin: Some("Genova".into()),
            destination: Some("Basel".into()),
            train_number: Some("43012".into()),
        };
        let args = CreateTrainFormationArgs {
            route: route.clone(),
            ..args_named("Containers")
        };
        let id = create_train_formation_inner(&state, args)
            .await
            .expect("create")
            .id;
        let wagon = add_places(&state, &id, places_of("coach"))
            .await
            .expect("add")
            .remove(0);
        let loads = vec![
            WagonLoad {
                size: ContainerSize::Feet40,
                livery: Some("Maersk".into()),
                quantity: 1,
            },
            WagonLoad {
                size: ContainerSize::Feet20,
                livery: None,
                quantity: 2,
            },
        ];
        let args = SetWagonLoadsArgs {
            loads: loads
                .iter()
                .cloned()
                .map(|load| WagonLoadArgs {
                    size: load.size,
                    livery: load.livery,
                    quantity: load.quantity,
                })
                .collect(),
        };
        set_wagon_loads_inner(&state, wagon.clone(), args, Language::English)
            .await
            .expect("load the wagon");
        set_match_rule_inner(
            &state,
            wagon.clone(),
            SetMatchRuleArgs {
                match_rule: MatchRule::Family,
            },
            Language::English,
        )
        .await
        .expect("accept the family");
        set_place_details_inner(
            &state,
            wagon.clone(),
            SetPlaceDetailsArgs {
                service_level: None,
                livery_id: None,
                road_number: Some("4505 123".into()),
                note: None,
                evidence: None,
            },
            Language::English,
        )
        .await
        .expect("describe the wagon");

        let copy = duplicate_train_formation_inner(
            &state,
            id.clone(),
            DuplicateTrainFormationArgs { with_models: false },
        )
        .await
        .expect("duplicate");
        let mut copy = detail_of(&state, &copy.id).await;
        assert_eq!(copy.route, route);
        let copied = copy.elements.remove(0);
        assert_eq!(copied.loads, loads);
        assert_eq!(copied.match_rule, MatchRule::Family);
        assert_eq!(copied.details.road_number.as_deref(), Some("4505 123"));

        let original = detail_of(&state, &id).await.elements.remove(0);
        assert_eq!(original.loads, loads);
        let removed = remove_formation_element_inner(&state, wagon)
            .await
            .expect("remove");
        let json = serde_json::to_string(&removed).expect("serialize");
        let removed = serde_json::from_str(&json).expect("deserialize");
        restore_formation_element_inner(&state, removed, Language::English)
            .await
            .expect("restore");
        let restored = detail_of(&state, &id).await.elements.remove(0);
        assert_eq!(format!("{restored:?}"), format!("{original:?}"));
    }

    fn source(title: &str, link: Option<&str>) -> SourceContent {
        SourceContent {
            title: title.into(),
            link: link.map(Into::into),
            note: None,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_keep_the_sources_of_a_formation(pool: SqlitePool) {
        let state = app_state(pool);
        let id = create_train_formation_inner(&state, args_named("Gottardo"))
            .await
            .expect("create")
            .id;
        let page = source("Page", Some("https://example.org/tee"));
        for args in [source("Book", None), page.clone(), source("Photo", None)] {
            add_formation_source_inner(&state, id.clone(), args)
                .await
                .expect("add a source");
        }
        let sources = detail_of(&state, &id).await.sources;

        delete_formation_source_inner(&state, sources[0].id.clone())
            .await
            .expect("delete the first");
        update_formation_source_inner(&state, sources[2].id.clone(), source(" Slide ", None))
            .await
            .expect("change the last");
        let copy = duplicate_train_formation_inner(
            &state,
            id.clone(),
            DuplicateTrainFormationArgs { with_models: false },
        )
        .await
        .expect("duplicate");

        for id in [&id, &copy.id] {
            let sources = detail_of(&state, id).await.sources;
            let contents: Vec<_> = sources.into_iter().map(|source| source.content).collect();
            assert_eq!(contents, [page.clone(), source("Slide", None)]);
        }
        let mut uow = state.unit_of_work().await.expect("unit of work");
        let address = GetSourceAddressUseCase::execute(&mut uow, sources[1].id.clone()).await;
        assert_eq!(
            address.expect("an address").as_str(),
            "https://example.org/tee"
        );
        let without_link = GetSourceAddressUseCase::execute(&mut uow, sources[2].id.clone()).await;
        assert!(without_link.is_err());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_refuse_a_source_with_a_link_to_a_file(pool: SqlitePool) {
        let state = app_state(pool);
        let id = create_train_formation_inner(&state, args_named("Gottardo"))
            .await
            .expect("create")
            .id;
        let args = source("Scan", Some("file:///home/scan.pdf"));
        assert!(
            add_formation_source_inner(&state, id.clone(), args)
                .await
                .is_err()
        );
        assert_eq!(detail_of(&state, &id).await.sources, []);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_not_find_a_source_that_does_not_exist(pool: SqlitePool) {
        let state = app_state(pool);
        let deleted = delete_formation_source_inner(&state, "gone".into()).await;
        assert!(
            matches!(deleted, Err(CommandError::NotFound { .. })),
            "{deleted:?}"
        );
        let added = add_formation_source_inner(&state, "gone".into(), source("Book", None)).await;
        assert!(
            matches!(added, Err(CommandError::NotFound { .. })),
            "{added:?}"
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_group_the_places_without_a_model(pool: SqlitePool) {
        let state = app_state(pool.clone());
        let loco = insert_vehicle(&pool).await;
        sqlx::raw_sql(
            "UPDATE prototypes SET family_code = 'UIC-X' WHERE id = 'coach';
             INSERT INTO prototypes
               (id, railway_company_id, series_code, specification_type, is_motorized, family_code)
             VALUES ('van', 'trn:railway-company:test-co', 'VAN', 'PASSENGER_CAR', 0, 'UIC-X');",
        )
        .execute(&pool)
        .await
        .expect("a family of coaches");
        let of_family = |id: &str| AddFormationElementArgs {
            match_rule: Some(MatchRule::Family),
            ..places_of(id)
        };
        let owned = AddFormationElementArgs {
            owned_rolling_stock_id: Some("ors".into()),
            ..places_of(&loco)
        };
        let trains = [
            ("B", vec![owned, of_family("coach"), of_family("van")]),
            (
                "A",
                vec![places_of(&loco), of_family("coach"), places_of("coach")],
            ),
        ];
        for (name, places) in trains {
            let id = create_train_formation_inner(&state, args_named(name))
                .await
                .expect("create")
                .id;
            for place in places {
                add_places(&state, &id, place).await.expect("add a place");
            }
        }
        let missing = async || {
            get_missing_models_inner(&state, Language::English)
                .await
                .expect("missing models")
                .into_iter()
                .map(|group| {
                    let series: Vec<_> = group
                        .prototypes
                        .into_iter()
                        .map(|p| p.series_code)
                        .collect();
                    let trains: Vec<_> = group
                        .formations
                        .into_iter()
                        .map(|train| format!("{} {}", train.formation_name, train.count))
                        .collect();
                    (
                        series.join("+"),
                        group.match_rule,
                        group.count,
                        trains.join(", "),
                    )
                })
                .collect::<Vec<_>>()
        };
        let row = |series: &str, rule, count, trains: &str| {
            (series.to_string(), rule, count, trains.to_string())
        };

        assert_eq!(
            missing().await,
            [
                row("COACH+VAN", MatchRule::Family, 3, "A 1, B 2"),
                row("TEST-LOC", MatchRule::Prototype, 1, "A 1"),
                row("COACH", MatchRule::Prototype, 1, "A 1"),
            ]
        );

        // A sold model leaves its place empty
        sqlx::raw_sql("UPDATE collection_items SET removed_date = '2024-02-01'")
            .execute(&pool)
            .await
            .expect("sell the locomotive");
        assert_eq!(
            missing().await[1],
            row("TEST-LOC", MatchRule::Prototype, 2, "A 1, B 1")
        );
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_offer_a_van_for_a_freight_place_as_a_substitute(pool: SqlitePool) {
        let state = app_state(pool.clone());
        insert_vehicle(&pool).await;
        sqlx::raw_sql(
            "INSERT INTO prototypes
               (id, railway_company_id, series_code, specification_type, freight_car_type,
                is_motorized)
             VALUES ('wagon', 'trn:railway-company:test-co', 'WAGON', 'FREIGHT_CAR',
                     'GONDOLA', 0);
             UPDATE prototypes SET passenger_car_type = 'BAGGAGE_CAR' WHERE id = 'coach';
             UPDATE rolling_stocks SET prototype_id = 'coach' WHERE id = 'rs';",
        )
        .execute(&pool)
        .await
        .expect("a wagon and a van");
        let id = create_train_formation_inner(&state, args_named("Freight"))
            .await
            .expect("create")
            .id;
        let place = add_places(&state, &id, places_of("wagon"))
            .await
            .expect("add the wagon")
            .remove(0);

        let candidates = get_formation_candidates_inner(&state, place.clone(), Language::English)
            .await
            .expect("candidates");
        let outcomes: Vec<_> = candidates
            .iter()
            .map(|candidate| {
                let comparison = &candidate.comparison;
                (
                    candidate.owned_rolling_stock_id.as_str(),
                    comparison.outcome,
                )
            })
            .collect();
        assert_eq!(outcomes, [("ors", MatchOutcome::Substitute)]);

        let args = AssignRollingStockToElementArgs {
            owned_rolling_stock_id: Some("ors".into()),
        };
        let assigned =
            assign_rolling_stock_to_element_inner(&state, place, args, Language::English)
                .await
                .expect("assign the van");
        let vehicle = assigned.assigned_vehicle.expect("the van");
        assert_eq!(vehicle.comparison.outcome, MatchOutcome::Substitute);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_count_a_place_with_a_wagon_for_a_coach_as_filled(pool: SqlitePool) {
        let state = app_state(pool.clone());
        insert_vehicle(&pool).await;
        // Of the same series, and without a type: only the kind tells that it is another vehicle
        sqlx::raw_sql(
            "INSERT INTO prototypes
               (id, railway_company_id, series_code, specification_type, is_motorized)
             VALUES ('wagon', 'trn:railway-company:test-co', 'COACH', 'FREIGHT_CAR', 0);
             UPDATE rolling_stocks SET prototype_id = 'wagon' WHERE id = 'rs';",
        )
        .execute(&pool)
        .await
        .expect("a wagon");
        let id = create_train_formation_inner(&state, args_named("Express"))
            .await
            .expect("create")
            .id;
        let place = add_places(&state, &id, places_of("coach"))
            .await
            .expect("add the coach")
            .remove(0);
        let missing = get_missing_models_inner(&state, Language::English)
            .await
            .expect("missing models");
        assert_eq!(missing.len(), 1);

        let candidates = get_formation_candidates_inner(&state, place.clone(), Language::English)
            .await
            .expect("candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].comparison.outcome, MatchOutcome::Substitute);

        let args = AssignRollingStockToElementArgs {
            owned_rolling_stock_id: Some("ors".into()),
        };
        let assigned =
            assign_rolling_stock_to_element_inner(&state, place, args, Language::English)
                .await
                .expect("assign the wagon");
        let vehicle = assigned.assigned_vehicle.expect("the wagon");
        assert_eq!(vehicle.comparison.outcome, MatchOutcome::Substitute);

        let missing = get_missing_models_inner(&state, Language::English)
            .await
            .expect("missing models");
        assert_eq!(missing.len(), 0);
        let summaries = get_train_formations_inner(&state).await.expect("the list");
        assert_eq!(
            (summaries[0].element_count, summaries[0].owned_count),
            (1, 1)
        );
    }
}
