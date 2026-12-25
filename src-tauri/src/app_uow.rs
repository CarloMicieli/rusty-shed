//! Application-level Unit of Work abstraction.
//!
//! By storing the factory as `Arc<dyn AppUowFactory>` in `AppState`, Tauri command handlers can
//! be tested without a real SQLite database.
//!
//! ## Production path
//! `AppState::new` creates a `SqliteUowFactory` which returns a boxed `SqliteUnitOfWork`
//! (implements every supertrait via the existing infra impls).
//!
//! ## Test path
//! Tests inject a custom `AppUowFactory` via `AppState::new_with_factory`, providing whatever
//! `AppUnitOfWork` implementation they need.

use crate::accessories::domain::railway_tracks::{
    TrackInventoryRepository, TrackProductRepository, TrackProductUowExt, TracksInventoryUowExt,
};
use crate::accessories::domain::scenery_kits::{
    SceneryInventoryRepository, SceneryInventoryUowExt, SceneryProductRepository,
};
use crate::backup::domain::{ExportRepository, ExportUowExt};
use crate::budget::domain::{BudgetRepository, BudgetUowExt};
use crate::catalog::domain::manufacturer::{ManufacturerRepository, ManufacturerUowExt};
use crate::catalog::domain::railway_company::{RailwayCompanyRepository, RailwayCompanyUowExt};
use crate::catalog::domain::railway_model::coupler_repository::{CouplerRepository, CouplerUowExt};
use crate::catalog::domain::railway_model::{RailwayModelRepository, RailwayModelUowExt};
use crate::collecting::domain::{CollectionRepository, CollectionUowExt};
use crate::core::infrastructure::error::CommandError;
use crate::dashboard::domain::{DashboardRepository, DashboardUowExt};
use crate::dcc_management::domain::{
    DccManagementUowExt, DecoderStockRepository, DigitalRollingStockRepository,
};
use crate::depot::application::{DepotReader, DepotUowExt};
use crate::maintenance::domain::{
    MaintenanceRepository, MaintenanceUowExt, SparePartsRepository, SparePartsUowExt,
};
use crate::prototypes::domain::livery::{LiveryRepository, LiveryUowExt};
use crate::prototypes::domain::prototype::{PrototypeRepository, PrototypeUowExt};
use crate::publications::domain::{PublicationRepository, PublicationsUowExt};
use crate::purchases::domain::{PurchaseValuesRepository, PurchaseValuesUowExt};
use crate::search::domain::{GlobalSearchRepository, GlobalSearchUowExt};
use crate::sellers::domain::{SellersRepository, SellersUowExt};
use crate::train_formations::domain::{TrainFormationsRepository, TrainFormationsUowExt};
use crate::wishlist::domain::WishlistUowExt;
use crate::wishlist::domain::repository::WishlistRepository;

/// A composite Unit of Work: a supertrait combining all the domain `*UowExt` traits, plus a
/// `commit` lifecycle method that replaces direct database commits.
///
/// Takes `self: Box<Self>` to ensure object safety and guarantee that
/// the transaction is consumed upon commit (preventing double-commits).
#[async_trait::async_trait]
pub trait AppUnitOfWork:
    BudgetUowExt
    + CollectionUowExt
    + CouplerUowExt
    + DashboardUowExt
    + ExportUowExt
    + DccManagementUowExt
    + DepotUowExt
    + GlobalSearchUowExt
    + LiveryUowExt
    + MaintenanceUowExt
    + ManufacturerUowExt
    + PrototypeUowExt
    + PublicationsUowExt
    + PurchaseValuesUowExt
    + RailwayCompanyUowExt
    + RailwayModelUowExt
    + SceneryInventoryUowExt
    + SellersUowExt
    + SparePartsUowExt
    + TracksInventoryUowExt
    + TrainFormationsUowExt
    + WishlistUowExt
    + Send
    + 'static
{
    async fn commit(self: Box<Self>) -> Result<(), CommandError>;
}

