use crate::maintenance::domain::{
    MaintenanceRepository, MaintenanceUowExt, MockMaintenanceRepository, MockSparePartsRepository,
    SparePartsRepository, SparePartsUowExt,
};

#[derive(Default)]
pub struct FakeUow {
    repo: Option<MockMaintenanceRepository>,
    spare_parts: Option<MockSparePartsRepository>,
}

impl FakeUow {
    pub fn new(repo: MockMaintenanceRepository) -> Self {
        Self {
            repo: Some(repo),
            spare_parts: None,
        }
    }

    pub fn with_repo(repo: MockMaintenanceRepository) -> Self {
        Self::new(repo)
    }

    pub fn with_spare_parts(mut self, repo: MockSparePartsRepository) -> Self {
        self.spare_parts = Some(repo);
        self
    }
}

impl MaintenanceUowExt for FakeUow {
    fn maintenance_repository(&mut self) -> Box<dyn MaintenanceRepository + Send + '_> {
        Box::new(
            self.repo
                .take()
                .expect("maintenance repository already taken"),
        )
    }
}

impl SparePartsUowExt for FakeUow {
    fn spare_parts_repo(&mut self) -> Box<dyn SparePartsRepository + '_> {
        Box::new(
            self.spare_parts
                .take()
                .expect("spare parts repository already taken"),
        )
    }
}
