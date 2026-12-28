use crate::core::domain::{Language, domain_error::DomainError, full_text::to_fts_query};
use crate::search::domain::global_search_result::GlobalSearchPage;
use crate::search::domain::repository::GlobalSearchUowExt;

/// Input for [`GlobalSearch::execute`].
pub struct GlobalSearchInput {
    /// Raw query string, already validated (min 2, max 500 chars).
    pub query: String,
    /// Language for the search.
    pub lang: Language,
    /// How many of the best results to skip.
    pub offset: u32,
}

/// Use case that performs a cross-domain full-text search over the collection and wishlist.
///
/// The search matches against railway model descriptions, details, manufacturer names,
/// and rolling stock fields (road number, series code, livery, depot) using SQLite FTS5.
pub struct GlobalSearch;

impl GlobalSearch {
    /// Execute the global search use case.
    ///
    /// Transforms the raw user query into a FTS5 prefix query and delegates
    /// to the repository. Returns at most 50 results ordered by BM25 relevance, and how many
    /// there are in all.
    ///
    /// # Arguments
    /// * `unit_of_work` - Unit of work providing the `GlobalSearchRepository`.
    /// * `input`        - Validated search input (query, language and offset).
    ///
    /// # Errors
    /// - [`DomainError::Validation`] when `query` is shorter than 2 characters.
    /// - [`DomainError::Infrastructure`] on database failure.
    #[tracing::instrument(level = "debug", skip_all, fields(error.type = tracing::field::Empty, error.message = tracing::field::Empty))]
    pub async fn execute<U>(
        unit_of_work: &mut U,
        input: GlobalSearchInput,
    ) -> Result<GlobalSearchPage, DomainError>
    where
        U: GlobalSearchUowExt + Send,
    {
        if input.query.trim().len() < 2 {
            return Err(DomainError::validation(
                "search query must be at least 2 characters".to_string(),
            ));
        }

        let fts_query = to_fts_query(input.query.trim());
        if fts_query.is_empty() {
            return Err(DomainError::validation(
                "search query must contain searchable text".to_string(),
            ));
        }

        let mut repo = unit_of_work.global_search_repo();
        repo.search(&fts_query, input.lang, input.offset).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_uow::testing::MockAppUow;
    use crate::catalog::domain::railway_model::RailwayModelId;
    use crate::core::domain::identifiers::Identifier;
    use crate::search::domain::global_search_result::{GlobalSearchResult, SearchSource};
    use crate::search::domain::repository::MockGlobalSearchRepository;
    use pretty_assertions::assert_eq;

    fn make_result() -> GlobalSearchResult {
        GlobalSearchResult {
            railway_model_id: RailwayModelId::from_string_unchecked(
                "trn:railway-model:acme:p100".into(),
            ),
            source: SearchSource::Collection,
            item_id: "item-1".into(),
            parent_id: None,
            display_name: "E.656".into(),
            manufacturer_name: "ACME".into(),
            product_code: "60100".into(),
        }
    }

    #[tokio::test]
    async fn it_should_reject_a_short_query() {
        let mut repo = MockGlobalSearchRepository::new();
        repo.expect_search().times(0);

        let mut uow = MockAppUow::new().with_global_search(repo);
        let result = GlobalSearch::execute(
            &mut uow,
            GlobalSearchInput {
                query: "a".into(),
                lang: Language::English,
                offset: 0,
            },
        )
        .await;

        assert!(matches!(result, Err(DomainError::Validation { .. })));
    }

    #[tokio::test]
    async fn it_should_search_with_an_fts_prefix_query() {
        let expected = "\"diesel\"* \"loco\"*".to_string();
        let mut repo = MockGlobalSearchRepository::new();
        repo.expect_search()
            .times(1)
            .withf(move |query, lang, offset| {
                *query == expected && *lang == Language::Italian && *offset == 50
            })
            .return_once(|_, _, _| {
                Ok(GlobalSearchPage {
                    results: vec![make_result()],
                    total: 51,
                })
            });

        let mut uow = MockAppUow::new().with_global_search(repo);
        let result = GlobalSearch::execute(
            &mut uow,
            GlobalSearchInput {
                query: " diesel loco ".into(),
                lang: Language::Italian,
                offset: 50,
            },
        )
        .await;

        let page = result.expect("the search should succeed");
        assert_eq!(page.results.len(), 1);
        assert_eq!(page.total, 51);
    }

    #[test]
    fn it_should_quote_and_prefix_each_fts_token() {
        assert_eq!(
            to_fts_query("  E636 \"special\"  locomotive  "),
            "\"E636\"* \"\"\"special\"\"\"* \"locomotive\"*"
        );
    }

    #[test]
    fn it_should_return_an_empty_query_for_whitespace_only() {
        assert!(to_fts_query("   ").is_empty());
    }
}