/// Read-only access to the repositories, for the queries (ADR 15).
///
/// All the statements of a session see the same state of the database: what was saved when it was
/// first read. It cannot be committed, and SQLite refuses its writes. Open one for each query and
/// drop it afterwards.
pub struct ReadSession(Box<dyn AppUnitOfWork>);

impl ReadSession {
    /// Wraps a unit of work, which must be on a connection that refuses to write.
    pub fn new(unit_of_work: Box<dyn AppUnitOfWork>) -> Self {
        Self(unit_of_work)
    }
}

// ---------------------------------------------------------------------------
// AppUnitOfWork impl for Box<dyn AppUnitOfWork>
// ---------------------------------------------------------------------------

#[async_trait::async_trait]
impl AppUnitOfWork for Box<dyn AppUnitOfWork> {
    async fn commit(self: Box<Self>) -> Result<(), CommandError> {
        (*self).commit().await
    }
}

// ---------------------------------------------------------------------------
// Forwarding impls – enable use cases bound on `U: XxxUowExt` to accept
// `Box<dyn AppUnitOfWork>` or `&mut Box<dyn AppUnitOfWork>`.
// ---------------------------------------------------------------------------

macro_rules! forward_uow_ext {
    ($target:ty, |$this:ident| $inner:expr; $($trait_name:ident :: $method_name:ident -> $repo_trait:ident $(+ $extra_bound:ident)?),* $(,)?) => {
        $(
            impl $trait_name for $target {
                fn $method_name(&mut self) -> Box<dyn $repo_trait $(+ $extra_bound)? + '_> {
                    let $this = self;
                    ($inner).$method_name()
                }
            }
        )*
    };
}

/// Implements every repository trait of a type by asking the unit of work inside it.
macro_rules! forward_every_uow_ext {
    ($target:ty, |$this:ident| $inner:expr) => {
        forward_uow_ext! { $target, |$this| $inner;
            BudgetUowExt :: budget_repo -> BudgetRepository,
            CouplerUowExt :: coupler_repository -> CouplerRepository,
            CollectionUowExt :: collections_repository -> CollectionRepository,
            DashboardUowExt :: dashboard_repository -> DashboardRepository,
            DepotUowExt :: depot_reader -> DepotReader,
            ExportUowExt :: export_repo -> ExportRepository,
            GlobalSearchUowExt :: global_search_repo -> GlobalSearchRepository,
            LiveryUowExt :: livery_repository -> LiveryRepository,
            MaintenanceUowExt :: maintenance_repository -> MaintenanceRepository + Send,
            ManufacturerUowExt :: manufacturers_repo -> ManufacturerRepository,
            PrototypeUowExt :: prototype_repository -> PrototypeRepository,
            PublicationsUowExt :: publications_repo -> PublicationRepository,
            PurchaseValuesUowExt :: purchase_values_repo -> PurchaseValuesRepository,
            RailwayCompanyUowExt :: railway_companies_repo -> RailwayCompanyRepository,
            RailwayModelUowExt :: railway_model_repository -> RailwayModelRepository,
            SellersUowExt :: sellers_repository -> SellersRepository,
            SparePartsUowExt :: spare_parts_repo -> SparePartsRepository,
            TrainFormationsUowExt :: train_formations_repo -> TrainFormationsRepository,
            WishlistUowExt :: wishlist_repository -> WishlistRepository,
        }

        impl DccManagementUowExt for $target {
            fn digital_rolling_stocks_repository(
                &mut self,
            ) -> Box<dyn DigitalRollingStockRepository + '_> {
                let $this = self;
                ($inner).digital_rolling_stocks_repository()
            }

            fn decoder_stock_repository(&mut self) -> Box<dyn DecoderStockRepository + '_> {
                let $this = self;
                ($inner).decoder_stock_repository()
            }
        }

        impl TracksInventoryUowExt for $target {
            fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_> {
                let $this = self;
                TracksInventoryUowExt::track_products_repo($inner)
            }

            fn track_inventories_repo(&mut self) -> Box<dyn TrackInventoryRepository + '_> {
                let $this = self;
                ($inner).track_inventories_repo()
            }
        }

        impl SceneryInventoryUowExt for $target {
            fn scenery_products_repo(&mut self) -> Box<dyn SceneryProductRepository + '_> {
                let $this = self;
                ($inner).scenery_products_repo()
            }

            fn scenery_inventories_repo(&mut self) -> Box<dyn SceneryInventoryRepository + '_> {
                let $this = self;
                ($inner).scenery_inventories_repo()
            }
        }

        /// Forwarding impl for the narrower `TrackProductUowExt`.
        impl TrackProductUowExt for $target {
            fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_> {
                TracksInventoryUowExt::track_products_repo(self)
            }
        }
    };
}

