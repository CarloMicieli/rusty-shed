mod depot_reader;
mod depot_view;
mod get_depot;

pub use depot_reader::DepotReader;
pub use depot_reader::DepotUowExt;
pub use depot_view::DepotRollingStockView;
pub use depot_view::DepotView;
pub use get_depot::GetDepot;

#[cfg(test)]
pub use depot_reader::MockDepotReader;
