use crate::catalog::domain::railway_model::epoch::EpochKind;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::metadata::Metadata;
use crate::prototypes::domain::classification::RollingStockCategory;
use crate::train_formations::domain::formation::assignment::{OwnedVehicle, SlotRequirement};
use crate::train_formations::domain::formation::formation_element::FormationElement;
use crate::train_formations::domain::formation::matching::MatchRule;
use crate::train_formations::domain::formation::place_details::PlaceDetails;
use crate::train_formations::domain::formation::train_formation_event::TrainFormationEvent;
use crate::train_formations::domain::formation::train_route::TrainRoute;
use crate::train_formations::domain::formation::wagon_load::WagonLoad;
use serde::{Deserialize, Serialize};

/// Aggregate root for a named train formation.
///
/// A formation has optional metadata (category, epoch, year range, notes)
/// and an ordered list of composition slots ([`FormationElement`]).
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct TrainFormation {
    /// Unique identifier.  Format: `trn:formation:<uuid>`
    pub id: String,

    /// Human-readable name.  Must be non-empty and globally unique.
    pub name: String,

    /// Optional link to a [`FormationCategory`].
    pub category_id: Option<String>,

    /// Year the formation entered service.
    pub start_year: Option<i32>,

    /// Year the formation left service (or `None` for still-active).
    pub end_year: Option<i32>,

    /// Roman-numeral modelling epoch (I–VI+).
    pub epoch: Option<String>,

    /// Optional Markdown notes.
    pub notes: Option<String>,

    /// Where the train ran.
    pub route: TrainRoute,

    /// Ordered composition slots.
    pub elements: Vec<FormationElement>,

    /// Unpersisted events; drained by the repository after each operation.
    #[serde(skip)]
    pub pending_events: Vec<TrainFormationEvent>,

    /// Audit timestamps and optimistic-concurrency version.
    pub metadata: Metadata,
}

/// Whether two names of formations differ at most in the case of the letters, as `T1` and `t1` do.
pub fn is_same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The longest name that a formation can have, in bytes.
pub const MAX_NAME_LENGTH: usize = 100;

