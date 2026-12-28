//! Compares a vehicle with the place in a train that it takes, or could take.
//!
//! The result never keeps a vehicle out of a place: it orders the models to choose from, and
//! marks the ones that are not what the real train had.

use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::livery::LiveryId;
use crate::prototypes::domain::prototype::{PrototypeFamily, PrototypeId, PrototypeView};
use crate::train_formations::domain::formation::place_details::PlaceDetails;
use serde::{Deserialize, Serialize};

/// Which vehicles are the right ones for a place.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, specta::Type,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "TEXT", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchRule {
    /// Only the prototype of the place.
    #[default]
    Prototype,
    /// Any prototype of the same family.
    Family,
}

impl MatchRule {
    /// The rule that counts. A prototype can lose its family after the place was set to accept
    /// all of it: only the prototype itself is right then.
    pub fn for_family(self, family_code: Option<&str>) -> Self {
        match family_code {
            Some(_) => self,
            None => Self::Prototype,
        }
    }
}

/// What tells one vehicle from another.
///
/// The type and the class are the ones of the vehicle itself, which may differ from those of its
/// prototype.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleProfile {
    pub prototype_id: PrototypeId,
    pub railway_company_id: RailwayCompanyId,
    pub category: RollingStockCategory,
    pub series_code: String,
    pub variant_code: Option<String>,
    pub family_code: Option<String>,
    /// Whether the prototype is one of the user, whose family may just not be there yet. The
    /// ones of the application are without a family when they have none.
    pub is_custom: bool,
    pub rolling_stock_type: Option<RollingStockType>,
    pub service_level: Option<ServiceLevel>,
    pub livery_id: Option<LiveryId>,
    pub road_number: Option<String>,
}

impl VehicleProfile {
    /// What a place asks for: its details win over the prototype.
    pub fn of_place(prototype: &PrototypeView, details: &PlaceDetails) -> Self {
        Self {
            prototype_id: prototype.id.clone(),
            railway_company_id: prototype.railway_company_id.clone(),
            category: prototype.category,
            series_code: prototype.series_code.clone(),
            variant_code: prototype.variant_code.clone(),
            family_code: prototype.family_code.clone(),
            is_custom: prototype.is_custom,
            rolling_stock_type: prototype.rolling_stock_type,
            service_level: details.service_level.or(prototype.service_level),
            livery_id: details.livery_id.clone(),
            road_number: details.road_number.clone(),
        }
    }

    fn family(&self) -> Option<PrototypeFamily> {
        self.family_code
            .as_deref()
            .map(|code| PrototypeFamily::new(&self.railway_company_id, self.category, code))
    }

    fn is_same_family(&self, other: &Self) -> bool {
        self.family().is_some() && self.family() == other.family()
    }

    fn is_same_company_and_category(&self, other: &Self) -> bool {
        self.railway_company_id == other.railway_company_id && self.category == other.category
    }
}

/// How well a vehicle fits a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchOutcome {
    /// It is what the place asks for.
    Meets,
    /// Something is known to be different.
    Substitute,
    /// Nothing is known to be different, but not everything is known.
    Unknown,
}

/// The groups in which the vehicles are offered for a place, the best ones first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Closeness {
    Prototype,
    /// The same family, with the same type and class.
    FamilyAndType,
    Family,
    Other,
}

/// Something that a place can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MatchAspect {
    Prototype,
    Type,
    ServiceLevel,
    Livery,
    RoadNumber,
}

/// The result of comparing a vehicle with a place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct VehicleMatch {
    pub outcome: MatchOutcome,
    pub closeness: Closeness,
    /// What is not as the place asks.
    pub different: Vec<MatchAspect>,
    /// What the place asks and the model doesn't say.
    pub unknown: Vec<MatchAspect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Finding {
    Same,
    Different,
    Unknown,
}

/// Compares a value. A place that doesn't ask for any accepts them all.
fn compare_value<T: PartialEq>(wanted: Option<T>, actual: Option<T>) -> Finding {
    match (wanted, actual) {
        (None, _) => Finding::Same,
        (Some(_), None) => Finding::Unknown,
        (Some(wanted), Some(actual)) if wanted == actual => Finding::Same,
        (Some(_), Some(_)) => Finding::Different,
    }
}

