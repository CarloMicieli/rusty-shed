use crate::catalog::domain::manufacturer::ManufacturerId;
use crate::catalog::domain::railway_model::RailwayModelEvent;
use crate::catalog::domain::railway_model::RollingStockId;
use crate::catalog::domain::railway_model::localized_field::LocalizedField;
use crate::catalog::domain::railway_model::{
    AvailabilityStatus, Category, DeliveryDate, Epoch, PowerMethod, ProductCode, RailwayModelId,
    RollingStock, TotalLength, validate_description,
};
use crate::catalog::domain::scale::Scale;
use crate::core::domain::{Language, LocalizedText, domain_error::DomainError};
use rust_decimal::prelude::ToPrimitive;
use serde_json::json;
use uuid::Uuid;

/// A `RailwayModel` represents a manufactured model product in the catalog.
///
/// It contains metadata about the product (manufacturer, product code,
/// scale, epoch, etc.) and a list of `RollingStock` instances that correspond
/// to specific owned or catalogued items of this model.
#[cfg_attr(test, derive(fake::Dummy))]
#[derive(Debug, Clone)]
pub struct RailwayModel {
    /// Unique identifier for the railway model.
    #[cfg_attr(
        test,
        dummy(
            expr = "RailwayModelId::try_from(\"trn:railway-model:acme:p100\").expect(\"valid railway model id\")"
        )
    )]
    pub id: RailwayModelId,

    /// Reference to the manufacturer id of the model (e.g. Bachmann, Märklin).
    #[cfg_attr(
        test,
        dummy(
            expr = "ManufacturerId::try_from(\"trn:manufacturer:acme\").expect(\"valid manufacturer id\")"
        )
    )]
    pub manufacturer_id: ManufacturerId,

    /// Manufacturer-assigned product code.
    #[cfg_attr(
        test,
        dummy(expr = "ProductCode::try_from(\"P100\").expect(\"valid product code\")")
    )]
    pub product_code: ProductCode,

    /// Human-readable description of the model (localized).
    pub description: LocalizedField,

    /// Additional details about the model, localized (e.g. special features, variations).
    pub details: Option<LocalizedField>,

    /// The power method used by this model (e.g. Diesel, Electric, None for non-powered models).
    #[cfg_attr(test, dummy(expr = "PowerMethod::DC"))]
    pub power_method: PowerMethod,

    /// The scale of the model (e.g. HO, N).
    #[cfg_attr(test, dummy(expr = "Scale::H0"))]
    pub scale: Scale,

    /// The historical epoch the model belongs to.
    #[cfg_attr(test, dummy(expr = "Epoch(\"IV\".to_string())"))]
    pub epoch: Epoch,

    /// Classification category for the model (e.g. locomotive, freight car).
    #[cfg_attr(test, dummy(expr = "Category::Locomotives"))]
    pub category: Category,

    /// Delivery or release date information for the product.
    #[cfg_attr(test, dummy(expr = "None"))]
    pub delivery_date: Option<DeliveryDate>,

    /// the availability status
    #[cfg_attr(test, dummy(expr = "None"))]
    pub availability_status: Option<AvailabilityStatus>,

    /// The length of the whole set as stated by the maker, for models with several vehicles.
    #[cfg_attr(test, dummy(expr = "None"))]
    pub total_length: Option<TotalLength>,

    /// Rolling stock instances (specific vehicles) that correspond to this model.
    pub rolling_stocks: Vec<RollingStock>,

    /// Pending domain events produced by operations on this aggregate.
    #[cfg_attr(test, dummy(expr = "vec![]"))]
    pub pending_events: Vec<RailwayModelEvent>,
}

impl RailwayModel {
    /// Returns and clears pending events for this aggregate.
    pub fn pull_events(&mut self) -> Vec<RailwayModelEvent> {
        std::mem::take(&mut self.pending_events)
    }

