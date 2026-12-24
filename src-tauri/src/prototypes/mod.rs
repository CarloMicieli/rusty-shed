//! Prototypes module — the real vehicles, and the liveries of the railway companies.
//!
//! They are master data: a rolling stock of the catalogue and an element of a
//! train formation refer to a prototype instead of repeating its facts (ADR 13).
//! The module also owns how a real vehicle is classified: its category, its type
//! and its service level.
//!
//! ## Layers
//! - **domain**: `Prototype` and `Livery`, their classification, how a free text is
//!   matched to them, and the repository traits
//! - **application**: use cases to list, create, update and delete them
//! - **infrastructure**: SQLite repository implementations
//! - **interface**: Tauri command handlers
//!
//! ## Rules
//! - `catalog` depends on this module, and not the other way round. The only
//!   exception is `RailwayCompanyId`, as prototypes and liveries belong to a
//!   company. An architecture test checks it.
//! - What a rolling stock does with its prototype, as storing only what differs
//!   from it, belongs to `catalog`.
//!
//! ## Tables of other modules
//! The repositories also use tables they do not own:
//! - they count the rolling stocks and the formation elements that refer to a
//!   record, as one in use cannot be deleted;
//! - when a prototype changes, they clear the overrides that no longer differ from
//!   it, and bring the search index of the models up to date. This is done in the
//!   same transaction.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interface;