/// A road number without its separators, which everybody writes in another way.
fn comparable_number(number: &str) -> String {
    number
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn compare_prototype(wanted: &VehicleProfile, rule: MatchRule, actual: &VehicleProfile) -> Finding {
    if wanted.prototype_id == actual.prototype_id {
        return Finding::Same;
    }
    let is_known = match rule.for_family(wanted.family_code.as_deref()) {
        MatchRule::Family if wanted.is_same_family(actual) => return Finding::Same,
        MatchRule::Family => actual.family_code.is_some() || !actual.is_custom,
        // The model may be of the right series, but its prototype is only the class
        MatchRule::Prototype => {
            actual.series_code != wanted.series_code
                || actual.variant_code.is_some()
                || wanted.variant_code.is_none()
        }
    };
    if is_known || !wanted.is_same_company_and_category(actual) {
        Finding::Different
    } else {
        Finding::Unknown
    }
}

/// Compares a vehicle with what a place asks for.
///
/// Type and class count as well as the prototype: a couchette car or a van is no match for a day
/// coach of the same family. The livery and the road number count only when the place has them,
/// and never for the closeness.
pub fn compare(wanted: &VehicleProfile, rule: MatchRule, actual: &VehicleProfile) -> VehicleMatch {
    let rolling_stock_type = compare_value(wanted.rolling_stock_type, actual.rolling_stock_type);
    let service_level = compare_value(wanted.service_level, actual.service_level);
    let findings = [
        (
            MatchAspect::Prototype,
            compare_prototype(wanted, rule, actual),
        ),
        (MatchAspect::Type, rolling_stock_type),
        (MatchAspect::ServiceLevel, service_level),
        (
            MatchAspect::Livery,
            compare_value(wanted.livery_id.as_ref(), actual.livery_id.as_ref()),
        ),
        (
            MatchAspect::RoadNumber,
            compare_value(
                wanted.road_number.as_deref().map(comparable_number),
                actual.road_number.as_deref().map(comparable_number),
            ),
        ),
    ];
    let aspects = |wanted: Finding| -> Vec<MatchAspect> {
        findings
            .iter()
            .filter(|(_, finding)| *finding == wanted)
            .map(|(aspect, _)| *aspect)
            .collect()
    };
    let different = aspects(Finding::Different);
    let unknown = aspects(Finding::Unknown);
    let outcome = if !different.is_empty() {
        MatchOutcome::Substitute
    } else if !unknown.is_empty() {
        MatchOutcome::Unknown
    } else {
        MatchOutcome::Meets
    };

    let is_same_prototype = wanted.prototype_id == actual.prototype_id;
    let kind = [rolling_stock_type, service_level];
    let closeness = if is_same_prototype && !kind.contains(&Finding::Different) {
        Closeness::Prototype
    } else if !is_same_prototype && !wanted.is_same_family(actual) {
        Closeness::Other
    } else if kind == [Finding::Same, Finding::Same] {
        Closeness::FamilyAndType
    } else {
        Closeness::Family
    };

    VehicleMatch {
        outcome,
        closeness,
        different,
        unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::identifiers::Identifier;
    use crate::prototypes::domain::classification::{LocomotiveType, PassengerCarType};
    use pretty_assertions::assert_eq;

    use MatchAspect::{Prototype, ServiceLevel as Class, Type};
    use MatchOutcome::{Meets, Substitute, Unknown};

    fn profile(id: &str, category: RollingStockCategory, series: &str) -> VehicleProfile {
        VehicleProfile {
            prototype_id: PrototypeId::new_from_parts(&[id]),
            railway_company_id: RailwayCompanyId::new_from_parts(&["fs"]),
            category,
            series_code: series.to_string(),
            variant_code: None,
            family_code: None,
            is_custom: false,
            rolling_stock_type: None,
            service_level: None,
            livery_id: None,
            road_number: None,
        }
    }

    fn e656(variant: Option<&str>) -> VehicleProfile {
        let id = format!("fs-e656-{}", variant.unwrap_or("any"));
        VehicleProfile {
            variant_code: variant.map(str::to_string),
            family_code: Some("E.656".to_string()),
            rolling_stock_type: Some(RollingStockType::Locomotive(
                LocomotiveType::ElectricLocomotive,
            )),
            ..profile(&id, RollingStockCategory::Locomotive, "E.656")
        }
    }

    fn uic_x(series: &str, coach: PassengerCarType, class: Option<ServiceLevel>) -> VehicleProfile {
        VehicleProfile {
            family_code: Some("UIC-X".to_string()),
            rolling_stock_type: Some(RollingStockType::PassengerCar(coach)),
            service_level: class,
            ..profile(series, RollingStockCategory::PassengerCar, series)
        }
    }

    fn uic_x_1968() -> VehicleProfile {
        uic_x(
            "UIC-X Tipo 1968",
            PassengerCarType::CompartmentCoach,
            Some(ServiceLevel::Second),
        )
    }

    fn check(
        wanted: &VehicleProfile,
        rule: MatchRule,
        actual: &VehicleProfile,
        outcome: MatchOutcome,
        closeness: Closeness,
        aspects: &[MatchAspect],
    ) {
        let result = compare(wanted, rule, actual);
        assert_eq!(result.outcome, outcome, "{result:?}");
        assert_eq!(result.closeness, closeness, "{result:?}");
        let named = match outcome {
            Unknown => &result.unknown,
            _ => &result.different,
        };
        assert_eq!(named, aspects);
    }

    #[test]
    fn it_should_accept_only_the_prototype_or_its_whole_family() {
        let sixth = e656(Some("6"));
        let first = e656(Some("1"));
        use Closeness::FamilyAndType;

        for rule in [MatchRule::Prototype, MatchRule::Family] {
            check(&sixth, rule, &sixth, Meets, Closeness::Prototype, &[]);
        }
        check(
            &sixth,
            MatchRule::Prototype,
            &first,
            Substitute,
            FamilyAndType,
            &[Prototype],
        );
        check(&sixth, MatchRule::Family, &first, Meets, FamilyAndType, &[]);
    }

    #[test]
    fn it_should_not_know_the_series_of_a_model_that_has_only_a_class() {
        let sixth = e656(Some("6"));
        let any = e656(None);
        use Closeness::FamilyAndType;
        check(
            &sixth,
            MatchRule::Prototype,
            &any,
            Unknown,
            FamilyAndType,
            &[Prototype],
        );
        check(&sixth, MatchRule::Family, &any, Meets, FamilyAndType, &[]);
    }

    #[test]
    fn it_should_count_type_and_class_within_a_family() {
        let wanted = uic_x_1968();
        let first_class = uic_x(
            "UIC-X Tipo 1982",
            PassengerCarType::CompartmentCoach,
            Some(ServiceLevel::First),
        );
        let couchette = uic_x(
            "UIC-X Cuccette",
            PassengerCarType::Sleeperette,
            Some(ServiceLevel::Second),
        );
        let van = uic_x("UIC-X Bagagliaio", PassengerCarType::BaggageCar, None);
        let family = MatchRule::Family;
        let closeness = Closeness::Family;

        check(
            &wanted,
            family,
            &first_class,
            Substitute,
            closeness,
            &[Class],
        );
        check(&wanted, family, &couchette, Substitute, closeness, &[Type]);
        check(&wanted, family, &van, Substitute, closeness, &[Type]);
    }

    #[test]
    fn it_should_compare_the_type_of_the_vehicle_and_not_of_its_prototype() {
        let wanted = uic_x_1968();
        let couchette = VehicleProfile {
            rolling_stock_type: Some(RollingStockType::PassengerCar(
                PassengerCarType::Sleeperette,
            )),
            ..wanted.clone()
        };
        check(
            &wanted,
            MatchRule::Prototype,
            &couchette,
            Substitute,
            Closeness::Family,
            &[Type],
        );
    }

    #[test]
    fn it_should_not_take_missing_data_for_a_difference() {
        let wanted = uic_x_1968();
        let without_class = VehicleProfile {
            service_level: None,
            ..wanted.clone()
        };
        let rule = MatchRule::Prototype;
        let closeness = Closeness::Prototype;
        check(&wanted, rule, &without_class, Unknown, closeness, &[Class]);
        // The place doesn't ask for a class
        check(&without_class, rule, &wanted, Meets, closeness, &[]);
    }

    #[test]
    fn it_should_compare_the_livery_and_the_number_that_the_place_asks_for() {
        let vehicle = |livery: Option<&str>, number: Option<&str>| VehicleProfile {
            livery_id: livery.map(|livery| LiveryId::new_from_parts(&[livery])),
            road_number: number.map(str::to_string),
            ..e656(Some("6"))
        };
        let wanted = vehicle(Some("blue-grey"), Some("E.656.439"));
        let rule = MatchRule::Prototype;
        // It is still the best model to start from
        let closeness = Closeness::Prototype;
        let number = MatchAspect::RoadNumber;
        let livery = MatchAspect::Livery;

        let same = vehicle(Some("blue-grey"), Some("E 656 439"));
        check(&wanted, rule, &same, Meets, closeness, &[]);
        let other = vehicle(Some("xmpr"), Some("E.656.440"));
        check(
            &wanted,
            rule,
            &other,
            Substitute,
            closeness,
            &[livery, number],
        );
        let plain = vehicle(None, None);
        check(&wanted, rule, &plain, Unknown, closeness, &[livery, number]);
        check(&plain, rule, &other, Meets, closeness, &[]);
    }

    #[test]
    fn it_should_never_find_a_family_in_similar_names_or_other_companies() {
        let wanted = e656(Some("6"));
        let e655 = VehicleProfile {
            family_code: None,
            ..profile("fs-e655", RollingStockCategory::Locomotive, "E.655")
        };
        let of_the_user = VehicleProfile {
            is_custom: true,
            ..e655.clone()
        };
        let foreign = VehicleProfile {
            prototype_id: PrototypeId::new_from_parts(&["db-e656"]),
            railway_company_id: RailwayCompanyId::new_from_parts(&["db"]),
            ..wanted.clone()
        };
        let compared = |vehicle: &VehicleProfile| compare(&wanted, MatchRule::Family, vehicle);

        for vehicle in [&e655, &of_the_user, &foreign] {
            assert_eq!(compared(vehicle).closeness, Closeness::Other);
        }
        assert!(compared(&e655).different.contains(&Prototype));
        assert!(compared(&foreign).different.contains(&Prototype));
        // The user may not have given it a family yet
        assert_eq!(compared(&of_the_user).outcome, Unknown);
    }

    #[test]
    fn it_should_ask_for_the_prototype_once_the_family_is_gone() {
        let wanted = VehicleProfile {
            family_code: None,
            ..e656(Some("6"))
        };
        assert_eq!(MatchRule::Family.for_family(None), MatchRule::Prototype);
        assert_eq!(
            compare(&wanted, MatchRule::Family, &e656(Some("1"))).outcome,
            Substitute
        );
    }
}
