mod manage_liveries;
mod manage_prototypes;

#[cfg(test)]
mod testing;

pub use manage_liveries::{CreateLivery, DeleteLivery, GetLiveries, UpdateLivery};
pub use manage_prototypes::{
    CreatePrototype, DeletePrototype, GetPrototypes, PrototypeInput, UpdatePrototype,
};
