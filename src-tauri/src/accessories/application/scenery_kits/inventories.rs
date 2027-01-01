use super::inputs::{NewSceneryInventoryInput, SceneryPurchaseInput};
use crate::accessories::application::InventoryChoice;
use crate::accessories::domain::scenery_kits::views::{
    SceneryInventoryListItem, SceneryInventoryView,
};
use crate::accessories::domain::scenery_kits::{
    SceneryId, SceneryInventory, SceneryInventoryId, SceneryInventoryRepository,
    SceneryInventoryUowExt, SceneryPurchaseId,
};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{IdProvider, Language};

async fn load(
    repo: &mut dyn SceneryInventoryRepository,
    id: &SceneryInventoryId,
) -> Result<SceneryInventory, DomainError> {
    repo.find_by_id(id).await?.ok_or_else(|| not_found(id))
}

fn not_found(id: &SceneryInventoryId) -> DomainError {
    DomainError::not_found("Scenery inventory", id.to_string())
}

/// Use case to create an empty scenery inventory.
pub struct CreateSceneryInventoryUseCase;

impl CreateSceneryInventoryUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        input: NewSceneryInventoryInput,
    ) -> Result<SceneryInventoryId, DomainError>
    where
        U: SceneryInventoryUowExt,
        P: IdProvider<SceneryInventoryId>,
    {
        let mut inventory =
            SceneryInventory::new(id_provider.next_id(), &input.name, input.description)?;
        unit_of_work
            .scenery_inventories_repo()
            .save(&mut inventory)
            .await?;
        Ok(inventory.id)
    }
}

/// Use case to find the inventory that scenery goes to, creating the first one when it is needed.
pub struct ChooseSceneryInventoryUseCase;

impl ChooseSceneryInventoryUseCase {
    /// Runs in the transaction of what is added, so that a failure leaves no empty inventory.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        choice: InventoryChoice<SceneryInventoryId>,
    ) -> Result<SceneryInventoryId, DomainError>
    where
        U: SceneryInventoryUowExt,
        P: IdProvider<SceneryInventoryId>,
    {
        let name = match choice {
            InventoryChoice::Existing(id) => return Ok(id),
            InventoryChoice::Default { name } => name,
        };
        let mut repo = unit_of_work.scenery_inventories_repo();
        if let Some(inventory) = repo.find_all_summaries().await?.into_iter().next() {
            return Ok(inventory.id);
        }
        let mut inventory = SceneryInventory::new(id_provider.next_id(), &name, None)?;
        repo.save(&mut inventory).await?;
        Ok(inventory.id)
    }
}

/// Use case to rename a scenery inventory.
pub struct RenameSceneryInventoryUseCase;

impl RenameSceneryInventoryUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryInventoryId,
        new_name: &str,
    ) -> Result<(), DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        let mut repo = unit_of_work.scenery_inventories_repo();
        let mut inventory = load(repo.as_mut(), id).await?;
        inventory.rename(new_name)?;
        repo.save(&mut inventory).await
    }
}

/// Use case to delete a scenery inventory with its stock and purchases.
pub struct DeleteSceneryInventoryUseCase;

impl DeleteSceneryInventoryUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryInventoryId,
    ) -> Result<(), DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        match unit_of_work.scenery_inventories_repo().delete(id).await? {
            true => Ok(()),
            false => Err(not_found(id)),
        }
    }
}

/// Use case to set the stock of a product; zero takes it out of the inventory.
pub struct SetSceneryItemQuantityUseCase;

impl SetSceneryItemQuantityUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryInventoryId,
        scenery_id: SceneryId,
        quantity: i64,
    ) -> Result<(), DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        let mut repo = unit_of_work.scenery_inventories_repo();
        let mut inventory = load(repo.as_mut(), id).await?;
        inventory.set_item_quantity(scenery_id, quantity)?;
        repo.save(&mut inventory).await
    }
}

/// Use case to add units of a product to the stock, without a purchase.
pub struct AddSceneryItemUseCase;

impl AddSceneryItemUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryInventoryId,
        scenery_id: SceneryId,
        quantity: i64,
    ) -> Result<(), DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        let mut repo = unit_of_work.scenery_inventories_repo();
        let mut inventory = load(repo.as_mut(), id).await?;
        inventory.add_item(scenery_id, quantity)?;
        repo.save(&mut inventory).await
    }
}

/// Use case to register a purchase and add its units to the stock.
pub struct AddSceneryPurchaseUseCase;

impl AddSceneryPurchaseUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U, P>(
        unit_of_work: &mut U,
        id_provider: P,
        id: &SceneryInventoryId,
        input: SceneryPurchaseInput,
    ) -> Result<SceneryPurchaseId, DomainError>
    where
        U: SceneryInventoryUowExt,
        P: IdProvider<SceneryPurchaseId>,
    {
        let mut repo = unit_of_work.scenery_inventories_repo();
        let mut inventory = load(repo.as_mut(), id).await?;
        let purchase_id = id_provider.next_id();
        inventory.add_purchase(input.into_purchase(purchase_id.clone()))?;
        repo.save(&mut inventory).await?;
        Ok(purchase_id)
    }
}

/// Use case to change a purchase and correct the stock accordingly.
pub struct UpdateSceneryPurchaseUseCase;

impl UpdateSceneryPurchaseUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryInventoryId,
        purchase_id: SceneryPurchaseId,
        input: SceneryPurchaseInput,
    ) -> Result<(), DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        let mut repo = unit_of_work.scenery_inventories_repo();
        let mut inventory = load(repo.as_mut(), id).await?;
        inventory.update_purchase(input.into_purchase(purchase_id))?;
        repo.save(&mut inventory).await
    }
}

/// Use case to delete a purchase and take its units out of the stock.
pub struct DeleteSceneryPurchaseUseCase;

impl DeleteSceneryPurchaseUseCase {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryInventoryId,
        purchase_id: &SceneryPurchaseId,
    ) -> Result<(), DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        let mut repo = unit_of_work.scenery_inventories_repo();
        let mut inventory = load(repo.as_mut(), id).await?;
        inventory.remove_purchase(purchase_id)?;
        repo.save(&mut inventory).await
    }
}

/// Query for all the inventories.
pub struct GetSceneryInventoriesQuery;

impl GetSceneryInventoriesQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
    ) -> Result<Vec<SceneryInventoryListItem>, DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        unit_of_work
            .scenery_inventories_repo()
            .find_all_summaries()
            .await
    }
}

/// Query for one inventory with its stock and purchases.
pub struct GetSceneryInventoryQuery;

impl GetSceneryInventoryQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        id: &SceneryInventoryId,
        lang: Language,
    ) -> Result<SceneryInventoryView, DomainError>
    where
        U: SceneryInventoryUowExt,
    {
        unit_of_work
            .scenery_inventories_repo()
            .find_view_by_id(id, lang)
            .await?
            .ok_or_else(|| not_found(id))
    }
}
