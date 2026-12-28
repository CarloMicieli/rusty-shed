use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::domain::{Language, LocalizedText};
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::prototypes::domain::livery::{
    Livery, LiveryId, LiveryRepository, LiveryUowExt, LiveryView,
};
use crate::prototypes::infrastructure::reindex::reindex_models;
use sqlx::SqliteConnection;

/// SQLite implementation of the [`LiveryRepository`].
pub struct SqliteLiveryRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

#[derive(Debug, sqlx::FromRow)]
struct LiveryRow {
    id: LiveryId,
    railway_company_id: RailwayCompanyId,
    railway_company_name: String,
    code: String,
    is_custom: bool,
    usage_count: i64,
    en: Option<String>,
    it: Option<String>,
    de: Option<String>,
    fr: Option<String>,
}

impl LiveryRow {
    fn into_livery(self) -> Livery {
        Livery {
            id: self.id,
            railway_company_id: self.railway_company_id,
            code: self.code,
            is_custom: self.is_custom,
            name: LocalizedText {
                en: self.en,
                it: self.it,
                de: self.de,
                fr: self.fr,
            },
        }
    }

    fn into_view(self, language: Language) -> LiveryView {
        let railway_company_name = self.railway_company_name.clone();
        let usage_count = self.usage_count;
        LiveryView::new(
            self.into_livery(),
            railway_company_name,
            usage_count,
            language,
        )
    }
}

impl<'conn> SqliteLiveryRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    /// Selects all the liveries, or only one, or those of a company.
    async fn select(
        &mut self,
        id: Option<&LiveryId>,
        company: Option<&RailwayCompanyId>,
    ) -> Result<Vec<LiveryRow>, DomainError> {
        Ok(sqlx::query_as(
            r#"SELECT l.id, l.railway_company_id, rc.name AS railway_company_name, l.code, l.is_custom,
                      (SELECT COUNT(*) FROM rolling_stocks rs WHERE rs.livery_id = l.id)
                          + (SELECT COUNT(*) FROM formation_elements fe WHERE fe.livery_id = l.id)
                          AS usage_count,
                      MAX(CASE WHEN t.language_code = 'en' THEN t.name END) AS en,
                      MAX(CASE WHEN t.language_code = 'it' THEN t.name END) AS it,
                      MAX(CASE WHEN t.language_code = 'de' THEN t.name END) AS de,
                      MAX(CASE WHEN t.language_code = 'fr' THEN t.name END) AS fr
               FROM liveries l
               JOIN railway_companies rc ON rc.id = l.railway_company_id
               LEFT JOIN livery_translations t ON t.livery_id = l.id
               WHERE (?1 IS NULL OR l.id = ?1) AND (?2 IS NULL OR l.railway_company_id = ?2)
               GROUP BY l.id
               ORDER BY rc.name COLLATE NOCASE, l.code"#,
        )
        .bind(id)
        .bind(company)
        .fetch_all(&mut *self.executor)
        .await?)
    }

    /// Replaces the names of a livery.
    async fn save_names(&mut self, livery: &Livery) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM livery_translations WHERE livery_id = ?1")
            .bind(&livery.id)
            .execute(&mut *self.executor)
            .await?;
        for language in Language::ALL {
            let Some(name) = livery.name.get(language) else {
                continue;
            };
            sqlx::query(
                "INSERT INTO livery_translations (livery_id, language_code, name) VALUES (?1, ?2, ?3)",
            )
            .bind(&livery.id)
            .bind(language.to_string())
            .bind(name)
            .execute(&mut *self.executor)
            .await?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl LiveryRepository for SqliteLiveryRepository<'_> {
    async fn find_views(&mut self, lang: Language) -> Result<Vec<LiveryView>, DomainError> {
        let mut views: Vec<LiveryView> = self
            .select(None, None)
            .await?
            .into_iter()
            .map(|row| row.into_view(lang))
            .collect();
        views.sort_by_cached_key(|view| {
            (
                view.railway_company_name.to_lowercase(),
                view.name.to_lowercase(),
            )
        });
        Ok(views)
    }

    async fn find_view_by_id(
        &mut self,
        id: &LiveryId,
        lang: Language,
    ) -> Result<Option<LiveryView>, DomainError> {
        let row = self.select(Some(id), None).await?.pop();
        Ok(row.map(|row| row.into_view(lang)))
    }

    async fn find_by_id(&mut self, id: &LiveryId) -> Result<Option<Livery>, DomainError> {
        let row = self.select(Some(id), None).await?.pop();
        Ok(row.map(LiveryRow::into_livery))
    }

    async fn find_by_company(&mut self, id: &RailwayCompanyId) -> Result<Vec<Livery>, DomainError> {
        let rows = self.select(None, Some(id)).await?;
        Ok(rows.into_iter().map(LiveryRow::into_livery).collect())
    }

    async fn find_usage_count(&mut self, id: &LiveryId) -> Result<i64, DomainError> {
        Ok(sqlx::query_scalar(
            "SELECT (SELECT COUNT(*) FROM rolling_stocks WHERE livery_id = ?1)
                      + (SELECT COUNT(*) FROM formation_elements WHERE livery_id = ?1)",
        )
        .bind(id)
        .fetch_one(&mut *self.executor)
        .await?)
    }

    async fn insert(&mut self, livery: &Livery) -> Result<(), DomainError> {
        sqlx::query(
            "INSERT INTO liveries (id, railway_company_id, code, is_custom) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(&livery.id)
        .bind(&livery.railway_company_id)
        .bind(&livery.code)
        .bind(livery.is_custom)
        .execute(&mut *self.executor)
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(cause) if cause.is_unique_violation() => {
                DomainError::conflict(RefusalReason::AlreadyExists, format!("The livery {} already exists", livery.code))
            }
            _ => error.into(),
        })?;
        self.save_names(livery).await
    }

    async fn update(&mut self, livery: &Livery) -> Result<(), DomainError> {
        let updated = sqlx::query(
            "UPDATE liveries SET updated_at = CURRENT_TIMESTAMP, version = version + 1 WHERE id = ?1",
        )
        .bind(&livery.id)
        .execute(&mut *self.executor)
        .await?;
        if updated.rows_affected() == 0 {
            return Err(DomainError::not_found("Livery", livery.id.to_string()));
        }
        self.save_names(livery).await?;

        reindex_models(
            "SELECT DISTINCT railway_model_id FROM rolling_stocks WHERE livery_id = ?1",
            livery.id.as_ref(),
            self.executor,
        )
        .await
    }

    async fn delete(&mut self, id: &LiveryId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM liveries WHERE id = ?1")
            .bind(id)
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }
}