forward_every_uow_ext!(Box<dyn AppUnitOfWork>, |uow| &mut **uow);
forward_every_uow_ext!(ReadSession, |session| &mut *session.0);

// ---------------------------------------------------------------------------
// Factory trait
// ---------------------------------------------------------------------------

/// Creates a fresh `AppUnitOfWork` or `ReadSession` per command-handler invocation.
#[async_trait::async_trait]
pub trait AppUowFactory: Send + Sync + 'static {
    async fn create_uow(&self) -> Result<Box<dyn AppUnitOfWork>, CommandError>;

    async fn create_read_session(&self) -> Result<ReadSession, CommandError>;
}

// ---------------------------------------------------------------------------
// Test support
// ---------------------------------------------------------------------------

#[cfg(test)]
pub mod testing {
    use super::*;

    /// Factory closure type for mock repository creation.
    type RepoFactory<T> = Box<dyn FnMut() -> Box<T> + Send>;

    /// A flexible mock `AppUnitOfWork` for interface-layer testing.
    ///
    /// Supports both static repository instances (single access) and factory
    /// closures for scenarios requiring multiple repository accesses.
    #[derive(Default)]
    pub struct MockAppUow {
        budget: Option<RepoFactory<dyn BudgetRepository>>,
        collection: Option<RepoFactory<dyn CollectionRepository>>,
        coupler: Option<RepoFactory<dyn CouplerRepository>>,
        dashboard: Option<RepoFactory<dyn DashboardRepository>>,
        depot: Option<RepoFactory<dyn DepotReader>>,
        export: Option<RepoFactory<dyn ExportRepository>>,
        dcc_management: Option<RepoFactory<dyn DigitalRollingStockRepository>>,
        decoder_stock: Option<RepoFactory<dyn DecoderStockRepository>>,
        global_search: Option<RepoFactory<dyn GlobalSearchRepository>>,
        livery: Option<RepoFactory<dyn LiveryRepository>>,
        maintenance: Option<RepoFactory<dyn MaintenanceRepository + Send>>,
        manufacturer: Option<RepoFactory<dyn ManufacturerRepository>>,
        prototype: Option<RepoFactory<dyn PrototypeRepository>>,
        publications: Option<RepoFactory<dyn PublicationRepository>>,
        purchase_values: Option<RepoFactory<dyn PurchaseValuesRepository>>,
        railway_company: Option<RepoFactory<dyn RailwayCompanyRepository>>,
        railway_model: Option<RepoFactory<dyn RailwayModelRepository>>,
        scenery_product: Option<RepoFactory<dyn SceneryProductRepository>>,
        scenery_inventory: Option<RepoFactory<dyn SceneryInventoryRepository>>,
        sellers: Option<RepoFactory<dyn SellersRepository>>,
        spare_parts: Option<RepoFactory<dyn SparePartsRepository>>,
        track_product: Option<RepoFactory<dyn TrackProductRepository>>,
        track_inventory: Option<RepoFactory<dyn TrackInventoryRepository>>,
        train_formations: Option<RepoFactory<dyn TrainFormationsRepository>>,
        wishlist: Option<RepoFactory<dyn WishlistRepository>>,
    }

