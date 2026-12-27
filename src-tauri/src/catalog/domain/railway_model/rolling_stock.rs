use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::domain::railway_model::{
    BodyShellType, ChassisType, Control, Coupling, CouplingSocket, DccInterface, FeatureFlag,
    LengthOverBuffers, Radius, RollingStockId, TechnicalSpecifications,
};
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::livery::{Livery, LiveryId};
use crate::prototypes::domain::prototype::{Prototype, PrototypeId};

/// A vehicle of a railway model.
///
/// What is true for the real vehicle comes from its prototype. The rolling stock only holds
/// what the model adds to it, and the few facts where it differs from the prototype.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollingStock {
    pub id: RollingStockId,
    pub prototype: RollingStockPrototype,
    pub livery_id: Option<LiveryId>,
    /// `None` unless it differs from the prototype.
    pub type_override: Option<RollingStockType>,
    /// `None` unless it differs from the prototype.
    pub service_level_override: Option<ServiceLevel>,
    /// The nickname of this very vehicle, as "Pirata" for the E.428.226.
    pub friendly_name: Option<String>,
    pub road_number: Option<String>,
    pub depot: Option<String>,
    pub length_over_buffers: Option<LengthOverBuffers>,
    pub technical_specifications: Option<TechnicalSpecifications>,
    pub dcc_interface: Option<DccInterface>,
    pub control: Option<Control>,
    pub is_dummy: bool,
}

/// What a rolling stock needs to know of its prototype.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollingStockPrototype {
    pub id: PrototypeId,
    pub railway_company_id: RailwayCompanyId,
    pub category: RollingStockCategory,
    pub series_code: String,
    pub rolling_stock_type: Option<RollingStockType>,
    pub service_level: Option<ServiceLevel>,
}

impl From<&Prototype> for RollingStockPrototype {
    fn from(prototype: &Prototype) -> Self {
        Self {
            id: prototype.id.clone(),
            railway_company_id: prototype.railway_company_id.clone(),
            category: prototype.category,
            series_code: prototype.series_code.clone(),
            rolling_stock_type: prototype.rolling_stock_type,
            service_level: prototype.service_level,
        }
    }
}

/// The facts where a rolling stock may differ from its prototype.
///
/// They are the values to show: the ones equal to those of the prototype are not stored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RollingStockOverrides {
    pub rolling_stock_type: Option<RollingStockType>,
    pub service_level: Option<ServiceLevel>,
    pub friendly_name: Option<String>,
}

/// The fields of the technical specification drawer, which replace the current ones.
#[derive(Debug, Clone, Default)]
pub struct RollingStockSpecPatch {
    pub road_number: Option<String>,
    pub depot: Option<String>,
    pub flywheel_fitted: Option<FeatureFlag>,
    pub body_shell: Option<BodyShellType>,
    pub chassis: Option<ChassisType>,
    pub interior_lights: Option<FeatureFlag>,
    pub lights: Option<FeatureFlag>,
    pub sprung_buffers: Option<FeatureFlag>,
    pub dcc_interface: Option<DccInterface>,
    pub control: Option<Control>,
    pub coupling_socket: Option<CouplingSocket>,
    pub close_couplers: Option<FeatureFlag>,
    pub digital_shunting: Option<FeatureFlag>,
    /// `None` leaves the current value.
    pub is_dummy: Option<bool>,
    pub minimum_radius: Option<Radius>,
}

/// A focused patch for control type, DCC interface, and length — applied without
/// touching any other technical specification fields.
#[derive(Debug, Clone)]
pub struct RollingStockDccPatch {
    pub control: Option<Control>,
    pub dcc_interface: Option<DccInterface>,
    pub length_over_buffers: Option<LengthOverBuffers>,
}

impl RollingStock {
    /// A rolling stock that is exactly as its prototype.
    pub fn new(prototype: &Prototype) -> Self {
        Self {
            id: RollingStockId::from_uuid(&uuid::Uuid::new_v4()),
            prototype: prototype.into(),
            livery_id: None,
            type_override: None,
            service_level_override: None,
            friendly_name: None,
            road_number: None,
            depot: None,
            length_over_buffers: None,
            technical_specifications: None,
            dcc_interface: None,
            control: None,
            is_dummy: false,
        }
    }