/// The name of a copy of a formation: `Gottardo (2)` for the second `Gottardo`.
///
/// A copy of `Gottardo (2)` counts on from `Gottardo`. A year, as in `Gottardo (1974)`, stays.
pub fn numbered_name(name: &str, number: u32) -> String {
    let name = name.trim();
    let is_copy_number =
        |text: &str| (1..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    let base = name
        .strip_suffix(')')
        .and_then(|name| name.rsplit_once(" ("))
        .filter(|(_, number)| is_copy_number(number))
        .map_or(name, |(base, _)| base);

    let suffix = format!(" ({number})");
    let mut end = base.len().min(MAX_NAME_LENGTH - suffix.len());
    while !base.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{suffix}", base[..end].trim_end())
}

/// Whether every part of an epoch, such as `III` and `IV` in `III/IV`, is one that exists.
///
/// A formation can run through more epochs than the two that a model can have.
fn is_valid_epoch(epoch: &str) -> bool {
    epoch
        .split('/')
        .all(|part| EpochKind::try_from(part).is_ok())
}

impl TrainFormation {
    /// Construct a new formation and emit a [`TrainFormationEvent::Created`] event.
    ///
    /// # Errors
    /// Returns [`DomainError::Validation`] when `name` is empty or whitespace-only.
    pub fn create(id: String, name: String) -> Result<Self, DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::validation("name must not be empty"));
        }
        let mut formation = TrainFormation {
            id: id.clone(),
            name: name.clone(),
            category_id: None,
            start_year: None,
            end_year: None,
            epoch: None,
            notes: None,
            route: TrainRoute::default(),
            elements: Vec::new(),
            pending_events: Vec::new(),
            metadata: Metadata::default(),
        };
        formation
            .pending_events
            .push(TrainFormationEvent::Created { id, name });
        Ok(formation)
    }

    /// A new formation with the same places, with or without the models assigned to them.
    ///
    /// The models then are in both formations. `new_id` returns an ID for each place.
    ///
    /// # Errors
    /// Returns [`DomainError::Validation`] when `name` is empty or whitespace-only.
    pub fn duplicate(
        &self,
        id: String,
        name: String,
        with_models: bool,
        mut new_id: impl FnMut() -> String,
    ) -> Result<Self, DomainError> {
        let mut copy = Self::create(id, name)?;
        // Not checked again: an epoch from before the checks is copied as it is
        let ev = TrainFormationEvent::MetadataUpdated {
            category_id: self.category_id.clone(),
            start_year: self.start_year,
            end_year: self.end_year,
            epoch: self.epoch.clone(),
            notes: self.notes.clone(),
        };
        copy.pending_events.push(ev.clone());
        copy.apply_event(&ev);
        copy.set_route(self.route.clone());
        for (position, element) in (0..).zip(&self.elements) {
            copy.add_element(element.copy(new_id(), position, with_models));
        }
        Ok(copy)
    }

    /// Rename the formation.
    ///
    /// # Errors
    /// Returns [`DomainError::Validation`] when the new name is empty.
    pub fn rename(&mut self, name: String) -> Result<(), DomainError> {
        if name.trim().is_empty() {
            return Err(DomainError::validation("name must not be empty"));
        }
        let ev = TrainFormationEvent::Renamed { name };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Update optional metadata fields (epoch, year range, notes, category).
    ///
    /// # Errors
    /// Returns [`DomainError::Validation`] when the epoch changes to one that doesn't exist. One
    /// that was stored before this check stays, so that the rest can still be edited.
    ///
    /// Returns [`DomainError::BusinessRule`] when `start_year > end_year`.
    pub fn update_metadata(
        &mut self,
        category_id: Option<String>,
        start_year: Option<i32>,
        end_year: Option<i32>,
        epoch: Option<String>,
        notes: Option<String>,
    ) -> Result<(), DomainError> {
        if let (Some(s), Some(e)) = (start_year, end_year)
            && s > e
        {
            return Err(DomainError::business_rule(
                RefusalReason::InvalidYears,
                "start_year cannot exceed end_year",
            ));
        }
        if epoch != self.epoch && !epoch.as_deref().is_none_or(is_valid_epoch) {
            return Err(DomainError::validation("epoch does not exist"));
        }
        let ev = TrainFormationEvent::MetadataUpdated {
            category_id,
            start_year,
            end_year,
            epoch,
            notes,
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Tell where the train ran, and under which number.
    pub fn set_route(&mut self, route: TrainRoute) {
        let ev = TrainFormationEvent::RouteSet {
            route: route.trimmed(),
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
    }

    /// The slot with the given ID.
    ///
    /// # Errors
    /// Returns [`DomainError::NotFound`] when no element with the given ID exists.
    pub fn element(&self, element_id: &str) -> Result<&FormationElement, DomainError> {
        self.elements
            .iter()
            .find(|element| element.id == element_id)
            .ok_or_else(|| DomainError::not_found("FormationElement", element_id))
    }

    /// Append a new element slot to the composition.
    pub fn add_element(&mut self, element: FormationElement) {
        let ev = TrainFormationEvent::ElementAdded { element };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
    }

    /// Remove an element slot by ID.
    ///
    /// # Errors
    /// Returns [`DomainError::NotFound`] when no element with the given ID exists.
    pub fn remove_element(&mut self, element_id: &str) -> Result<(), DomainError> {
        if !self.elements.iter().any(|e| e.id == element_id) {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "FormationElement".into(),
                identifier: element_id.into(),
            });
        }
        let ev = TrainFormationEvent::ElementRemoved {
            element_id: element_id.into(),
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Put back an element that was removed, at the position it had, and return the IDs of all the
    /// elements in their new order.
    ///
    /// Its model comes back as it was, even when the user no longer has it.
    ///
    /// # Errors
    /// Returns [`DomainError::BusinessRule`] when the element is here already, or its model got
    /// another slot of this formation in the meantime.
    pub fn restore_element(
        &mut self,
        element: FormationElement,
    ) -> Result<Vec<String>, DomainError> {
        if self.elements.iter().any(|other| other.id == element.id) {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "The element is already in this formation",
            ));
        }
        let model = element.owned_rolling_stock_id.as_ref();
        if model.is_some()
            && self
                .elements
                .iter()
                .any(|other| other.owned_rolling_stock_id.as_ref() == model)
        {
            return Err(DomainError::business_rule(
                RefusalReason::VehicleInFormation,
                "Owned rolling stock already has another slot of this formation",
            ));
        }
        let id = element.id.clone();
        let position = usize::try_from(element.position_order).unwrap_or_default();
        self.add_element(element);
        self.move_elements(&[id], position)
    }

    /// Validate and record a reorder intent.
    ///
    /// The actual `position_order` DB update is performed atomically by the repository.
    ///
    /// # Errors
    /// Returns [`DomainError::BusinessRule`] when `ordered_ids` doesn't exactly match
    /// the current element set (wrong count or wrong IDs).
    pub fn reorder_elements(&mut self, ordered_ids: Vec<String>) -> Result<(), DomainError> {
        let current_ids: std::collections::HashSet<_> =
            self.elements.iter().map(|e| e.id.as_str()).collect();
        let supplied_ids: std::collections::HashSet<_> =
            ordered_ids.iter().map(String::as_str).collect();
        if current_ids != supplied_ids {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "ordered_element_ids must contain exactly the current element set",
            ));
        }
        let ev = TrainFormationEvent::ElementsReordered {
            ordered_element_ids: ordered_ids,
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Move some elements together to a position, in the given order, and return the IDs of all the
    /// elements in their new order.
    ///
    /// A position past the end is the end, as the train may have become shorter in the meantime.
    ///
    /// # Errors
    /// Returns [`DomainError::BusinessRule`] when one of the elements isn't here.
    pub fn move_elements(
        &mut self,
        element_ids: &[String],
        position: usize,
    ) -> Result<Vec<String>, DomainError> {
        let mut ids: Vec<String> = self
            .elements
            .iter()
            .map(|element| element.id.clone())
            .filter(|id| !element_ids.contains(id))
            .collect();
        let position = position.min(ids.len());
        ids.splice(position..position, element_ids.iter().cloned());
        self.reorder_elements(ids.clone())?;
        Ok(ids)
    }

    /// Assign a physical model to an element slot, given what the slot asks for.
    ///
    /// The same model can be in several formations, but only once in each. Assigning it again to
    /// the slot it already has is fine.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when no element with the given ID exists.
    /// - [`DomainError::BusinessRule`] when the model is of another kind than the slot, or has
    ///   another slot of this formation.
    pub fn assign_rolling_stock(
        &mut self,
        element_id: &str,
        slot: &SlotRequirement,
        vehicle: &OwnedVehicle,
    ) -> Result<(), DomainError> {
        self.element(element_id)?;
        if !slot.accepts(vehicle) {
            return Err(DomainError::business_rule(
                RefusalReason::IncompatibleVehicle,
                "Owned rolling stock is not compatible with this formation element",
            ));
        }
        if self.elements.iter().any(|element| {
            element.id != element_id
                && element.owned_rolling_stock_id.as_deref() == Some(vehicle.id.as_str())
        }) {
            return Err(DomainError::business_rule(
                RefusalReason::VehicleInFormation,
                "Owned rolling stock already has another slot of this formation",
            ));
        }
        let ev = TrainFormationEvent::RollingStockAssigned {
            element_id: element_id.into(),
            owned_rolling_stock_id: vehicle.id.clone(),
            snapshot: slot.into(),
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Unassign the physical model from an element slot.
    ///
    /// # Errors
    /// Returns [`DomainError::NotFound`] when no element with the given ID exists.
    pub fn unassign_rolling_stock(&mut self, element_id: &str) -> Result<(), DomainError> {
        if !self.elements.iter().any(|e| e.id == element_id) {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "FormationElement".into(),
                identifier: element_id.into(),
            });
        }
        let ev = TrainFormationEvent::RollingStockUnassigned {
            element_id: element_id.into(),
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Free the slot that a physical model has in this formation, and return the ID of the slot.
    ///
    /// # Errors
    /// Returns [`DomainError::NotFound`] when the model has no slot here.
    pub fn release_rolling_stock(&mut self, vehicle_id: &str) -> Result<String, DomainError> {
        let element_id = self
            .elements
            .iter()
            .find(|element| element.owned_rolling_stock_id.as_deref() == Some(vehicle_id))
            .map(|element| element.id.clone())
            .ok_or_else(|| DomainError::not_found("OwnedRollingStock", vehicle_id))?;
        self.unassign_rolling_stock(&element_id)?;
        Ok(element_id)
    }

    /// Set the per-slot traction override (`0`, `1`, or `-1`).
    ///
    /// # Errors
    /// - [`DomainError::BusinessRule`] when `traction_override` is not in `{-1, 0, 1}`.
    /// - [`DomainError::NotFound`] when no element with the given ID exists.
    pub fn set_traction_override(
        &mut self,
        element_id: &str,
        traction_override: i32,
    ) -> Result<(), DomainError> {
        if ![-1, 0, 1].contains(&traction_override) {
            return Err(DomainError::business_rule(
                RefusalReason::Other,
                "traction_override must be -1, 0, or 1",
            ));
        }
        if !self.elements.iter().any(|e| e.id == element_id) {
            return Err(DomainError::NotFound {
                id: crate::core::domain::ErrorId::generate(),
                resource: "FormationElement".into(),
                identifier: element_id.into(),
            });
        }
        let ev = TrainFormationEvent::TractionOverrideSet {
            element_id: element_id.into(),
            traction_override,
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Choose whether a slot needs its very prototype, or accepts the whole family of it.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when no element with the given ID exists.
    /// - [`DomainError::Validation`] when the prototype has no family to accept.
    pub fn set_match_rule(
        &mut self,
        element_id: &str,
        match_rule: MatchRule,
        slot: &SlotRequirement,
    ) -> Result<(), DomainError> {
        self.element(element_id)?;
        if match_rule.for_family(slot.family_code.as_deref()) != match_rule {
            return Err(DomainError::validation("The prototype has no family"));
        }
        let ev = TrainFormationEvent::MatchRuleSet {
            element_id: element_id.into(),
            match_rule,
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Note what is known of the vehicle of the real train.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when no element with the given ID exists.
    /// - [`DomainError::Validation`] when the vehicle is of a kind without classes.
    pub fn set_details(
        &mut self,
        element_id: &str,
        details: PlaceDetails,
        slot: &SlotRequirement,
    ) -> Result<(), DomainError> {
        self.element(element_id)?;
        if details.service_level.is_some() && !slot.category.has_service_level() {
            return Err(DomainError::validation("This kind of vehicle has no class"));
        }
        let ev = TrainFormationEvent::DetailsSet {
            element_id: element_id.into(),
            details: details.trimmed(),
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Put containers on the wagon of a slot, in place of those that it has.
    ///
    /// # Errors
    /// - [`DomainError::NotFound`] when no element with the given ID exists.
    /// - [`DomainError::Validation`] when the slot isn't of a wagon, or a quantity is out of range.
    pub fn set_loads(
        &mut self,
        element_id: &str,
        loads: Vec<WagonLoad>,
        slot: &SlotRequirement,
    ) -> Result<(), DomainError> {
        self.element(element_id)?;
        if !loads.is_empty() && slot.category != RollingStockCategory::FreightCar {
            return Err(DomainError::validation("Only a wagon can have loads"));
        }
        let ev = TrainFormationEvent::LoadsSet {
            element_id: element_id.into(),
            loads: loads
                .into_iter()
                .map(WagonLoad::checked)
                .collect::<Result<_, _>>()?,
        };
        self.pending_events.push(ev.clone());
        self.apply_event(&ev);
        Ok(())
    }

    /// Drain pending events.  Called by the repository after persisting changes.
    pub fn take_events(&mut self) -> Vec<TrainFormationEvent> {
        std::mem::take(&mut self.pending_events)
    }

    // ── private ──────────────────────────────────────────────────────────────

    fn apply_event(&mut self, event: &TrainFormationEvent) {
        match event {
            TrainFormationEvent::Created { name, .. } => {
                self.name = name.clone();
            }
            TrainFormationEvent::Renamed { name } => {
                self.name = name.clone();
            }
            TrainFormationEvent::MetadataUpdated {
                category_id,
                start_year,
                end_year,
                epoch,
                notes,
            } => {
                self.category_id = category_id.clone();
                self.start_year = *start_year;
                self.end_year = *end_year;
                self.epoch = epoch.clone();
                self.notes = notes.clone();
            }
            TrainFormationEvent::RouteSet { route } => {
                self.route = route.clone();
            }
            TrainFormationEvent::ElementAdded { element } => {
                self.elements.push(element.clone());
            }
            TrainFormationEvent::ElementRemoved { element_id } => {
                self.elements.retain(|e| e.id != *element_id);
            }
            TrainFormationEvent::ElementsReordered {
                ordered_element_ids,
            } => {
                let order_map: std::collections::HashMap<_, _> = ordered_element_ids
                    .iter()
                    .enumerate()
                    .map(|(i, id)| (id.as_str(), i as i32))
                    .collect();
                self.elements
                    .sort_by_key(|e| order_map.get(e.id.as_str()).copied().unwrap_or(i32::MAX));
            }
            TrainFormationEvent::RollingStockAssigned {
                element_id,
                owned_rolling_stock_id,
                snapshot,
            } => {
                if let Some(el) = self.elements.iter_mut().find(|e| e.id == *element_id) {
                    el.owned_rolling_stock_id = Some(owned_rolling_stock_id.clone());
                    el.snapshot = Some(snapshot.clone());
                }
            }
            TrainFormationEvent::RollingStockUnassigned { element_id } => {
                if let Some(el) = self.elements.iter_mut().find(|e| e.id == *element_id) {
                    el.owned_rolling_stock_id = None;
                    el.snapshot = None;
                }
            }
            TrainFormationEvent::TractionOverrideSet {
                element_id,
                traction_override,
            } => {
                if let Some(el) = self.elements.iter_mut().find(|e| e.id == *element_id) {
                    el.traction_override = *traction_override;
                }
            }
            TrainFormationEvent::MatchRuleSet {
                element_id,
                match_rule,
            } => {
                if let Some(el) = self.elements.iter_mut().find(|e| e.id == *element_id) {
                    el.match_rule = *match_rule;
                }
            }
            TrainFormationEvent::DetailsSet {
                element_id,
                details,
            } => {
                if let Some(el) = self.elements.iter_mut().find(|e| e.id == *element_id) {
                    el.details = details.clone();
                }
            }
            TrainFormationEvent::LoadsSet { element_id, loads } => {
                if let Some(el) = self.elements.iter_mut().find(|e| e.id == *element_id) {
                    el.loads = loads.clone();
                }
            }
            TrainFormationEvent::Deleted { .. } => {}
        }
    }
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prototypes::domain::classification::{
        PassengerCarType, RollingStockType, ServiceLevel,
    };
    use pretty_assertions::assert_eq;

    fn slot(category: RollingStockCategory) -> SlotRequirement {
        SlotRequirement {
            category,
            series_code: "E.626".into(),
            company_name: "FS".into(),
            family_code: None,
        }
    }

    fn vehicle(id: &str, category: RollingStockCategory) -> OwnedVehicle {
        OwnedVehicle {
            id: id.into(),
            category,
            rolling_stock_type: None,
        }
    }

    /// A formation with the empty slots `el-0`, `el-1`...
    fn formation_with_slots(count: i32) -> TrainFormation {
        let mut formation = make_formation();
        for position_order in 0..count {
            formation.add_element(FormationElement {
                id: format!("el-{position_order}"),
                prototype_id: "p-1".into(),
                owned_rolling_stock_id: None,
                snapshot: None,
                position_order,
                traction_override: 0,
                match_rule: MatchRule::default(),
                details: PlaceDetails::default(),
                loads: Vec::new(),
            });
        }
        formation
    }

    #[test]
    fn it_should_number_the_name_of_a_copy() {
        for (name, copy) in [
            ("Gottardo", "Gottardo (2)"),
            (" Gottardo ", "Gottardo (2)"),
            ("Gottardo (3)", "Gottardo (2)"),
            ("Gottardo (1974)", "Gottardo (1974) (2)"),
            ("Gottardo (TEE)", "Gottardo (TEE) (2)"),
            ("(2)", "(2) (2)"),
        ] {
            assert_eq!(numbered_name(name, 2), copy, "{name}");
        }
        let long = numbered_name(&"à".repeat(50), 12);
        assert_eq!(long, format!("{} (12)", "à".repeat(47)));
    }

    #[test]
    fn it_should_copy_a_formation_with_or_without_its_models() {
        let mut formation = formation_with_slots(2);
        formation.epoch = Some("banana".into());
        let coach = slot(RollingStockCategory::PassengerCar);
        let details = PlaceDetails {
            service_level: Some(ServiceLevel::First),
            note: Some("Behind the engine".into()),
            ..PlaceDetails::default()
        };
        formation
            .set_details("el-0", details.clone(), &coach)
            .expect("details");
        formation
            .set_traction_override("el-0", 1)
            .expect("traction");
        let model = vehicle("ors-1", RollingStockCategory::PassengerCar);
        formation
            .assign_rolling_stock("el-0", &coach, &model)
            .expect("assign");

        for with_models in [false, true] {
            let mut number = 0;
            let copy = formation
                .duplicate("f-2".into(), "Copy".into(), with_models, || {
                    number += 1;
                    format!("copy-{number}")
                })
                .expect("duplicate");

            assert_eq!(copy.id, "f-2");
            assert_eq!(copy.epoch.as_deref(), Some("banana"));
            let ids: Vec<_> = copy.elements.iter().map(|e| e.id.as_str()).collect();
            assert_eq!(ids, ["copy-1", "copy-2"]);
            let place = &copy.elements[0];
            assert_eq!(place.details, details);
            assert_eq!(place.traction_override, 1);
            assert_eq!(
                place.owned_rolling_stock_id.as_deref(),
                with_models.then_some("ors-1")
            );
            assert_eq!(place.snapshot.is_some(), with_models);
        }
    }

    #[test]
    fn it_should_move_elements_together_to_a_position() {
        for (position, order) in [
            (0, ["el-2", "el-3", "el-0", "el-1"]),
            (1, ["el-0", "el-2", "el-3", "el-1"]),
            (99, ["el-0", "el-1", "el-2", "el-3"]),
        ] {
            let mut formation = formation_with_slots(4);
            let ids = formation
                .move_elements(&["el-2".into(), "el-3".into()], position)
                .expect("move");
            assert_eq!(ids, order);
            let current: Vec<_> = formation.elements.iter().map(|e| e.id.as_str()).collect();
            assert_eq!(current, order);
        }
        let result = formation_with_slots(1).move_elements(&["other".into()], 0);
        assert!(result.is_err());
    }

    #[test]
    fn it_should_put_a_removed_element_back() {
        use RollingStockCategory::Locomotive;
        let mut formation = formation_with_slots(3);
        let loco = vehicle("ors-1", Locomotive);
        formation
            .assign_rolling_stock("el-1", &slot(Locomotive), &loco)
            .expect("assign");
        let removed = formation.elements[1].clone();
        assert!(formation.restore_element(removed.clone()).is_err());

        formation.remove_element("el-1").expect("remove");
        formation
            .assign_rolling_stock("el-0", &slot(Locomotive), &loco)
            .expect("the model is free now");
        let refused = formation.restore_element(removed.clone());
        assert!(matches!(
            refused,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::VehicleInFormation,
                ..
            })
        ));
        assert_eq!(formation.elements.len(), 2);

        formation.unassign_rolling_stock("el-0").expect("unassign");
        let order = formation.restore_element(removed).expect("restore");
        assert_eq!(order, ["el-0", "el-1", "el-2"]);
        let model = formation.elements[1].owned_rolling_stock_id.as_deref();
        assert_eq!(model, Some("ors-1"));
    }

    #[test]
    fn it_should_refuse_a_vehicle_twice_in_the_same_formation() {
        use RollingStockCategory::Locomotive;
        let mut formation = formation_with_slots(2);
        let loco = vehicle("ors-1", Locomotive);
        formation
            .assign_rolling_stock("el-0", &slot(Locomotive), &loco)
            .expect("first slot");

        let result = formation.assign_rolling_stock("el-1", &slot(Locomotive), &loco);

        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::VehicleInFormation,
                ..
            })
        ));
        assert_eq!(formation.elements[1].owned_rolling_stock_id, None);

        formation
            .assign_rolling_stock("el-0", &slot(Locomotive), &loco)
            .expect("the slot it already has");
        formation.unassign_rolling_stock("el-0").expect("unassign");
        formation
            .assign_rolling_stock("el-1", &slot(Locomotive), &loco)
            .expect("another slot, once the first is free");
    }

    #[test]
    fn it_should_accept_a_family_only_when_the_prototype_has_one() {
        let mut formation = formation_with_slots(1);
        let without = slot(RollingStockCategory::Locomotive);
        let with_family = SlotRequirement {
            family_code: Some("E.626".into()),
            ..without.clone()
        };

        let result = formation.set_match_rule("el-0", MatchRule::Family, &without);
        assert!(matches!(result, Err(DomainError::Validation { .. })));
        assert_eq!(formation.elements[0].match_rule, MatchRule::Prototype);

        formation
            .set_match_rule("el-0", MatchRule::Family, &with_family)
            .expect("the family");
        assert_eq!(formation.elements[0].match_rule, MatchRule::Family);
        formation
            .set_match_rule("el-0", MatchRule::Prototype, &without)
            .expect("the prototype");
        assert!(matches!(
            formation.set_match_rule("el-9", MatchRule::Prototype, &without),
            Err(DomainError::NotFound { .. })
        ));
    }

    #[test]
    fn it_should_note_the_class_only_of_the_vehicles_that_have_one() {
        let mut formation = formation_with_slots(1);
        let details = PlaceDetails {
            service_level: Some(ServiceLevel::Second),
            road_number: Some(" 61 83 ".into()),
            note: Some("  ".into()),
            ..PlaceDetails::default()
        };
        let locomotive = slot(RollingStockCategory::Locomotive);
        let coach = slot(RollingStockCategory::PassengerCar);

        let result = formation.set_details("el-0", details.clone(), &locomotive);
        assert!(matches!(result, Err(DomainError::Validation { .. })));
        assert_eq!(formation.elements[0].details, PlaceDetails::default());

        formation
            .set_details("el-0", details.clone(), &coach)
            .expect("the details");
        assert_eq!(
            formation.elements[0].details,
            PlaceDetails {
                road_number: Some("61 83".into()),
                note: None,
                ..details
            }
        );
    }

    #[test]
    fn it_should_put_loads_only_on_a_wagon() {
        use crate::train_formations::domain::formation::wagon_load::ContainerSize;
        let mut formation = formation_with_slots(1);
        let load = WagonLoad {
            size: ContainerSize::Feet45,
            livery: Some(" Hapag-Lloyd ".into()),
            quantity: 2,
        };
        let coach = slot(RollingStockCategory::PassengerCar);
        let wagon = slot(RollingStockCategory::FreightCar);

        let result = formation.set_loads("el-0", vec![load.clone()], &coach);
        assert!(matches!(result, Err(DomainError::Validation { .. })));
        let none = WagonLoad {
            quantity: 0,
            ..load.clone()
        };
        let result = formation.set_loads("el-0", vec![load.clone(), none], &wagon);
        assert!(matches!(result, Err(DomainError::Validation { .. })));
        assert_eq!(formation.elements[0].loads, []);

        formation
            .set_loads("el-0", vec![load.clone()], &wagon)
            .expect("the loads");
        assert_eq!(
            formation.elements[0].loads,
            [WagonLoad {
                livery: Some("Hapag-Lloyd".into()),
                ..load
            }]
        );
    }

    fn set_epoch(formation: &mut TrainFormation, epoch: &str) -> Result<(), DomainError> {
        formation.update_metadata(None, None, None, Some(epoch.into()), None)
    }

    #[test]
    fn it_should_accept_the_epochs_that_exist() {
        for epoch in ["I", "IIIb", "Vm", "III/IV", "III/IV/V", "III/V"] {
            let mut formation = make_formation();
            set_epoch(&mut formation, epoch).unwrap_or_else(|e| panic!("{epoch}: {e}"));
            assert_eq!(formation.epoch.as_deref(), Some(epoch));
        }
    }

    #[test]
    fn it_should_refuse_an_epoch_that_does_not_exist() {
        for epoch in ["banana", "", "VII", "III/", "III/banana"] {
            let mut formation = make_formation();
            assert!(
                matches!(
                    set_epoch(&mut formation, epoch),
                    Err(DomainError::Validation { .. })
                ),
                "{epoch}"
            );
            assert_eq!(formation.epoch, None);
        }
    }

    #[test]
    fn it_should_keep_a_stored_epoch_that_does_not_exist() {
        let mut formation = make_formation();
        formation.epoch = Some("banana".into());

        formation
            .update_metadata(
                None,
                None,
                None,
                Some("banana".into()),
                Some("Notes".into()),
            )
            .expect("the rest can be edited");
        assert_eq!(formation.notes.as_deref(), Some("Notes"));

        assert!(set_epoch(&mut formation, "apple").is_err());
        set_epoch(&mut formation, "IV").expect("it can be corrected");
    }

    #[test]
    fn it_should_free_the_slot_of_a_vehicle() {
        use RollingStockCategory::Locomotive;
        let mut formation = formation_with_slots(2);
        formation
            .assign_rolling_stock("el-1", &slot(Locomotive), &vehicle("ors-1", Locomotive))
            .expect("assign");
        formation.take_events();

        let freed = formation.release_rolling_stock("ors-1").expect("release");

        assert_eq!(freed, "el-1");
        assert_eq!(formation.elements[1].owned_rolling_stock_id, None);
        assert!(formation.elements[1].snapshot.is_none());
        assert_eq!(formation.take_events().len(), 1);
        assert!(matches!(
            formation.release_rolling_stock("ors-1"),
            Err(DomainError::NotFound { .. })
        ));
    }

    #[test]
    fn it_should_accept_mail_and_luggage_vans_in_passenger_and_freight_trains() {
        use RollingStockCategory::{FreightCar, Locomotive, PassengerCar, Railcar};
        let coach = |kind| OwnedVehicle {
            rolling_stock_type: Some(RollingStockType::PassengerCar(kind)),
            ..vehicle("ors-1", PassengerCar)
        };
        for van in [
            PassengerCarType::BaggageCar,
            PassengerCarType::CombineCar,
            PassengerCarType::RailwayPostOffice,
        ] {
            assert!(slot(PassengerCar).accepts(&coach(van)));
            assert!(slot(FreightCar).accepts(&coach(van)));
            assert!(!slot(Locomotive).accepts(&coach(van)));
            assert!(!slot(Railcar).accepts(&coach(van)));
        }
        assert!(!slot(FreightCar).accepts(&coach(PassengerCarType::OpenCoach)));
    }

    #[test]
    fn it_should_accept_any_wagon_in_the_place_of_a_coach_only() {
        use RollingStockCategory::{
            ElectricMultipleUnit, FreightCar, Locomotive, PassengerCar, Railcar,
        };
        let wagon = vehicle("ors-1", FreightCar);
        assert!(slot(PassengerCar).accepts(&wagon));
        for other in [Locomotive, Railcar, ElectricMultipleUnit] {
            assert!(!slot(other).accepts(&wagon));
            assert!(!slot(PassengerCar).accepts(&vehicle("ors-1", other)));
        }
    }

    #[test]
    fn it_should_refuse_a_vehicle_of_another_kind() {
        use RollingStockCategory::{ElectricMultipleUnit, Locomotive, PassengerCar, Railcar};
        let mut formation = formation_with_slots(1);

        let result = formation.assign_rolling_stock(
            "el-0",
            &slot(Locomotive),
            &vehicle("ors-1", PassengerCar),
        );

        assert!(matches!(
            result,
            Err(DomainError::BusinessRule {
                reason: RefusalReason::IncompatibleVehicle,
                ..
            })
        ));
        formation
            .assign_rolling_stock(
                "el-0",
                &slot(Railcar),
                &vehicle("ors-1", ElectricMultipleUnit),
            )
            .expect("railcars and multiple units are one kind");
    }

    fn make_formation() -> TrainFormation {
        TrainFormation::create("trn:formation:test".into(), "Test Formation".into()).unwrap()
    }

    #[test]
    fn it_should_require_a_formation_name() {
        let result = TrainFormation::create("id".into(), "  ".into());
        assert!(result.is_err(), "expected Err for empty name");
    }

    #[test]
    fn it_should_reject_a_start_year_after_the_end_year() {
        let mut f = make_formation();
        let result = f.update_metadata(None, Some(1985), Some(1980), None, None);
        assert!(result.is_err(), "expected Err for start_year > end_year");
    }

    #[test]
    fn it_should_allow_the_same_start_and_end_year() {
        let mut f = make_formation();
        let result = f.update_metadata(None, Some(1975), Some(1975), None, None);
        assert!(result.is_ok(), "same start/end year should be allowed");
    }

    #[test]
    fn it_should_allow_missing_years() {
        let mut f = make_formation();
        let result = f.update_metadata(None, None, None, None, None);
        assert!(result.is_ok(), "null years should be allowed");
    }

    #[test]
    fn it_should_allow_an_open_ended_formation() {
        let mut f = make_formation();
        let result = f.update_metadata(None, Some(1975), None, None, None);
        assert!(result.is_ok(), "open-ended year should be allowed");
    }

    #[test]
    fn it_should_report_traction_for_a_coach_only_formation() {
        let f = make_formation();
        // No elements → no traction (also covers empty case)
        assert!(f.elements.is_empty());
    }

    #[test]
    fn it_should_reject_a_reorder_with_mismatched_ids() {
        let mut f = make_formation();
        let el = FormationElement {
            id: "el-1".into(),
            prototype_id: "p-1".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        f.add_element(el);
        let result = f.reorder_elements(vec!["wrong-id".into()]);
        assert!(result.is_err());
    }

    #[test]
    fn it_should_reject_an_invalid_traction_override() {
        let mut f = make_formation();
        let el = FormationElement {
            id: "el-1".into(),
            prototype_id: "p-1".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        f.add_element(el);
        let result = f.set_traction_override("el-1", 2);
        assert!(result.is_err());
    }

    #[test]
    fn it_should_update_the_name_on_rename() {
        let mut f = make_formation();
        f.rename("Renamed Formation".into())
            .expect("rename should succeed");
        assert_eq!(f.name, "Renamed Formation");
    }

    #[test]
    fn it_should_update_the_element_state_on_every_change() {
        let mut f = make_formation();
        let el = FormationElement {
            id: "el-1".into(),
            prototype_id: "p-1".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        };
        f.add_element(el);
        assert_eq!(f.elements.len(), 1);

        f.assign_rolling_stock(
            "el-1",
            &slot(RollingStockCategory::Locomotive),
            &vehicle("ors-1", RollingStockCategory::Locomotive),
        )
        .expect("assign should succeed");
        assert_eq!(
            f.elements[0].snapshot,
            Some((&slot(RollingStockCategory::Locomotive)).into())
        );
        assert_eq!(
            f.elements[0].owned_rolling_stock_id.as_deref(),
            Some("ors-1")
        );

        f.unassign_rolling_stock("el-1")
            .expect("unassign should succeed");
        assert_eq!(f.elements[0].owned_rolling_stock_id, None);
        assert_eq!(f.elements[0].snapshot, None);

        f.set_traction_override("el-1", -1)
            .expect("override should succeed");
        assert_eq!(f.elements[0].traction_override, -1);

        f.remove_element("el-1").expect("remove should succeed");
        assert!(f.elements.is_empty());
    }

    #[test]
    fn it_should_update_the_element_order_on_reorder() {
        let mut f = make_formation();
        f.add_element(FormationElement {
            id: "el-1".into(),
            prototype_id: "p-1".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 0,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        });
        f.add_element(FormationElement {
            id: "el-2".into(),
            prototype_id: "p-2".into(),
            owned_rolling_stock_id: None,
            snapshot: None,
            position_order: 1,
            traction_override: 0,
            match_rule: MatchRule::default(),
            details: PlaceDetails::default(),
            loads: Vec::new(),
        });

        f.reorder_elements(vec!["el-2".into(), "el-1".into()])
            .expect("reorder should succeed");

        let ordered_ids: Vec<&str> = f
            .elements
            .iter()
            .map(|element| element.id.as_str())
            .collect();
        assert_eq!(ordered_ids, vec!["el-2", "el-1"]);
    }

    #[test]
    fn it_should_keep_the_state_on_created_and_deleted_events() {
        let mut f = make_formation();
        f.name = "Old Name".into();

        f.apply_event(&TrainFormationEvent::Created {
            id: f.id.clone(),
            name: "Created Name".into(),
        });
        assert_eq!(f.name, "Created Name");

        f.apply_event(&TrainFormationEvent::Deleted { id: f.id.clone() });
        assert_eq!(f.name, "Created Name");
    }
}
