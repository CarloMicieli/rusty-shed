use super::{
    Isbn, MagazineSeries, MagazineSeriesId, Ownership, Publication, PublicationEntry,
    PublicationId, PublicationPurchase,
};
use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;

#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait PublicationRepository: Send + Sync {
    async fn find_all(&mut self) -> Result<Vec<PublicationEntry>, DomainError>;

    async fn find_by_id(
        &mut self,
        id: &PublicationId,
    ) -> Result<Option<PublicationEntry>, DomainError>;

    async fn find_id_by_isbn(&mut self, isbn: &Isbn) -> Result<Option<PublicationId>, DomainError>;

    /// Finds an issue by its number, ignoring case, and the year it came out.
    async fn find_id_by_issue(
        &mut self,
        series_id: &MagazineSeriesId,
        number: &str,
        year: i32,
    ) -> Result<Option<PublicationId>, DomainError>;

    /// Inserts a publication; the series of a magazine issue must already exist.
    async fn insert(&mut self, publication: &Publication) -> Result<(), DomainError>;

    /// Changes the metadata of a publication. Its type and ownership stay the same.
    async fn update(&mut self, publication: &Publication) -> Result<(), DomainError>;

    /// Returns whether there was such a publication.
    async fn delete(&mut self, id: &PublicationId) -> Result<bool, DomainError>;

    /// Replaces the description of a publication in one language; `None` removes it.
    async fn set_description<'a>(
        &mut self,
        id: &PublicationId,
        language: Language,
        description: Option<&'a str>,
    ) -> Result<(), DomainError>;

    /// Replaces the ownership of a publication; `None` when neither owned nor wanted.
    async fn set_ownership<'a>(
        &mut self,
        id: &PublicationId,
        ownership: Option<&'a Ownership>,
    ) -> Result<(), DomainError>;

    /// Replaces the purchase of a publication; `None` removes it.
    async fn set_purchase<'a>(
        &mut self,
        id: &PublicationId,
        purchase: Option<&'a PublicationPurchase>,
    ) -> Result<(), DomainError>;

    async fn find_all_series(&mut self) -> Result<Vec<MagazineSeries>, DomainError>;

    async fn find_series_by_id(
        &mut self,
        id: &MagazineSeriesId,
    ) -> Result<Option<MagazineSeries>, DomainError>;

    /// Finds a magazine by its name, ignoring case.
    async fn find_series_by_name(
        &mut self,
        name: &str,
    ) -> Result<Option<MagazineSeries>, DomainError>;

    async fn insert_series(&mut self, series: &MagazineSeries) -> Result<(), DomainError>;

    /// Changes the name and the publisher of a magazine.
    async fn update_series(&mut self, series: &MagazineSeries) -> Result<(), DomainError>;

    /// Deletes the magazines left without issues.
    async fn delete_empty_series(&mut self) -> Result<(), DomainError>;
}

/// Extension trait for the Unit of Work to access publications.
pub trait PublicationsUowExt: Send {
    fn publications_repo(&mut self) -> Box<dyn PublicationRepository + '_>;
}
