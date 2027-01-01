use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::publications::domain::{
    MagazineSeriesId, MagazineSeriesView, PublicationDetails, PublicationView, PublicationsUowExt,
    find_missing_issues,
};
use std::collections::HashMap;

/// Returns all the publications, books and magazine issues alike, described in a language.
pub struct GetPublicationsQuery;

impl GetPublicationsQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        language: Language,
    ) -> Result<Vec<PublicationView>, DomainError>
    where
        U: PublicationsUowExt,
    {
        let entries = unit_of_work.publications_repo().find_all().await?;
        Ok(entries
            .into_iter()
            .map(|entry| entry.into_view(language))
            .collect())
    }
}

/// Returns the magazines, by name, with the numbers missing between their issues.
pub struct GetMagazineSeriesQuery;

impl GetMagazineSeriesQuery {
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(unit_of_work: &mut U) -> Result<Vec<MagazineSeriesView>, DomainError>
    where
        U: PublicationsUowExt,
    {
        let mut repo = unit_of_work.publications_repo();
        let mut issues: HashMap<MagazineSeriesId, Vec<(String, i32)>> = HashMap::new();
        for entry in repo.find_all().await? {
            if let PublicationDetails::Magazine(issue) = entry.publication.details {
                issues
                    .entry(issue.series.id)
                    .or_default()
                    .push((issue.number, issue.period.year()));
            }
        }
        let series = repo.find_all_series().await?;
        Ok(series
            .into_iter()
            .map(|series| {
                let issues = issues.remove(&series.id).unwrap_or_default();
                MagazineSeriesView {
                    missing: find_missing_issues(
                        issues.iter().map(|(number, year)| (number.as_str(), *year)),
                    ),
                    id: series.id,
                    name: series.name,
                    publisher: series.publisher,
                }
            })
            .collect())
    }
}
