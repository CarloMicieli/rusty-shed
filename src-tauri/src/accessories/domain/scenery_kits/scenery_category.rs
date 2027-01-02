use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;
use strum_macros::{EnumIter, EnumString, IntoStaticStr};

/// What kind of product a scenery product is.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    EnumIter,
    EnumString,
    IntoStaticStr,
    specta::Type,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum SceneryCategory {
    Cars,
    Trucks,
    Buses,
    Ballast,
    BridgesAndAccessories,
    Walls,
    WallsAndFences,
    FinishedTerrain,
    StreetsAndPlaces,
    Plants,
    Trees,
    RailwayBuildings,
    Stations,
    Castle,
    Farm,
    Houses,
    TradeAndIndustry,
    Doors,
    Roofs,
    Camping,
    FunfairAndZoo,
    FireBrigade,
    PoliceAccessories,
    Decoration,
    DecorationScenes,
    Goods,
    Paints,
    Glues,
}

/// Brings together the categories that are alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, specta::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SceneryCategoryGroup {
    RoadVehicles,
    BallastAndTrackbed,
    BridgesAndInfrastructure,
    TerrainAndGroundwork,
    Flora,
    RailwayStructures,
    BuildingsAndArchitecture,
    BuildingComponents,
    LeisureAndAttractions,
    CivicAndEmergencyServices,
    PropsCargoAndVignettes,
    PaintsAndGlues,
}

impl SceneryCategory {
    /// The code used in the database and in archives.
    pub fn as_code(self) -> &'static str {
        self.into()
    }

    /// The group that the category belongs to.
    pub fn group(self) -> SceneryCategoryGroup {
        match self {
            Self::Cars | Self::Trucks | Self::Buses => SceneryCategoryGroup::RoadVehicles,
            Self::Ballast => SceneryCategoryGroup::BallastAndTrackbed,
            Self::BridgesAndAccessories | Self::Walls | Self::WallsAndFences => {
                SceneryCategoryGroup::BridgesAndInfrastructure
            }
            Self::FinishedTerrain | Self::StreetsAndPlaces => {
                SceneryCategoryGroup::TerrainAndGroundwork
            }
            Self::Plants | Self::Trees => SceneryCategoryGroup::Flora,
            Self::RailwayBuildings | Self::Stations => SceneryCategoryGroup::RailwayStructures,
            Self::Castle | Self::Farm | Self::Houses | Self::TradeAndIndustry => {
                SceneryCategoryGroup::BuildingsAndArchitecture
            }
            Self::Doors | Self::Roofs => SceneryCategoryGroup::BuildingComponents,
            Self::Camping | Self::FunfairAndZoo => SceneryCategoryGroup::LeisureAndAttractions,
            Self::FireBrigade | Self::PoliceAccessories => {
                SceneryCategoryGroup::CivicAndEmergencyServices
            }
            Self::Decoration | Self::DecorationScenes | Self::Goods => {
                SceneryCategoryGroup::PropsCargoAndVignettes
            }
            Self::Paints | Self::Glues => SceneryCategoryGroup::PaintsAndGlues,
        }
    }
}

/// A group with its categories, in the order to offer them.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SceneryCategories {
    pub group: SceneryCategoryGroup,
    pub categories: Vec<SceneryCategory>,
}

impl SceneryCategories {
    /// Every category, under its group.
    pub fn all() -> Vec<Self> {
        SceneryCategoryGroup::iter()
            .map(|group| Self {
                group,
                categories: SceneryCategory::iter()
                    .filter(|category| category.group() == group)
                    .collect(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_use_the_same_code_in_json_and_in_the_database() {
        for category in SceneryCategory::iter() {
            let code = category.as_code();
            assert_eq!(SceneryCategory::try_from(code), Ok(category));
            assert_eq!(
                serde_json::to_string(&category).unwrap(),
                format!("\"{code}\"")
            );
        }
        assert_eq!(
            SceneryCategory::WallsAndFences.as_code(),
            "WALLS_AND_FENCES"
        );
    }

    #[test]
    fn it_should_reject_unknown_categories() {
        for code in ["", "SPACESHIPS", "trees"] {
            assert!(SceneryCategory::try_from(code).is_err(), "{code}");
        }
    }

    #[test]
    fn it_should_give_every_group_its_categories() {
        let all = SceneryCategories::all();
        assert_eq!(all[0].group, SceneryCategoryGroup::RoadVehicles);
        assert_eq!(
            all[0].categories,
            [
                SceneryCategory::Cars,
                SceneryCategory::Trucks,
                SceneryCategory::Buses
            ]
        );
        assert!(all.iter().all(|group| !group.categories.is_empty()));
        let listed: usize = all.iter().map(|group| group.categories.len()).sum();
        assert_eq!(listed, SceneryCategory::iter().count());
    }
}