impl LiveryUowExt for SqliteUnitOfWork {
    fn livery_repository(&mut self) -> Box<dyn LiveryRepository + '_> {
        Box::new(SqliteLiveryRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    const IN_USE: &str = "trn:livery:fs-castano-isabella";
    const NAMELESS: &str = "trn:livery:fs-verde";
    const RED: &str = "trn:livery:db-rosso";
    const MISSING: &str = "trn:livery:fs-missing";

    fn id(value: &str) -> LiveryId {
        LiveryId::try_from(value).expect("valid id")
    }

    fn company(value: &str) -> RailwayCompanyId {
        RailwayCompanyId::try_from(value).expect("valid id")
    }

    fn red() -> Livery {
        Livery {
            id: id(RED),
            railway_company_id: company("trn:railway-company:db"),
            code: "rosso".to_string(),
            is_custom: false,
            name: LocalizedText {
                en: Some("Red".to_string()),
                it: Some("Rosso".to_string()),
                de: Some("Rot".to_string()),
                fr: Some("Rouge".to_string()),
            },
        }
    }

    fn xmpr(railway_company_id: &str) -> Livery {
        let name = LocalizedText::in_language(Language::Italian, "XMPR");
        Livery::create(company(railway_company_id), name).expect("valid livery")
    }

    /// Number of models with a word in the search index.
    async fn indexed(conn: &mut SqliteConnection, word: &str) -> i64 {
        sqlx::query_scalar(
            "SELECT COUNT(DISTINCT railway_model_id) FROM railway_model_search_idx \
             WHERE railway_model_search_idx MATCH ?1",
        )
        .bind(word)
        .fetch_one(conn)
        .await
        .expect("should search")
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_find_livery_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        let found = repository.find_by_id(&id(RED)).await.expect("find");
        assert_eq!(found, Some(red()));

        let nameless = repository.find_by_id(&id(NAMELESS)).await.expect("find");
        let nameless = nameless.expect("should find the livery");
        assert!(nameless.is_custom);
        assert!(nameless.name.is_empty());

        let missing = repository.find_by_id(&id(MISSING)).await.expect("find");
        assert_eq!(missing, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_find_view_by_id(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        let view = repository
            .find_view_by_id(&id(IN_USE), Language::German)
            .await
            .expect("find");
        assert_eq!(
            view,
            Some(LiveryView {
                id: id(IN_USE),
                railway_company_id: company("trn:railway-company:fs"),
                railway_company_name: "FS".to_string(),
                // No German name
                name: "Brown / Isabelline".to_string(),
                is_custom: false,
                names: LocalizedText {
                    en: Some("Brown / Isabelline".to_string()),
                    it: Some("Castano / Isabella".to_string()),
                    de: None,
                    fr: None,
                },
                usage_count: 2,
            })
        );

        let missing = repository
            .find_view_by_id(&id(MISSING), Language::German)
            .await
            .expect("find");
        assert_eq!(missing, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_find_views_by_company_and_name(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        let views = repository
            .find_views(Language::Italian)
            .await
            .expect("views");

        let found: Vec<(&str, &str, i64)> = views
            .iter()
            .map(|view| {
                (
                    view.railway_company_name.as_str(),
                    view.name.as_str(),
                    view.usage_count,
                )
            })
            .collect();
        // The code stands in for a missing name
        assert_eq!(
            found,
            [
                ("db", "Rosso", 0),
                ("FS", "Castano / Isabella", 2),
                ("FS", "verde", 0),
            ]
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_find_liveries_by_company(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        let db = repository
            .find_by_company(&company("trn:railway-company:db"))
            .await
            .expect("find");
        assert_eq!(db, [red()]);

        let unknown = repository
            .find_by_company(&company("trn:railway-company:unknown"))
            .await
            .expect("find");
        assert_eq!(unknown, []);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_find_nothing_in_empty_tables(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        let views = repository.find_views(Language::English).await;
        assert_eq!(views.expect("views"), []);
        let found = repository.find_by_id(&id(RED)).await.expect("find");
        assert_eq!(found, None);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_find_usage_count(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        for (livery, expected) in [(IN_USE, 2), (RED, 0), (MISSING, 0)] {
            let count = repository.find_usage_count(&id(livery)).await;
            assert_eq!(count.expect("count"), expected, "{livery}");
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_insert_livery(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);
        let livery = xmpr("trn:railway-company:fs");

        repository.insert(&livery).await.expect("insert");

        let found = repository.find_by_id(&livery.id).await.expect("find");
        assert_eq!(found, Some(livery));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_refuse_duplicates_and_unknown_companies(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        let same_code = Livery {
            id: id("trn:livery:db-another-red"),
            ..red()
        };
        let result = repository.insert(&same_code).await;
        assert!(matches!(result, Err(DomainError::Conflict { .. })));

        let unknown_company = xmpr("trn:railway-company:unknown");
        let result = repository.insert(&unknown_company).await;
        assert!(matches!(result, Err(DomainError::Infrastructure { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_update_names_and_search_index(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);
        let mut livery = repository
            .find_by_id(&id(IN_USE))
            .await
            .expect("find")
            .expect("should find the livery");
        livery.name = LocalizedText::in_language(Language::German, "Braun");

        repository.update(&livery).await.expect("update");

        // The names in the other languages are gone
        let found = repository.find_by_id(&livery.id).await.expect("find");
        assert_eq!(found, Some(livery));
        assert_eq!(indexed(&mut conn, "braun").await, 1);
        assert_eq!(indexed(&mut conn, "isabelline").await, 0);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_not_update_a_missing_livery(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        let result = repository.update(&xmpr("trn:railway-company:fs")).await;

        assert!(matches!(result, Err(DomainError::NotFound { .. })));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_liveries.sql")
    )]
    async fn it_should_delete_only_liveries_not_in_use(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repository = SqliteLiveryRepository::new(&mut conn);

        repository.delete(&id(RED)).await.expect("delete");
        assert_eq!(repository.find_by_id(&id(RED)).await.expect("find"), None);

        assert!(repository.delete(&id(IN_USE)).await.is_err());
        let kept = repository.find_by_id(&id(IN_USE)).await.expect("find");
        assert!(kept.is_some());

        let names: Vec<String> =
            sqlx::query_scalar("SELECT DISTINCT livery_id FROM livery_translations")
                .fetch_all(&mut *conn)
                .await
                .expect("names");
        assert_eq!(names, [IN_USE]);
    }
}
