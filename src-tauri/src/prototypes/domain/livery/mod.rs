//! Prototypes domain: the liveries of each railway company.
#[allow(clippy::module_inception)]
mod livery;
mod livery_id;
mod repositories;

pub use livery::{Livery, LiveryView};
pub use livery_id::LiveryId;
pub use repositories::{LiveryRepository, LiveryUowExt};

#[cfg(test)]
pub use repositories::MockLiveryRepository;