    /// Push a domain event onto the pending events list.
    pub fn push_event(&mut self, ev: RailwayModelEvent) {
        self.pending_events.push(ev);
    }

    /// Upsert a translation for the given language and emit a `TranslationUpserted` event.
    ///
    /// `None` leaves a text unchanged and an empty one clears it; the repository deletes the
    /// translation when nothing is left.
    pub fn upsert_translation(
        &mut self,
        lang: Language,
        description: Option<String>,
        details: Option<String>,
    ) {
        let ev = RailwayModelEvent::TranslationUpserted {
            event_id: Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            lang,
            description,
            details,
        };
        self.push_event(ev);
    }

    /// Update the description in one language, leaving the other ones alone.
    ///
    /// Returns `Err(DomainError::Validation)` when `description` is empty after trimming.
    pub fn update_description(
        &mut self,
        lang: Language,
        description: String,
    ) -> Result<(), DomainError> {
        let value = description.trim().to_string();
        if value.is_empty() {
            return Err(DomainError::validation(
                "description must not be empty".to_string(),
            ));
        }
        self.description = LocalizedField {
            lang,
            value: value.clone(),
        };
        self.upsert_translation(lang, Some(value), None);
        Ok(())
    }

    /// Update the details in one language, leaving the other ones alone. A blank text clears them.
    pub fn update_details(&mut self, lang: Language, details: String) {
        let details = if details.trim().is_empty() {
            String::new()
        } else {
            details
        };
        self.details = (!details.is_empty()).then(|| LocalizedField {
            lang,
            value: details.clone(),
        });
        self.upsert_translation(lang, None, Some(details));
    }

    /// Replace the texts in every language: the ones left blank are removed.
    ///
    /// Returns `Err(DomainError::Validation)` when there is no description in any language, or
    /// when one is too long.
    pub fn update_texts(
        &mut self,
        description: LocalizedText,
        details: LocalizedText,
    ) -> Result<(), DomainError> {
        let (description, details) = (description.trimmed(), details.trimmed());
        validate_description(&description, &())
            .map_err(|error| DomainError::validation(error.to_string()))?;

        for lang in Language::ALL {
            let text = |texts: &LocalizedText| texts.get(lang).unwrap_or_default().to_string();
            self.upsert_translation(lang, Some(text(&description)), Some(text(&details)));
        }
        Ok(())
    }

    /// Update scale and emit a RailwayModelUpdated event.
    pub fn update_scale(&mut self, scale: Scale) {
        self.scale = scale.clone();
        let changed = json!({ "scale": scale.as_code() });
        let ev = RailwayModelEvent::RailwayModelUpdated {
            event_id: uuid::Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            changed,
        };
        self.push_event(ev);
    }

    /// Update epoch and emit a RailwayModelUpdated event.
    pub fn update_epoch(&mut self, epoch: Epoch) {
        self.epoch = epoch.clone();
        let changed = json!({ "epoch": epoch.0 });
        let ev = RailwayModelEvent::RailwayModelUpdated {
            event_id: uuid::Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            changed,
        };
        self.push_event(ev);
    }

