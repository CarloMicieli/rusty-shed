use crate::prototypes::domain::livery::{LiveryRepository, LiveryUowExt, MockLiveryRepository};
use crate::prototypes::domain::prototype::{
    MockPrototypeRepository, PrototypeRepository, PrototypeUowExt,
};

/// A unit of work with a mock for each repository, to be asked for only once.
#[derive(Default)]
pub struct FakeUow {
    prototype_repo: Option<MockPrototypeRepository>,
    livery_repo: Option<MockLiveryRepository>,
}

impl FakeUow {
    pub fn with_prototypes(repository: MockPrototypeRepository) -> Self {
        Self {
            prototype_repo: Some(repository),
            ..Default::default()
        }
    }

    pub fn with_liveries(repository: MockLiveryRepository) -> Self {
        Self {
            livery_repo: Some(repository),
            ..Default::default()
        }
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
