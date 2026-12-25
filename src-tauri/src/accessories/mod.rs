//! Accessories module — the inventory items that are not rolling stock.
//!
//! Every kind of accessory is a sub-feature: `railway_tracks` for the tracks,
//! `scenery_kits` for buildings, kits and landscape materials. Each layer has a
//! folder for every sub-feature.
//!
//! ## Layers
//! - **domain**: aggregate roots (`TrackInventory`, `SceneryInventory`), products,
//!   value objects, views and repository traits
//! - **application**: use cases to manage the products, the inventories and their
//!   purchases
//! - **infrastructure**: SQLite repository implementations
//! - **interface**: Tauri command handlers and their arguments

pub mod application;
pub mod domain;
pub(crate) mod infrastructure;
pub mod interface;