    pub fn category(&self) -> RollingStockCategory {
        self.prototype.category
    }

    pub fn rolling_stock_type(&self) -> Option<RollingStockType> {
        self.type_override.or(self.prototype.rolling_stock_type)
    }

    /// The service level of the prototype goes with its type, and not with another one.
    pub fn service_level(&self) -> Option<ServiceLevel> {
        match self.type_override {
            Some(_) => self.service_level_override,
            None => self.service_level_override.or(self.prototype.service_level),
        }
    }

    /// Whether vehicles of this category have a motor and a decoder.
    fn is_powered(&self) -> bool {
        matches!(
            self.category(),
            RollingStockCategory::Locomotive
                | RollingStockCategory::Railcar
                | RollingStockCategory::ElectricMultipleUnit
        )
    }

    /// Links another prototype.
    ///
    /// What differed from the old prototype does not apply to the new one, and the livery is
    /// kept only within the same company.
    pub fn change_prototype(&mut self, prototype: &Prototype) {
        if self.prototype.id == prototype.id {
            return;
        }
        if self.prototype.railway_company_id != prototype.railway_company_id {
            self.livery_id = None;
        }
        self.prototype = prototype.into();
        self.type_override = None;
        self.service_level_override = None;
        self.clear_powered_fields();
    }

    /// Sets the livery, which must belong to the company of the prototype.
    pub fn set_livery(&mut self, livery: Option<&Livery>) -> Result<(), DomainError> {
        if let Some(livery) = livery
            && livery.railway_company_id != self.prototype.railway_company_id
        {
            return Err(DomainError::business_rule(
                RefusalReason::ForeignLivery,
                format!(
                    "The livery {} belongs to another railway company",
                    livery.id
                ),
            ));
        }
        self.livery_id = livery.map(|livery| livery.id.clone());
        Ok(())
    }

    /// Sets type, service level and nickname, storing only what differs from the prototype.
    pub fn set_overrides(&mut self, overrides: RollingStockOverrides) -> Result<(), DomainError> {
        if let Some(value) = overrides.rolling_stock_type
            && value.category() != self.category()
        {
            return Err(DomainError::validation(format!(
                "'{value}' is not a type of {}",
                self.category()
            )));
        }
        if overrides.service_level.is_some() && !self.category().has_service_level() {
            return Err(DomainError::validation(format!(
                "A {} has no service level",
                self.category()
            )));
        }

        self.type_override = overrides
            .rolling_stock_type
            .filter(|value| Some(*value) != self.prototype.rolling_stock_type);
        self.service_level_override = overrides.service_level.filter(|value| {
            self.type_override.is_some() || Some(*value) != self.prototype.service_level
        });
        self.friendly_name = non_blank(overrides.friendly_name);
        Ok(())
    }

    pub fn set_identification(&mut self, road_number: Option<String>, depot: Option<String>) {
        self.road_number = non_blank(road_number);
        self.depot = non_blank(depot);
    }

    pub fn apply_specifications(&mut self, spec: RollingStockSpecPatch) {
        self.set_identification(spec.road_number, spec.depot);
        let coupling = Coupling {
            socket: spec.coupling_socket,
            close_couplers: spec.close_couplers,
            digital_shunting: spec.digital_shunting,
        };
        self.technical_specifications = Some(TechnicalSpecifications {
            minimum_radius: spec.minimum_radius,
            coupling: (coupling != Coupling::default()).then_some(coupling),
            flywheel_fitted: spec.flywheel_fitted,
            body_shell: spec.body_shell,
            chassis: spec.chassis,
            interior_lights: spec.interior_lights,
            lights: spec.lights,
            sprung_buffers: spec.sprung_buffers,
        });
        self.dcc_interface = spec.dcc_interface;
        self.control = spec.control;
        self.is_dummy = spec.is_dummy.unwrap_or(self.is_dummy);
        self.clear_powered_fields();
    }

    pub fn apply_dcc(&mut self, patch: RollingStockDccPatch) {
        self.dcc_interface = patch.dcc_interface;
        self.control = patch.control;
        self.length_over_buffers = patch.length_over_buffers;
        self.clear_powered_fields();
    }