    impl MockAppUow {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn with_dashboard(mut self, r: impl DashboardRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn DashboardRepository>);
            self.dashboard = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::dashboard_repository already accessed"))
            }));
            self
        }

        pub fn with_depot(mut self, r: impl DepotReader + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn DepotReader>);
            self.depot = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::depot_reader already accessed"))
            }));
            self
        }

        pub fn with_dcc_management(
            mut self,
            r: impl DigitalRollingStockRepository + 'static,
        ) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn DigitalRollingStockRepository>);
            self.dcc_management = Some(Box::new(move || {
                opt.take().unwrap_or_else(|| {
                    panic!("MockAppUow::digital_rolling_stocks_repository already accessed")
                })
            }));
            self
        }

        pub fn with_decoder_stock(mut self, r: impl DecoderStockRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn DecoderStockRepository>);
            self.decoder_stock = Some(Box::new(move || {
                opt.take().unwrap_or_else(|| {
                    panic!("MockAppUow::decoder_stock_repository already accessed")
                })
            }));
            self
        }

        pub fn with_export(mut self, r: impl ExportRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn ExportRepository>);
            self.export = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::export_repo already accessed"))
            }));
            self
        }

        pub fn with_global_search(mut self, r: impl GlobalSearchRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn GlobalSearchRepository>);
            self.global_search = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::global_search_repo already accessed"))
            }));
            self
        }

        pub fn with_track_product(mut self, r: impl TrackProductRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn TrackProductRepository>);
            self.track_product = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::track_products_repo already accessed"))
            }));
            self
        }

        pub fn with_track_inventory(mut self, r: impl TrackInventoryRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn TrackInventoryRepository>);
            self.track_inventory = Some(Box::new(move || {
                opt.take().unwrap_or_else(|| {
                    panic!("MockAppUow::track_inventories_repo already accessed")
                })
            }));
            self
        }

        pub fn with_scenery_product(mut self, r: impl SceneryProductRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn SceneryProductRepository>);
            self.scenery_product = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::scenery_products_repo already accessed"))
            }));
            self
        }

        pub fn with_publications(mut self, r: impl PublicationRepository + 'static) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn PublicationRepository>);
            self.publications = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::publications_repo already accessed"))
            }));
            self
        }

        pub fn with_train_formations_repo(
            mut self,
            r: impl TrainFormationsRepository + 'static,
        ) -> Self {
            let mut opt = Some(Box::new(r) as Box<dyn TrainFormationsRepository>);
            self.train_formations = Some(Box::new(move || {
                opt.take()
                    .unwrap_or_else(|| panic!("MockAppUow::train_formations_repo already accessed"))
            }));
            self
        }

        pub fn with_export_factory<F>(mut self, factory: F) -> Self
        where
            F: FnMut() -> Box<dyn ExportRepository> + Send + 'static,
        {
            self.export = Some(Box::new(factory));
            self
        }

        // Additional repository builder helpers follow the same pattern...
    }

    macro_rules! get_or_panic {
        ($opt:expr, $name:literal) => {
            ($opt
                .as_mut()
                .unwrap_or_else(|| panic!("{} not configured", $name)))()
        };
    }

    impl BudgetUowExt for MockAppUow {
        fn budget_repo(&mut self) -> Box<dyn BudgetRepository + '_> {
            get_or_panic!(self.budget, "MockAppUow::budget_repo")
        }
    }
    impl CollectionUowExt for MockAppUow {
        fn collections_repository(&mut self) -> Box<dyn CollectionRepository + '_> {
            get_or_panic!(self.collection, "MockAppUow::collections_repository")
        }
    }
    impl CouplerUowExt for MockAppUow {
        fn coupler_repository(&mut self) -> Box<dyn CouplerRepository + '_> {
            get_or_panic!(self.coupler, "MockAppUow::coupler_repository")
        }
    }
    impl DashboardUowExt for MockAppUow {
        fn dashboard_repository(&mut self) -> Box<dyn DashboardRepository + '_> {
            get_or_panic!(self.dashboard, "MockAppUow::dashboard_repository")
        }
    }
    impl DepotUowExt for MockAppUow {
        fn depot_reader(&mut self) -> Box<dyn DepotReader + '_> {
            get_or_panic!(self.depot, "MockAppUow::depot_reader")
        }
    }
    impl ExportUowExt for MockAppUow {
        fn export_repo(&mut self) -> Box<dyn ExportRepository + '_> {
            get_or_panic!(self.export, "MockAppUow::export_repo")
        }
    }
    impl DccManagementUowExt for MockAppUow {
        fn digital_rolling_stocks_repository(
            &mut self,
        ) -> Box<dyn DigitalRollingStockRepository + '_> {
            get_or_panic!(
                self.dcc_management,
                "MockAppUow::digital_rolling_stocks_repository"
            )
        }

        fn decoder_stock_repository(&mut self) -> Box<dyn DecoderStockRepository + '_> {
            get_or_panic!(self.decoder_stock, "MockAppUow::decoder_stock_repository")
        }
    }
    impl GlobalSearchUowExt for MockAppUow {
        fn global_search_repo(&mut self) -> Box<dyn GlobalSearchRepository + '_> {
            get_or_panic!(self.global_search, "MockAppUow::global_search_repo")
        }
    }
    impl MaintenanceUowExt for MockAppUow {
        fn maintenance_repository(&mut self) -> Box<dyn MaintenanceRepository + Send + '_> {
            get_or_panic!(self.maintenance, "MockAppUow::maintenance_repository")
        }
    }
    impl ManufacturerUowExt for MockAppUow {
        fn manufacturers_repo(&mut self) -> Box<dyn ManufacturerRepository + '_> {
            get_or_panic!(self.manufacturer, "MockAppUow::manufacturers_repo")
        }
    }
    impl LiveryUowExt for MockAppUow {
        fn livery_repository(&mut self) -> Box<dyn LiveryRepository + '_> {
            get_or_panic!(self.livery, "MockAppUow::livery_repository")
        }
    }
    impl PrototypeUowExt for MockAppUow {
        fn prototype_repository(&mut self) -> Box<dyn PrototypeRepository + '_> {
            get_or_panic!(self.prototype, "MockAppUow::prototype_repository")
        }
    }
    impl RailwayCompanyUowExt for MockAppUow {
        fn railway_companies_repo(&mut self) -> Box<dyn RailwayCompanyRepository + '_> {
            get_or_panic!(self.railway_company, "MockAppUow::railway_companies_repo")
        }
    }
    impl RailwayModelUowExt for MockAppUow {
        fn railway_model_repository(&mut self) -> Box<dyn RailwayModelRepository + '_> {
            get_or_panic!(self.railway_model, "MockAppUow::railway_model_repository")
        }
    }
    impl SellersUowExt for MockAppUow {
        fn sellers_repository(&mut self) -> Box<dyn SellersRepository + '_> {
            get_or_panic!(self.sellers, "MockAppUow::sellers_repository")
        }
    }
    impl SparePartsUowExt for MockAppUow {
        fn spare_parts_repo(&mut self) -> Box<dyn SparePartsRepository + '_> {
            get_or_panic!(self.spare_parts, "MockAppUow::spare_parts_repo")
        }
    }
    impl PurchaseValuesUowExt for MockAppUow {
        fn purchase_values_repo(&mut self) -> Box<dyn PurchaseValuesRepository + '_> {
            get_or_panic!(self.purchase_values, "MockAppUow::purchase_values_repo")
        }
    }
    impl PublicationsUowExt for MockAppUow {
        fn publications_repo(&mut self) -> Box<dyn PublicationRepository + '_> {
            get_or_panic!(self.publications, "MockAppUow::publications_repo")
        }
    }
    impl SceneryInventoryUowExt for MockAppUow {
        fn scenery_products_repo(&mut self) -> Box<dyn SceneryProductRepository + '_> {
            get_or_panic!(self.scenery_product, "MockAppUow::scenery_products_repo")
        }

        fn scenery_inventories_repo(&mut self) -> Box<dyn SceneryInventoryRepository + '_> {
            get_or_panic!(
                self.scenery_inventory,
                "MockAppUow::scenery_inventories_repo"
            )
        }
    }
    impl TracksInventoryUowExt for MockAppUow {
        fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_> {
            get_or_panic!(self.track_product, "MockAppUow::track_products_repo")
        }

        fn track_inventories_repo(&mut self) -> Box<dyn TrackInventoryRepository + '_> {
            get_or_panic!(self.track_inventory, "MockAppUow::track_inventories_repo")
        }
    }
    impl TrackProductUowExt for MockAppUow {
        fn track_products_repo(&mut self) -> Box<dyn TrackProductRepository + '_> {
            get_or_panic!(self.track_product, "MockAppUow::track_products_repo")
        }
    }
    impl TrainFormationsUowExt for MockAppUow {
        fn train_formations_repo(&mut self) -> Box<dyn TrainFormationsRepository + '_> {
            get_or_panic!(self.train_formations, "MockAppUow::train_formations_repo")
        }
    }
    impl WishlistUowExt for MockAppUow {
        fn wishlist_repository(&mut self) -> Box<dyn WishlistRepository + '_> {
            get_or_panic!(self.wishlist, "MockAppUow::wishlist_repository")
        }
    }

    #[async_trait::async_trait]
    impl AppUnitOfWork for MockAppUow {
        async fn commit(self: Box<Self>) -> Result<(), CommandError> {
            Ok(())
        }
    }

    /// A single-use factory that returns a pre-built `MockAppUow`.
    pub struct OneShotFactory(std::sync::Mutex<Option<Box<dyn AppUnitOfWork>>>);

    impl OneShotFactory {
        pub fn new(uow: impl AppUnitOfWork) -> Self {
            Self(std::sync::Mutex::new(Some(Box::new(uow))))
        }
    }

    #[async_trait::async_trait]
    impl AppUowFactory for OneShotFactory {
        async fn create_uow(&self) -> Result<Box<dyn AppUnitOfWork>, CommandError> {
            self.0
                .lock()
                .expect("OneShotFactory lock poisoned")
                .take()
                .ok_or_else(|| CommandError::unknown("OneShotFactory: uow already consumed"))
        }

        async fn create_read_session(&self) -> Result<ReadSession, CommandError> {
            self.create_uow().await.map(ReadSession::new)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{MockAppUow, OneShotFactory};
    use super::*;
    use crate::backup::domain::{ExportUowExt, MockExportRepository};

    #[test]
    fn it_should_forward_export_repo_access_through_a_boxed_uow() {
        let mock_uow = MockAppUow::new().with_export(MockExportRepository::new());
        let mut uow: Box<dyn AppUnitOfWork> = Box::new(mock_uow);

        let _repo = ExportUowExt::export_repo(&mut uow);
    }

    #[tokio::test]
    async fn it_should_implement_app_unit_of_work_for_a_boxed_uow() {
        let mock_uow = MockAppUow::new();
        let uow: Box<dyn AppUnitOfWork> = Box::new(mock_uow);

        // Verifies Box<dyn AppUnitOfWork> can be passed to functions bounded on AppUnitOfWork
        let result = uow.commit().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn it_should_return_an_error_once_the_one_shot_factory_is_consumed() {
        let factory = OneShotFactory::new(MockAppUow::new());

        let first = factory.create_uow().await;
        assert!(first.is_ok());

        let second = factory.create_uow().await;
        assert!(second.is_err());
    }
}
