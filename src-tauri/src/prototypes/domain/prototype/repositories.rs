use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::prototypes::domain::prototype::{Prototype, PrototypeId, PrototypeView};

/// Persistence of the prototypes and of their translations.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait PrototypeRepository: Send + Sync {
    /// Every prototype, by company, class and sub-series.
    async fn find_views(&mut self, lang: Language) -> Result<Vec<PrototypeView>, DomainError>;

    async fn find_view_by_id(
        &mut self,
        id: &PrototypeId,
        lang: Language,
    ) -> Result<Option<PrototypeView>, DomainError>;

    async fn find_by_id(&mut self, id: &PrototypeId) -> Result<Option<Prototype>, DomainError>;

    async fn find_by_company(
        &mut self,
        id: &RailwayCompanyId,
    ) -> Result<Vec<Prototype>, DomainError>;

    /// Number of rolling stocks and formation elements that refer to a prototype.
    async fn find_usage_count(&mut self, id: &PrototypeId) -> Result<i64, DomainError>;

    /// Fails with [`DomainError::Conflict`] when the company has the class and sub-series already.
    async fn insert(&mut self, prototype: &Prototype) -> Result<(), DomainError>;

    /// Replaces a prototype, and brings what depends on it up to date: the rolling stocks that
    /// no longer differ from it, and the search index of their models.
    async fn update(&mut self, prototype: &Prototype) -> Result<(), DomainError>;

    /// Gives several prototypes the same family.
    async fn save_family(
        &mut self,
        ids: Vec<PrototypeId>,
        family_code: String,
    ) -> Result<(), DomainError>;

    async fn delete(&mut self, id: &PrototypeId) -> Result<(), DomainError>;
}

/// Gives access to the [`PrototypeRepository`] of a unit of work.
pub trait PrototypeUowExt: Send {
    fn prototype_repository(&mut self) -> Box<dyn PrototypeRepository + '_>;
}
