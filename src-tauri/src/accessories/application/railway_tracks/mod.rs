#![allow(dead_code)]
#![allow(unused_imports)]

mod add_item;
mod add_purchase;
mod choose_inventory;
mod create_track_inventory;
mod create_track_product;
mod delete_purchase;
mod delete_track_inventory;
mod get_track_inventories;
mod get_track_inventory;
mod get_track_products;
mod inputs;
mod rename_track_inventory;
mod set_item_quantities;
mod update_purchase;
mod update_track_product;

pub use add_item::AddTrackItemUseCase;
pub use add_purchase::AddTrackPurchaseUseCase;
pub use choose_inventory::ChooseTrackInventoryUseCase;
pub use create_track_inventory::CreateTrackInventoryUseCase;
pub use create_track_product::CreateTrackProductUseCase;
pub use delete_purchase::DeleteTrackPurchaseUseCase;
pub use delete_track_inventory::DeleteTrackInventoryUseCase;
pub use get_track_inventories::GetTrackInventoriesQuery;
pub use get_track_inventory::GetTrackInventoryQuery;
pub use get_track_products::GetTrackProductsQuery;
pub use inputs::AddTrackItemInput;
pub use inputs::AddTrackPurchaseInput;
pub use inputs::CreateTrackProductInput;
pub use inputs::NewTrackInventoryInput;
pub use inputs::RenameTrackInventoryInput;
pub use inputs::SetTrackItemQuantitiesInput;
pub use inputs::UpdateTrackProductInput;
pub use inputs::UpdateTrackPurchaseInput;
pub use rename_track_inventory::RenameTrackInventoryUseCase;
pub use set_item_quantities::SetTrackItemQuantitiesUseCase;
pub use update_purchase::UpdateTrackPurchaseUseCase;
pub use update_track_product::UpdateTrackProductUseCase;
// View types live in the domain layer and are re-exported here for convenience.
pub use crate::accessories::domain::railway_tracks::{
    TrackInventoryItemView, TrackInventoryListItem, TrackInventoryView, TrackProductView,
    TrackPurchaseView,
};
