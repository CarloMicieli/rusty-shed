use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::prototypes::domain::livery::{Livery, LiveryId, LiveryView};

/// Persistence of the liveries and of their names.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait LiveryRepository: Send + Sync {
    /// Every livery, by company and name.
    async fn find_views(&mut self, lang: Language) -> Result<Vec<LiveryView>, DomainError>;

    async fn find_view_by_id(
        &mut self,
        id: &LiveryId,
        lang: Language,
    ) -> Result<Option<LiveryView>, DomainError>;

    async fn find_by_id(&mut self, id: &LiveryId) -> Result<Option<Livery>, DomainError>;

    async fn find_by_company(&mut self, id: &RailwayCompanyId) -> Result<Vec<Livery>, DomainError>;

    /// Number of rolling stocks with a livery.
    async fn find_usage_count(&mut self, id: &LiveryId) -> Result<i64, DomainError>;

    /// Fails with [`DomainError::Conflict`] when the company has a livery with the same code.
    async fn insert(&mut self, livery: &Livery) -> Result<(), DomainError>;

    /// Replaces the names, and brings the search index up to date.
    async fn update(&mut self, livery: &Livery) -> Result<(), DomainError>;

    async fn delete(&mut self, id: &LiveryId) -> Result<(), DomainError>;
}

/// Gives access to the [`LiveryRepository`] of a unit of work.
pub trait LiveryUowExt: Send {
    fn livery_repository(&mut self) -> Box<dyn LiveryRepository + '_>;
}
