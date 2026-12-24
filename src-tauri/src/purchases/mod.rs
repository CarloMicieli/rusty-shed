//! Purchases module: records products of different kinds bought together.
//!
//! It only coordinates. Every kind of product keeps its own purchases, rules and
//! tables in its module, and nothing links them once they are recorded. This
//! module runs their use cases in one unit of work, so that a purchase is
//! recorded as a whole or not at all.
//!
//! It is apart from `collecting` because `maintenance` and other modules used
//! here already depend on the collection.
//!
//! It also values every purchase in the currency of the user, whatever it was
//! paid in: the rate is asked for before the unit of work is opened, and the value
//! is saved in it, right after the purchase.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interface;
