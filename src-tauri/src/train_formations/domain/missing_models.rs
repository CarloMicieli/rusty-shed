//! The places of the formations that no model at home takes yet.

use crate::prototypes::domain::prototype::{PrototypeFamily, PrototypeId, PrototypeView};
use crate::train_formations::domain::formation::matching::MatchRule;

/// A place without a model that the user has at home.
#[derive(Debug, Clone)]
pub struct MissingPlace {
    pub formation_id: String,
    pub formation_name: String,
    pub prototype: PrototypeView,
    pub match_rule: MatchRule,
}

/// A formation with places that a missing vehicle could take.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, specta::Type)]
pub struct MissingInFormation {
    pub formation_id: String,
    pub formation_name: String,
    pub count: u32,
}

/// The places that ask for the same vehicle, over all the formations.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct MissingModelView {
    /// The prototypes of the places: more than one only when any of the family is right.
    pub prototypes: Vec<PrototypeView>,
    pub match_rule: MatchRule,
    /// How many places there are. Two trains that need the same vehicle count as two.
    pub count: u32,
    pub formations: Vec<MissingInFormation>,
}

#[derive(PartialEq, Eq)]
enum Wanted {
    Prototype(PrototypeId),
    Family(PrototypeFamily),
}

impl From<&MissingPlace> for Wanted {
    fn from(place: &MissingPlace) -> Self {
        let prototype = &place.prototype;
        match (&prototype.family_code, place.match_rule) {
            (Some(code), MatchRule::Family) => Self::Family(PrototypeFamily::new(
                &prototype.railway_company_id,
                prototype.category,
                code,
            )),
            _ => Self::Prototype(prototype.id.clone()),
        }
    }
}

/// Groups the places by what they ask for, the most wanted first.
///
/// A place that accepts a family and one that needs a prototype of it are apart: they ask for
/// different things. Groups with the same count, and the formations, stay in the order of the
/// places.
pub fn group_missing(places: Vec<MissingPlace>) -> Vec<MissingModelView> {
    let mut groups: Vec<MissingModelView> = Vec::new();
    // In the order of the groups
    let mut wanted: Vec<Wanted> = Vec::new();
    for place in places {
        let key = Wanted::from(&place);
        let index = wanted.iter().position(|known| *known == key);
        let index = index.unwrap_or_else(|| {
            wanted.push(key);
            groups.push(MissingModelView {
                prototypes: Vec::new(),
                match_rule: place
                    .match_rule
                    .for_family(place.prototype.family_code.as_deref()),
                count: 0,
                formations: Vec::new(),
            });
            groups.len() - 1
        });
        let group = &mut groups[index];
        group.count += 1;
        if group.prototypes.iter().all(|p| p.id != place.prototype.id) {
            group.prototypes.push(place.prototype);
        }
        match group
            .formations
            .iter_mut()
            .find(|formation| formation.formation_id == place.formation_id)
        {
            Some(formation) => formation.count += 1,
            None => group.formations.push(MissingInFormation {
                formation_id: place.formation_id,
                formation_name: place.formation_name,
                count: 1,
            }),
        }
    }
    groups.sort_by_key(|group| std::cmp::Reverse(group.count));
    groups
}
