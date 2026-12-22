use crate::catalog::domain::livery::{
    Livery, LiveryId, LiveryRepository, LiveryUowExt, LiveryView,
};
use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::catalog::infrastructure::reindex::reindex_models;
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Language, LocalizedText};
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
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
                      (SELECT COUNT(*) FROM rolling_stocks rs WHERE rs.livery_id = l.id) AS usage_count,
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
        Ok(
            sqlx::query_scalar("SELECT COUNT(*) FROM rolling_stocks WHERE livery_id = ?1")
                .bind(id)
                .fetch_one(&mut *self.executor)
                .await?,
        )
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
                DomainError::conflict(format!("The livery {} already exists", livery.code))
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
