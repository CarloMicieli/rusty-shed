//! Purchases module: records products of different kinds bought together.
//!
//! It only coordinates. Every kind of product keeps its own purchases, rules and
//! tables in its module, and nothing links them once they are recorded. This
//! module runs their use cases in one unit of work, so that a purchase is
//! recorded as a whole or not at all.
//!
//! It is apart from `collecting` because `maintenance` and other modules used
//! here already depend on the collection.

pub mod application;
pub mod interface;
