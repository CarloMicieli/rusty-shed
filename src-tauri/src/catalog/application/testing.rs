use crate::catalog::domain::manufacturer::{
    ManufacturerRepository, ManufacturerUowExt, MockManufacturerRepository,
};
use crate::catalog::domain::railway_company::{
    MockRailwayCompanyRepository, RailwayCompanyRepository, RailwayCompanyUowExt,
};
use crate::catalog::domain::railway_model::{
    CouplerRepository, CouplerUowExt, MockCouplerRepository, MockRailwayModelRepository,
    RailwayModelRepository, RailwayModelUowExt,
};
use crate::prototypes::domain::livery::{LiveryRepository, LiveryUowExt, MockLiveryRepository};
use crate::prototypes::domain::prototype::{
    MockPrototypeRepository, PrototypeRepository, PrototypeUowExt,
};
use std::collections::VecDeque;

/// A unit of work with a mock for each repository, to be asked for only once.
#[derive(Default)]
pub struct FakeUow {
    manufacturers_repo: Option<MockManufacturerRepository>,
    railway_companies_repo: Option<MockRailwayCompanyRepository>,
    /// One for each time the use case asks for it.
    railway_models_repo: VecDeque<MockRailwayModelRepository>,
    coupler_repo: Option<MockCouplerRepository>,
    prototype_repo: Option<MockPrototypeRepository>,
    livery_repo: Option<MockLiveryRepository>,
}

impl FakeUow {
    pub fn with_manufacturers_repo(manufacturers_repo: MockManufacturerRepository) -> Self {
        Self {
            manufacturers_repo: Some(manufacturers_repo),
            ..Default::default()
        }
    }

    pub fn with_railway_companies_repo(
        railway_companies_repo: MockRailwayCompanyRepository,
    ) -> Self {
        Self {
            railway_companies_repo: Some(railway_companies_repo),
            ..Default::default()
        }
    }

    pub fn with_railway_models_repo(railway_models_repo: MockRailwayModelRepository) -> Self {
        Self::default().and_railway_models(railway_models_repo)
    }

    pub fn with_coupler_repo(coupler_repo: MockCouplerRepository) -> Self {
        Self {
            coupler_repo: Some(coupler_repo),
            ..Default::default()
        }
    }

    pub fn and_railway_models(mut self, repository: MockRailwayModelRepository) -> Self {
        self.railway_models_repo.push_back(repository);
        self
    }

    pub fn and_prototypes(mut self, repository: MockPrototypeRepository) -> Self {
        self.prototype_repo = Some(repository);
        self
    }

    pub fn and_liveries(mut self, repository: MockLiveryRepository) -> Self {
        self.livery_repo = Some(repository);
        self
    }
}

impl ManufacturerUowExt for FakeUow {
    fn manufacturers_repo(&mut self) -> Box<dyn ManufacturerRepository + '_> {
        Box::new(
            self.manufacturers_repo
                .take()
                .expect("manufacturer repository already taken"),
        )
    }
}

impl RailwayCompanyUowExt for FakeUow {
    fn railway_companies_repo(&mut self) -> Box<dyn RailwayCompanyRepository + '_> {
        Box::new(
            self.railway_companies_repo
                .take()
                .expect("railway company repository already taken"),
        )
    }
}

impl RailwayModelUowExt for FakeUow {
    fn railway_model_repository(&mut self) -> Box<dyn RailwayModelRepository + '_> {
        Box::new(
            self.railway_models_repo
                .pop_front()
                .expect("railway model repository already taken"),
        )
    }
}

impl CouplerUowExt for FakeUow {
    fn coupler_repository(&mut self) -> Box<dyn CouplerRepository + '_> {
        Box::new(
            self.coupler_repo
                .take()
                .expect("coupler repository already taken"),
        )
    }
}

impl PrototypeUowExt for FakeUow {
    fn prototype_repository(&mut self) -> Box<dyn PrototypeRepository + '_> {
        Box::new(
            self.prototype_repo
                .take()
                .expect("prototype repository already taken"),
        )
    }
}

impl LiveryUowExt for FakeUow {
    fn livery_repository(&mut self) -> Box<dyn LiveryRepository + '_> {
        Box::new(
            self.livery_repo
                .take()
                .expect("livery repository already taken"),
        )
    }
}
