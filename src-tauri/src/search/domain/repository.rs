use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::search::domain::global_search_result::GlobalSearchPage;

/// Repository contract for global cross-domain search.
///
/// Implementors query the FTS5 index and join results with `collection_items`
/// and `wishlist_items` to attach source context to each hit.
#[cfg_attr(test, mockall::automock)]
#[async_trait::async_trait]
pub trait GlobalSearchRepository: Send {
    /// Search for railway models matching `query` in the given language.
    ///
    /// # Arguments
    /// * `query` - FTS5 query, passed to `MATCH` as it is. Text typed by the user must go through
    ///   [`to_fts_query`](crate::core::domain::full_text::to_fts_query) first, or characters like
    ///   `/`, `:` and quotes are syntax errors.
    /// * `lang`  - Language of the texts to search and of the display name. A text missing in this
    ///   language falls back to English, and then to any other.
    /// * `offset` - How many of the best results to skip: those of the pages before.
    ///
    /// # Returns
    /// At most 50 `GlobalSearchResult` values, ranked by BM25 relevance (most relevant first),
    /// with the number of all the results. A model appearing in both
    /// collection and wishlist produces two separate results.
    async fn search(
        &mut self,
        query: &str,
        lang: Language,
        offset: u32,
    ) -> Result<GlobalSearchPage, DomainError>;
}

/// Extension trait that attaches the `GlobalSearchRepository` to the Unit of Work.
pub trait GlobalSearchUowExt: Send {
    /// Returns a boxed `GlobalSearchRepository` tied to the current transaction.
    fn global_search_repo(&mut self) -> Box<dyn GlobalSearchRepository + '_>;
}
