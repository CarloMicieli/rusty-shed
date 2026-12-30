use crate::app_uow::AppUnitOfWork;
use crate::core::infrastructure::error::CommandError;

use crate::media::domain::ImageKind;
use crate::media::interface::command_handlers::discard_product_image;
use crate::publications::application::{
    CreatePublicationUseCase, DeletePublicationUseCase, RenameMagazineSeriesUseCase,
    SetPublicationOwnershipUseCase, SetPublicationPurchaseUseCase, UpdatePublicationUseCase,
};
use crate::publications::domain::{PublicationId, PublicationPurchase};
use crate::publications::interface::command_args::{
    CreatePublicationArgs, PublicationArgs, RenameMagazineSeriesArgs, SetPublicationOwnershipArgs,
    SetPublicationPurchaseArgs,
};
use crate::purchases::application::{PurchaseQuote, ValuePurchase};
use crate::purchases::domain::{PurchaseKind, PurchaseValuesUowExt};
use crate::sellers::application::favourite_frequent_seller::FavouriteFrequentSeller;
use crate::state::AppState;
use garde::Validate;
use tracing::info;

pub async fn create_publication_inner(
    state: &AppState,
    input: CreatePublicationArgs,
) -> Result<PublicationId, CommandError> {
    info!("create_publication");
    input.validate()?;
    let purchase = match input.purchase {
        Some(purchase) => {
            let quote = state
                .pricing()
                .quote_change(None, purchase.price.currency, purchase.purchase_date)
                .await?;
            Some((purchase, quote))
        }
        None => None,
    };
    let mut unit_of_work = state.unit_of_work().await?;
    let id = CreatePublicationUseCase::execute(
        &mut unit_of_work,
        input.publication.into(),
        input.ownership,
    )
    .await?;
    if let Some((purchase, quote)) = purchase {
        save_purchase(&mut unit_of_work, &id, purchase, &quote).await?;
    }
    unit_of_work.commit().await?;
    Ok(id)
}

async fn save_purchase(
    unit_of_work: &mut Box<dyn AppUnitOfWork>,
    id: &PublicationId,
    purchase: PublicationPurchase,
    quote: &PurchaseQuote,
) -> Result<(), CommandError> {
    let seller_id = purchase.seller_id.clone();
    SetPublicationPurchaseUseCase::execute(unit_of_work, id, Some(purchase)).await?;
    ValuePurchase::execute(unit_of_work, PurchaseKind::Publication, id.as_ref(), quote).await?;
    FavouriteFrequentSeller::execute(unit_of_work, seller_id.as_ref()).await?;
    Ok(())
}

/// Add a book or a magazine issue and return its id.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn create_publication(
    state: tauri::State<'_, AppState>,
    input: CreatePublicationArgs,
) -> Result<PublicationId, CommandError> {
    create_publication_inner(&state, input).await
}

pub async fn update_publication_inner(
    state: &AppState,
    id: PublicationId,
    input: PublicationArgs,
) -> Result<(), CommandError> {
    info!("update_publication");
    let mut unit_of_work = state.unit_of_work().await?;
    UpdatePublicationUseCase::execute(&mut unit_of_work, id, input.into()).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Change the metadata of a publication; its id and ownership stay the same.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn update_publication(
    state: tauri::State<'_, AppState>,
    id: PublicationId,
    input: PublicationArgs,
) -> Result<(), CommandError> {
    update_publication_inner(&state, id, input).await
}

pub async fn delete_publication_inner(
    state: &AppState,
    id: PublicationId,
) -> Result<(), CommandError> {
    info!("delete_publication");
    let mut unit_of_work = state.unit_of_work().await?;
    DeletePublicationUseCase::execute(&mut unit_of_work, &id).await?;
    unit_of_work.commit().await?;
    discard_product_image(state, &ImageKind::Publication(id)).await;
    Ok(())
}

/// Delete a publication with its cover.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn delete_publication(
    state: tauri::State<'_, AppState>,
    id: PublicationId,
) -> Result<(), CommandError> {
    delete_publication_inner(&state, id).await
}

pub async fn set_publication_ownership_inner(
    state: &AppState,
    input: SetPublicationOwnershipArgs,
) -> Result<(), CommandError> {
    info!("set_publication_ownership");
    let mut unit_of_work = state.unit_of_work().await?;
    SetPublicationOwnershipUseCase::execute(&mut unit_of_work, &input.id, input.ownership).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Mark a publication as owned, wanted or neither.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_publication_ownership(
    state: tauri::State<'_, AppState>,
    input: SetPublicationOwnershipArgs,
) -> Result<(), CommandError> {
    set_publication_ownership_inner(&state, input).await
}

pub async fn set_publication_purchase_inner(
    state: &AppState,
    input: SetPublicationPurchaseArgs,
) -> Result<(), CommandError> {
    info!("set_publication_purchase");
    input.validate()?;
    let Some(purchase) = input.purchase else {
        let mut unit_of_work = state.unit_of_work().await?;
        SetPublicationPurchaseUseCase::execute(&mut unit_of_work, &input.id, None).await?;
        unit_of_work.commit().await?;
        return Ok(());
    };
    let current = state
        .read_session()
        .await?
        .purchase_values_repo()
        .find(PurchaseKind::Publication, input.id.as_ref())
        .await?;
    let quote = state
        .pricing()
        .quote_change(
            current.as_ref(),
            purchase.price.currency,
            purchase.purchase_date,
        )
        .await?;
    let mut unit_of_work = state.unit_of_work().await?;
    save_purchase(&mut unit_of_work, &input.id, purchase, &quote).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Correct the purchase of an owned publication, or remove it.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn set_publication_purchase(
    state: tauri::State<'_, AppState>,
    input: SetPublicationPurchaseArgs,
) -> Result<(), CommandError> {
    set_publication_purchase_inner(&state, input).await
}

pub async fn rename_magazine_series_inner(
    state: &AppState,
    input: RenameMagazineSeriesArgs,
) -> Result<(), CommandError> {
    info!("rename_magazine_series");
    let mut unit_of_work = state.unit_of_work().await?;
    RenameMagazineSeriesUseCase::execute(&mut unit_of_work, input.id, &input.new_name).await?;
    unit_of_work.commit().await?;
    Ok(())
}

/// Rename a magazine.
#[tauri::command]
#[tracing::instrument(level = "info", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
pub async fn rename_magazine_series(
    state: tauri::State<'_, AppState>,
    input: RenameMagazineSeriesArgs,
) -> Result<(), CommandError> {
    rename_magazine_series_inner(&state, input).await
}
