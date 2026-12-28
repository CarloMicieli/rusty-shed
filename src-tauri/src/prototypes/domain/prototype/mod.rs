//! Prototypes domain: the real vehicles that rolling stocks reproduce.
mod matching;
#[allow(clippy::module_inception)]
mod prototype;
mod prototype_id;
mod prototype_view;
mod repositories;

pub use matching::{
    comparable, find_by_road_number, find_matching, is_series_number, variant_code_of,
};
pub use prototype::{Prototype, PrototypeFamily, PrototypeTexts, free_id};
pub use prototype_id::PrototypeId;
pub use prototype_view::PrototypeView;
pub use repositories::{PrototypeRepository, PrototypeUowExt};

#[cfg(test)]
pub use repositories::MockPrototypeRepository;
