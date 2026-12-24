//! Catalogue module — manages the railway model catalogue.
//!
//! This is the central bounded context for the models on the market. It owns the
//! master definitions of manufacturers, scales, railway companies, and railway
//! models. Other modules (collecting, wishlist, etc.) reference catalogue entities
//! by ID but never mutate them.
//!
//! The real vehicles that the models reproduce, and their liveries, belong to
//! `prototypes`. The rolling stocks refer to them.
//!
//! ## Layers
//! - **domain**: aggregate roots (`RailwayModel`), value objects, and repository traits
//! - **application**: use-case services (create/update/delete/query models)
//! - **infrastructure**: SQLite repository implementations
//! - **interface**: Tauri command handlers + specta-annotated input/output types

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interface;