    /// Clears what makes no sense for a vehicle without a motor.
    pub fn clear_powered_fields(&mut self) {
        if !self.is_powered() {
            self.dcc_interface = None;
            self.control = None;
            self.is_dummy = false;
        }
    }

    /// Return true if the rolling stock has a decoder, false otherwise
    pub fn with_decoder(&self) -> bool {
        self.control.is_some_and(|control| control.has_decoder())
    }
}

fn non_blank(text: Option<String>) -> Option<String> {
    text.map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

#[cfg(test)]
impl fake::Dummy<fake::Faker> for RollingStock {
    fn dummy_with_rng<R: rand::Rng + ?Sized>(_: &fake::Faker, _: &mut R) -> Self {
        Self::new(&Prototype::for_test(
            "fs-e444",
            RollingStockCategory::Locomotive,
            "E.444",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::identifiers::Identifier;
    use crate::core::domain::{Language, LocalizedText};
    use crate::prototypes::domain::classification::{
        FreightCarType, LocomotiveType, PassengerCarType, RailcarType,
    };
    use pretty_assertions::assert_eq;

    const OPEN_COACH: RollingStockType =
        RollingStockType::PassengerCar(PassengerCarType::OpenCoach);
    const DINING_CAR: RollingStockType =
        RollingStockType::PassengerCar(PassengerCarType::DiningCar);

    /// Second class open coaches by default.
    fn coach() -> RollingStock {
        let mut prototype =
            Prototype::for_test("fs-uic-x", RollingStockCategory::PassengerCar, "UIC-X");
        prototype.rolling_stock_type = Some(OPEN_COACH);
        prototype.service_level = Some(ServiceLevel::Second);
        RollingStock::new(&prototype)
    }

    fn locomotive() -> RollingStock {
        RollingStock::new(&locomotive_prototype())
    }

    fn locomotive_prototype() -> Prototype {
        let mut prototype =
            Prototype::for_test("fs-e656", RollingStockCategory::Locomotive, "E.656");
        prototype.rolling_stock_type = Some(RollingStockType::Locomotive(
            LocomotiveType::ElectricLocomotive,
        ));
        prototype
    }

    fn livery(company: &str) -> Livery {
        Livery::create(
            RailwayCompanyId::new_from_parts(&[company]),
            LocalizedText::in_language(Language::English, "Red"),
        )
        .expect("valid livery")
    }

    #[test]
    fn it_should_take_values_from_the_prototype() {
        let coach = coach();
        assert_eq!(coach.category(), RollingStockCategory::PassengerCar);
        assert_eq!(coach.rolling_stock_type(), Some(OPEN_COACH));
        assert_eq!(coach.service_level(), Some(ServiceLevel::Second));
    }

    #[test]
    fn it_should_override_only_what_differs_from_the_prototype() {
        let mut coach = coach();
        coach
            .set_overrides(RollingStockOverrides {
                rolling_stock_type: Some(OPEN_COACH),
                service_level: Some(ServiceLevel::First),
                friendly_name: Some(" ".to_string()),
            })
            .expect("valid");
        assert_eq!(coach.type_override, None);
        assert_eq!(coach.service_level_override, Some(ServiceLevel::First));
        assert_eq!(coach.friendly_name, None);

        coach
            .set_overrides(RollingStockOverrides {
                rolling_stock_type: Some(OPEN_COACH),
                service_level: Some(ServiceLevel::Second),
                friendly_name: None,
            })
            .expect("valid");
        assert_eq!(coach.service_level_override, None);
    }

    #[test]
    fn it_should_not_apply_the_prototype_service_level_to_another_type() {
        let mut coach = coach();
        let mut overrides = RollingStockOverrides {
            rolling_stock_type: Some(DINING_CAR),
            ..Default::default()
        };
        coach.set_overrides(overrides.clone()).expect("valid");
        assert_eq!(coach.rolling_stock_type(), Some(DINING_CAR));
        assert_eq!(coach.service_level(), None);

        overrides.service_level = Some(ServiceLevel::Second);
        coach.set_overrides(overrides).expect("valid");
        assert_eq!(coach.service_level(), Some(ServiceLevel::Second));
    }

    #[test]
    fn it_should_require_overrides_valid_for_the_category() {
        let trailer = RollingStockType::Railcar(RailcarType::TrailerCar);
        let gondola = RollingStockType::FreightCar(FreightCarType::Gondola);
        for value in [trailer, gondola, OPEN_COACH] {
            let result = locomotive().set_overrides(RollingStockOverrides {
                rolling_stock_type: Some(value),
                ..Default::default()
            });
            assert!(matches!(result, Err(DomainError::Validation { .. })));
        }
        let result = locomotive().set_overrides(RollingStockOverrides {
            service_level: Some(ServiceLevel::First),
            ..Default::default()
        });
        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[test]
    fn it_should_require_the_livery_to_belong_to_the_same_company() {
        let mut locomotive = locomotive();
        locomotive
            .set_livery(Some(&livery("fs")))
            .expect("same company");
        assert!(locomotive.livery_id.is_some());

        let result = locomotive.set_livery(Some(&livery("db")));
        assert!(matches!(result, Err(DomainError::BusinessRule { .. })));

        locomotive.set_livery(None).expect("no livery");
        assert_eq!(locomotive.livery_id, None);
    }

    #[test]
    fn it_should_drop_overrides_and_keep_the_livery_on_prototype_change() {
        let mut coach = coach();
        coach.set_livery(Some(&livery("fs"))).expect("same company");
        coach
            .set_overrides(RollingStockOverrides {
                rolling_stock_type: Some(DINING_CAR),
                ..Default::default()
            })
            .expect("valid");

        coach.change_prototype(&locomotive_prototype());
        assert_eq!(coach.category(), RollingStockCategory::Locomotive);
        assert_eq!(coach.type_override, None);
        assert!(coach.livery_id.is_some());

        let mut other = locomotive_prototype();
        other.id = PrototypeId::new_from_parts(&["db-103"]);
        other.railway_company_id = RailwayCompanyId::new_from_parts(&["db"]);
        coach.change_prototype(&other);
        assert_eq!(coach.livery_id, None);
    }

    #[test]
    fn it_should_allow_decoder_and_dummy_only_with_a_motor() {
        let patch = RollingStockSpecPatch {
            control: Some(Control::DccSound),
            dcc_interface: Some(DccInterface::Plux22),
            is_dummy: Some(true),
            ..Default::default()
        };

        let mut locomotive = locomotive();
        locomotive.apply_specifications(patch.clone());
        assert!(locomotive.with_decoder());
        assert_eq!(locomotive.dcc_interface, Some(DccInterface::Plux22));
        assert!(locomotive.is_dummy);

        let mut coach = coach();
        coach.apply_specifications(patch);
        assert!(!coach.with_decoder());
        assert_eq!(coach.dcc_interface, None);
        assert!(!coach.is_dummy);
    }

    #[test]
    fn it_should_replace_specifications_and_keep_the_dummy_flag() {
        let mut locomotive = locomotive();
        locomotive.is_dummy = true;
        locomotive.apply_specifications(RollingStockSpecPatch {
            road_number: Some("E.656.001".to_string()),
            depot: Some(" ".to_string()),
            coupling_socket: Some(CouplingSocket::Nem362),
            ..Default::default()
        });
        assert_eq!(locomotive.road_number.as_deref(), Some("E.656.001"));
        assert_eq!(locomotive.depot, None);
        assert!(locomotive.is_dummy);
        let specifications = locomotive.technical_specifications.expect("specifications");
        assert_eq!(
            specifications.coupling.and_then(|coupling| coupling.socket),
            Some(CouplingSocket::Nem362)
        );
    }

    #[test]
    fn it_should_leave_other_fields_alone_on_a_dcc_patch() {
        let mut locomotive = locomotive();
        locomotive.road_number = Some("1".to_string());
        locomotive.apply_dcc(RollingStockDccPatch {
            control: Some(Control::DccReady),
            dcc_interface: None,
            length_over_buffers: None,
        });
        assert_eq!(locomotive.control, Some(Control::DccReady));
        assert_eq!(locomotive.road_number.as_deref(), Some("1"));
        assert!(!locomotive.with_decoder());
    }
}