    /// Change a rolling stock and emit a `RollingStockUpdated` event.
    ///
    /// Returns `Err(DomainError::NotFound)` when no rolling stock with `rolling_stock_id` exists,
    /// or else the error of `change`, in which case the rolling stock stays as it was.
    pub fn update_rolling_stock(
        &mut self,
        rolling_stock_id: &RollingStockId,
        change: impl FnOnce(&mut RollingStock) -> Result<(), DomainError>,
    ) -> Result<(), DomainError> {
        let current = self
            .rolling_stocks
            .iter_mut()
            .find(|rolling_stock| rolling_stock.id == *rolling_stock_id)
            .ok_or_else(|| DomainError::not_found("RollingStock", rolling_stock_id.to_string()))?;

        let mut rolling_stock = current.clone();
        change(&mut rolling_stock)?;
        *current = rolling_stock.clone();

        self.push_event(RailwayModelEvent::RollingStockUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            rolling_stock,
        });
        Ok(())
    }

    /// Update category and emit a RailwayModelUpdated event.
    pub fn update_category(&mut self, category: Category) {
        self.category = category;
        let changed = json!({ "category": category.to_string() });
        let ev = RailwayModelEvent::RailwayModelUpdated {
            event_id: uuid::Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            changed,
        };
        self.push_event(ev);
    }

    /// Update delivery date and emit a RailwayModelUpdated event.
    pub fn update_delivery_date(&mut self, delivery_date: Option<DeliveryDate>) {
        self.delivery_date = delivery_date.clone();
        let date_str = delivery_date.as_ref().map(|d| d.to_string());
        let changed = json!({ "delivery_date": date_str });
        let ev = RailwayModelEvent::RailwayModelUpdated {
            event_id: uuid::Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            changed,
        };
        self.push_event(ev);
    }

    /// Update power method and emit a RailwayModelUpdated event.
    pub fn update_power_method(&mut self, power_method: PowerMethod) {
        self.power_method = power_method;
        self.push_event(RailwayModelEvent::RailwayModelUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            changed: json!({ "power_method": power_method.to_string() }),
        });
    }

    /// Record the length of the whole set, or clear it with `None`, and emit a
    /// RailwayModelUpdated event.
    ///
    /// Returns a validation error for a model without several vehicles: a single one has its own
    /// length.
    pub fn update_total_length(
        &mut self,
        total_length: Option<TotalLength>,
    ) -> Result<(), DomainError> {
        if total_length.is_some() && self.rolling_stocks.len() < 2 {
            return Err(DomainError::validation(
                "only a model with several rolling stocks has a total length".to_string(),
            ));
        }
        self.total_length = total_length;
        let millimeters = total_length.and_then(|length| length.millimeters().to_f64());
        self.push_event(RailwayModelEvent::RailwayModelUpdated {
            event_id: Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            changed: json!({ "total_length_mm": millimeters }),
        });
        Ok(())
    }

    /// Update availability status and emit a RailwayModelUpdated event.
    pub fn set_availability_status(&mut self, status: Option<AvailabilityStatus>) {
        self.availability_status = status;
        let availability = status.as_ref().map(|s| s.to_string());
        let changed = json!({ "availability_status": availability });
        let ev = RailwayModelEvent::RailwayModelUpdated {
            event_id: uuid::Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            changed,
        };
        self.push_event(ev);
    }

    /// Add a rolling stock and emit a `RollingStockAdded` event.
    pub fn add_rolling_stock(&mut self, rolling_stock: RollingStock) {
        self.rolling_stocks.push(rolling_stock.clone());
        self.push_event(RailwayModelEvent::RollingStockAdded {
            event_id: Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            rolling_stock,
        });
    }

    /// Emit RollingStockRemoved event and remove from in-memory collection if present.
    pub fn remove_rolling_stock(&mut self, id: &RollingStockId) {
        self.rolling_stocks.retain(|rs| rs.id != *id);
        let ev = RailwayModelEvent::RollingStockRemoved {
            event_id: uuid::Uuid::new_v4(),
            railway_model_id: self.id.clone(),
            timestamp: chrono::Utc::now().naive_utc(),
            rolling_stock_id: id.clone(),
        };
        self.push_event(ev);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prototypes::domain::classification::RollingStockCategory;
    use crate::prototypes::domain::prototype::Prototype;
    use pretty_assertions::assert_eq;

    fn make_test_model() -> RailwayModel {
        let manufacturer_id =
            crate::catalog::domain::manufacturer::ManufacturerId::try_from("trn:manufacturer:acme")
                .unwrap();
        let product_code = ProductCode::try_from("TEST-001").unwrap();
        let id = RailwayModelId::new(&manufacturer_id, "TEST-001").unwrap();
        RailwayModel {
            id,
            manufacturer_id,
            product_code,
            description: LocalizedField {
                lang: Language::English,
                value: "A test model".to_string(),
            },
            details: Some(LocalizedField {
                lang: Language::English,
                value: "Some details".to_string(),
            }),
            power_method: PowerMethod::DC,
            scale: Scale::H0,
            epoch: Epoch::from("IV"),
            category: Category::Locomotives,
            delivery_date: None,
            availability_status: None,
            total_length: None,
            rolling_stocks: vec![],
            pending_events: vec![],
        }
    }

    fn make_test_locomotive() -> RollingStock {
        RollingStock::new(&Prototype::for_test(
            "fs-e656",
            RollingStockCategory::Locomotive,
            "E.656",
        ))
    }

    // --- T005: US1 tests (update_description, update_details) ---

    #[test]
    fn it_should_emit_an_event_when_the_description_is_upserted() {
        let mut model = make_test_model();
        let result = model.update_description(Language::Italian, "new description".to_string());
        assert!(result.is_ok());
        assert_eq!(model.description.value, "new description");
        let events = model.pull_events();
        assert_eq!(events.len(), 1);
        match &events[0] {
            RailwayModelEvent::TranslationUpserted {
                description, lang, ..
            } => {
                assert_eq!(description.as_deref(), Some("new description"));
                assert_eq!(*lang, Language::Italian);
            }
            _ => panic!("expected TranslationUpserted"),
        }
    }

    #[test]
    fn it_should_return_an_error_for_an_empty_description() {
        let mut model = make_test_model();
        let result = model.update_description(Language::English, "".to_string());
        assert!(result.is_err());
        let events = model.pull_events();
        assert_eq!(events.len(), 0, "no event should be emitted on error");
    }

    #[test]
    fn it_should_clear_blank_details_in_the_given_language() {
        let mut model = make_test_model();
        model.update_details(Language::Italian, " ".to_string());
        assert!(model.details.is_none());
        let events = model.pull_events();
        assert_eq!(events.len(), 1);
        match &events[0] {
            RailwayModelEvent::TranslationUpserted {
                lang,
                description,
                details,
                ..
            } => {
                assert_eq!(*lang, Language::Italian);
                assert!(description.is_none());
                assert_eq!(details.as_deref(), Some(""));
            }
            _ => panic!("expected TranslationUpserted"),
        }
    }

    #[test]
    fn it_should_cover_every_language_when_updating_texts() {
        let mut model = make_test_model();
        model
            .update_texts(
                LocalizedText::in_language(Language::German, " Lok "),
                LocalizedText::default(),
            )
            .expect("one description is enough");

        let texts: Vec<_> = model
            .pull_events()
            .into_iter()
            .map(|event| match event {
                RailwayModelEvent::TranslationUpserted {
                    lang, description, ..
                } => (lang, description.unwrap_or_default()),
                event => panic!("expected TranslationUpserted, got {event:?}"),
            })
            .collect();
        assert_eq!(
            texts,
            Language::ALL.map(|lang| {
                let text = if lang == Language::German { "Lok" } else { "" };
                (lang, text.to_string())
            })
        );
    }

    #[test]
    fn it_should_require_a_description_when_updating_texts() {
        let mut model = make_test_model();
        let details = LocalizedText::in_language(Language::English, "Details");
        assert!(
            model
                .update_texts(LocalizedText::default(), details)
                .is_err()
        );
        assert!(model.pull_events().is_empty());
    }

    #[test]
    fn it_should_emit_an_event_with_the_new_rolling_stock_values() {
        let mut model = make_test_model();
        let locomotive = make_test_locomotive();
        let id = locomotive.id.clone();
        model.rolling_stocks.push(locomotive);

        model
            .update_rolling_stock(&id, |rolling_stock| {
                rolling_stock.set_identification(Some("456".to_string()), None);
                Ok(())
            })
            .expect("rolling stock exists");

        assert_eq!(model.rolling_stocks[0].road_number.as_deref(), Some("456"));
        match model.pull_events().as_slice() {
            [RailwayModelEvent::RollingStockUpdated { rolling_stock, .. }] => {
                assert_eq!(*rolling_stock, model.rolling_stocks[0]);
            }
            events => panic!("expected RollingStockUpdated, got {events:?}"),
        }
    }

    #[test]
    fn it_should_leave_the_rolling_stock_unchanged_after_a_failed_update() {
        let mut model = make_test_model();
        let locomotive = make_test_locomotive();
        model.rolling_stocks.push(locomotive.clone());

        let result = model.update_rolling_stock(&locomotive.id, |rolling_stock| {
            rolling_stock.road_number = Some("456".to_string());
            Err(DomainError::validation("no"))
        });

        assert!(matches!(result, Err(DomainError::Validation { .. })));
        assert_eq!(model.rolling_stocks, vec![locomotive]);
        assert!(model.pull_events().is_empty());
    }

    #[test]
    fn it_should_return_not_found_when_updating_a_missing_rolling_stock() {
        let missing = make_test_locomotive().id;
        let result = make_test_model().update_rolling_stock(&missing, |_| Ok(()));
        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[test]
    fn it_should_emit_an_event_when_adding_a_rolling_stock() {
        let mut model = make_test_model();
        model.add_rolling_stock(make_test_locomotive());
        assert_eq!(model.rolling_stocks.len(), 1);
        assert!(matches!(
            model.pull_events().as_slice(),
            [RailwayModelEvent::RollingStockAdded { .. }]
        ));
    }

    // --- T022: US3 tests (update_scale, update_epoch) ---

    #[test]
    fn it_should_emit_an_event_when_updating_the_scale() {
        let mut model = make_test_model();
        model.update_scale(Scale::N);
        let events = model.pull_events();
        assert_eq!(events.len(), 1);
        match &events[0] {
            RailwayModelEvent::RailwayModelUpdated { changed, .. } => {
                assert_eq!(changed["scale"], "N");
            }
            _ => panic!("expected RailwayModelUpdated"),
        }
    }

    #[test]
    fn it_should_emit_an_event_when_updating_the_epoch() {
        let mut model = make_test_model();
        model.update_epoch(Epoch::from("IV"));
        let events = model.pull_events();
        assert_eq!(events.len(), 1);
        match &events[0] {
            RailwayModelEvent::RailwayModelUpdated { changed, .. } => {
                assert_eq!(changed["epoch"], "IV");
            }
            _ => panic!("expected RailwayModelUpdated"),
        }
    }

    #[test]
    fn it_should_record_and_clear_the_total_length_of_a_set() {
        let mut model = make_test_model();
        model.rolling_stocks = vec![make_test_locomotive(), make_test_locomotive()];
        let length = TotalLength::from_millimeters(919.into()).unwrap();

        model.update_total_length(Some(length)).unwrap();
        assert_eq!(model.total_length, Some(length));
        model.update_total_length(None).unwrap();
        assert_eq!(model.total_length, None);

        let changes: Vec<_> = model
            .pull_events()
            .into_iter()
            .map(|event| match event {
                RailwayModelEvent::RailwayModelUpdated { changed, .. } => changed,
                other => panic!("unexpected event {other:?}"),
            })
            .collect();
        assert_eq!(
            changes,
            vec![
                json!({ "total_length_mm": 919.0 }),
                json!({ "total_length_mm": null })
            ]
        );
    }

    #[test]
    fn it_should_refuse_a_total_length_on_a_single_vehicle_but_clear_it() {
        let mut model = make_test_model();
        model.rolling_stocks = vec![make_test_locomotive()];
        let length = TotalLength::from_millimeters(303.into()).unwrap();

        let result = model.update_total_length(Some(length));

        assert!(matches!(result, Err(DomainError::Validation { .. })));
        assert!(model.pending_events.is_empty());
        assert!(model.update_total_length(None).is_ok());
    }
}
