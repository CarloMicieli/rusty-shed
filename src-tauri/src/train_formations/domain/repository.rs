use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::train_formations::domain::formation::assignment::{OwnedVehicle, SlotRequirement};
use crate::train_formations::domain::formation::formation_element::FormationElement;
use crate::train_formations::domain::formation::formation_source::FormationSource;
use crate::train_formations::domain::formation::train_formation::TrainFormation;
use crate::train_formations::domain::missing_models::MissingPlace;
use crate::train_formations::domain::views::{
    FormationCandidateView, FormationCategoryView, FormationElementView, FormationUsageView,
    TrainFormationDetail, TrainFormationSummary, TrainFormationView,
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

    /// Load the formation that an element belongs to.
    ///
    /// Returns [`DomainError::NotFound`] when no element has the ID.
    async fn find_formation_by_element_id(
        &mut self,
        element_id: &str,
    ) -> Result<TrainFormation, DomainError>;

    /// What a slot with the given prototype asks for.
    ///
    /// Returns [`DomainError::NotFound`] when the prototype doesn't exist.
    async fn find_slot_requirement(
        &mut self,
        prototype_id: &str,
    ) -> Result<SlotRequirement, DomainError>;

    /// Find a vehicle that the user has at home.
    ///
    /// Returns [`DomainError::NotFound`] when it doesn't exist, was sold or removed, or is a
    /// preorder that has yet to arrive.
    async fn find_owned_vehicle(&mut self, id: &str) -> Result<OwnedVehicle, DomainError>;

    /// Load every formation in which a vehicle has a slot.
    async fn find_formations_with_vehicle(
        &mut self,
        vehicle_id: &str,
    ) -> Result<Vec<TrainFormation>, DomainError>;

    /// The ID of a formation with the given name, whatever the case of the letters.
    ///
    /// `except` is left out, as a formation doesn't take its own name.
    async fn find_formation_with_name(
        &mut self,
        name: &str,
        except: &str,
    ) -> Result<Option<String>, DomainError>;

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

    /// Return which formations use which vehicles, by formation name. Vehicles that were sold or
    /// removed are included for as long as they keep their slots.
    async fn get_formation_usages(&mut self) -> Result<Vec<FormationUsageView>, DomainError>;

    /// The places without a model at home, by formation and by position.
    async fn get_missing_places(
        &mut self,
        lang: Language,
    ) -> Result<Vec<MissingPlace>, DomainError>;

    /// Add a source after the ones that a formation has.
    async fn add_formation_source(
        &mut self,
        formation_id: &str,
        source: &FormationSource,
    ) -> Result<(), DomainError>;

    /// The sources of a formation, in their order.
    async fn get_formation_sources(
        &mut self,
        formation_id: &str,
    ) -> Result<Vec<FormationSource>, DomainError>;

    /// Find a source.
    ///
    /// # Errors
    /// Returns [`DomainError::NotFound`] when there is no source with this ID.
    async fn find_formation_source(&mut self, id: &str) -> Result<FormationSource, DomainError>;

    async fn update_formation_source(
        &mut self,
        source: &FormationSource,
    ) -> Result<(), DomainError>;

    async fn delete_formation_source(&mut self, id: &str) -> Result<(), DomainError>;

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

    /// Persist which vehicles are the right ones for an element.
    async fn save_element_match_rule(
        &mut self,
        element: &FormationElement,
    ) -> Result<(), DomainError>;

    /// Persist what is known of the vehicle of an element.
    async fn save_element_details(&mut self, element: &FormationElement)
    -> Result<(), DomainError>;

    /// Persist the containers on the wagon of an element.
    async fn save_element_loads(&mut self, element: &FormationElement) -> Result<(), DomainError>;

    /// Return the vehicles at home that an element could have, compared with what it asks for.
    ///
    /// Returns [`DomainError::NotFound`] when no element has the ID.
    async fn get_element_candidates(
        &mut self,
        element_id: &str,
        lang: Language,
    ) -> Result<Vec<FormationCandidateView>, DomainError>;

    /// Persist the model assigned to an element, with its snapshot, or that it has none.
    async fn save_element_assignment(
        &mut self,
        element: &FormationElement,
    ) -> Result<(), DomainError>;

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

    /// Return a formation category.
    ///
    /// Returns [`DomainError::NotFound`] when it doesn't exist.
    async fn find_category(&mut self, id: &str) -> Result<FormationCategoryView, DomainError>;

    /// The ID of a category with the given name, whatever the case of the letters.
    ///
    /// `except` is left out, as a category doesn't take its own name.
    async fn find_category_with_name(
        &mut self,
        name: &str,
        except: &str,
    ) -> Result<Option<String>, DomainError>;

    /// Whether a formation has the category.
    async fn is_category_in_use(&mut self, id: &str) -> Result<bool, DomainError>;

    async fn rename_formation_category(&mut self, id: &str, name: &str) -> Result<(), DomainError>;

    async fn delete_formation_category(&mut self, id: &str) -> Result<(), DomainError>;
}

/// Extension trait that exposes a [`TrainFormationsRepository`] through the Unit of Work.
pub trait TrainFormationsUowExt: Send {
    /// Obtain a fresh train formations repository bound to the current transaction.
    fn train_formations_repo(&mut self) -> Box<dyn TrainFormationsRepository + '_>;
}
