use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation::formation_element::FormationElement;
use crate::train_formations::domain::formation::train_formation::TrainFormation;
use crate::train_formations::domain::views::{
    FormationCategoryView, FormationElementView, TrainFormationDetail, TrainFormationSummary,
    TrainFormationView,
};
use async_trait::async_trait;

/// Abstract repository for all train-formation persistence operations.
///
/// Method names are intentionally distinct from the concrete
/// `SqlxTrainFormationRepository` methods to avoid Rust name-resolution
/// ambiguity when the concrete type implements this trait.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait TrainFormationsRepository: Send + Sync {
    /// Load a formation aggregate by its unique ID.
    ///
    /// Returns [`DomainError::NotFound`] when no matching record exists.
    async fn find_formation_by_id(&mut self, id: &str) -> Result<TrainFormation, DomainError>;

    /// Persist (upsert) a formation aggregate.
    async fn save_formation(&mut self, formation: &TrainFormation) -> Result<(), DomainError>;

    /// Delete a formation and cascade-delete all its elements.
    async fn delete_formation(&mut self, id: &str) -> Result<(), DomainError>;

    /// Return a lightweight post-write view of a formation.
    async fn get_formation_view(&mut self, id: &str) -> Result<TrainFormationView, DomainError>;

    /// Return the full detail view (with elements) for a formation.
    async fn get_formation_detail(
        &mut self,
        id: &str,
        lang: Language,
    ) -> Result<TrainFormationDetail, DomainError>;

    /// Return summary cards for all formations.
    async fn get_all_formation_summaries(
        &mut self,
    ) -> Result<Vec<TrainFormationSummary>, DomainError>;

    /// Append a new element slot to a formation.
    ///
    /// Takes ownership of `element` so that mockall can generate a mock
    /// without lifetime parameters.
    async fn add_formation_element(
        &mut self,
        formation_id: &str,
        element: FormationElement,
    ) -> Result<(), DomainError>;

    /// Remove an element by ID and shift subsequent positions down.
    async fn remove_formation_element(&mut self, element_id: &str) -> Result<(), DomainError>;

    /// Bulk-reorder elements within a formation.
    ///
    /// `element_ids` must contain exactly all IDs currently in the formation.
    async fn reorder_formation_elements(
        &mut self,
        formation_id: &str,
        element_ids: Vec<String>,
    ) -> Result<(), DomainError>;

    /// Return the detailed view of a single element.
    async fn get_formation_element_view(
        &mut self,
        element_id: &str,
        lang: Language,
    ) -> Result<FormationElementView, DomainError>;

    /// Assign or unassign an owned rolling-stock model to an element.
    ///
    /// Pass `None` to unassign.
    async fn assign_rolling_stock_to_element(
        &mut self,
        element_id: &str,
        owned_rolling_stock_id: Option<String>,
        lang: Language,
    ) -> Result<FormationElementView, DomainError>;

    /// Override the traction status of an element.
    ///
    /// `0` = use prototype default, `1` = force include, `-1` = force exclude.
    async fn set_element_traction_override(
        &mut self,
        element_id: &str,
        traction_override: i32,
        lang: Language,
    ) -> Result<FormationElementView, DomainError>;

    /// Return all formation categories.
    async fn get_all_categories(&mut self) -> Result<Vec<FormationCategoryView>, DomainError>;

    /// Create a new custom formation category.
    async fn create_formation_category(
        &mut self,
        id: &str,
        name: &str,
    ) -> Result<FormationCategoryView, DomainError>;
}

/// Extension trait that exposes a [`TrainFormationsRepository`] through the Unit of Work.
pub trait TrainFormationsUowExt: Send {
    /// Obtain a fresh train formations repository bound to the current transaction.
    fn train_formations_repo(&mut self) -> Box<dyn TrainFormationsRepository + '_>;
}
