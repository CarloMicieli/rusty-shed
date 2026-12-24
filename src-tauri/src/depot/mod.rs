//! Depot module — lists the vehicles the user has at home.
//!
//! The depot is a read-only view of the collection. It owns its read models and
//! its queries, but no data: `collecting` keeps the aggregate, its rules and
//! every write.
//!
//! ## Layers
//! - **application**: read models, the `DepotReader` port and the use cases
//! - **infrastructure**: SQLite queries on the tables owned by other modules
//! - **interface**: Tauri command handlers
//!
//! ## Why there is no domain layer
//! The boundaries of a feature do not have to match the ownership of the data.
//! The depot has no rules to protect, so an aggregate of its own would only give
//! the same data two owners. Its read models and its port are therefore in
//! `application`.
//!
//! ## Rules
//! - It queries the tables directly, and reads only what it shows. Going through
//!   the repositories of `collecting` would tie it to their entities, and load
//!   more than it needs.
//! - It shares only identifiers with `collecting`, and value types with
//!   `catalog`. An architecture test checks the imports from `collecting`.
//! - It never writes. Its commands use `AppState::read_session`, where SQLite
//!   refuses writes.
//! - If it ever needs a rule or a write of its own, that belongs to `collecting`,
//!   or the depot needs a domain layer.
//!
//! ## Trade-offs
//! - A change to the tables of the collection can also require a change to the
//!   queries here. The tests run on the real migrations to find it.
//! - The condition for a vehicle to be at home (not removed, not sold, not a
//!   preorder) is written in the SQL of the depot.

pub mod application;
pub mod infrastructure;
pub mod interface;
