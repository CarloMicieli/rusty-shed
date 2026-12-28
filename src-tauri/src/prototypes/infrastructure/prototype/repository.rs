use crate::catalog::domain::railway_company::RailwayCompanyId;
use crate::core::domain::Language;
use crate::core::domain::domain_error::{DomainError, RefusalReason};
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::prototypes::domain::classification::{
    RollingStockCategory, RollingStockType, ServiceLevel,
};
use crate::prototypes::domain::prototype::{
    Prototype, PrototypeId, PrototypeRepository, PrototypeTexts, PrototypeUowExt, PrototypeView,
};
use crate::prototypes::infrastructure::reindex::reindex_models;
use sqlx::SqliteConnection;
use std::collections::HashMap;

/// SQLite implementation of the [`PrototypeRepository`].
pub struct SqlitePrototypeRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqlitePrototypeRepository<'conn> {
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }
}

/// Selects all the prototypes, or only one (`?1`), or those of a company (`?2`).
const SELECT_PROTOTYPES: &str = r#"
    SELECT p.id, p.railway_company_id, rc.name AS railway_company_name, p.series_code,
           p.variant_code, p.family_code, p.specification_type,
           COALESCE(p.locomotive_type, p.passenger_car_type, p.freight_car_type,
                    p.railcar_type, p.electric_multiple_unit_type) AS rolling_stock_type,
           p.service_level, p.elements_count, p.is_permanently_coupled, p.is_motorized,
           p.default_is_dummy, p.is_custom,
           (SELECT COUNT(*) FROM rolling_stocks rs WHERE rs.prototype_id = p.id)
               + (SELECT COUNT(*) FROM formation_elements fe WHERE fe.prototype_id = p.id)
               AS usage_count
    FROM prototypes p
    JOIN railway_companies rc ON rc.id = p.railway_company_id
    WHERE (?1 IS NULL OR p.id = ?1) AND (?2 IS NULL OR p.railway_company_id = ?2)
    ORDER BY rc.name COLLATE NOCASE, p.series_code COLLATE NOCASE, COALESCE(p.variant_code, ''), p.id"#;

#[derive(Debug, sqlx::FromRow)]
struct PrototypeRow {
    id: PrototypeId,
    railway_company_id: RailwayCompanyId,
    railway_company_name: String,
    series_code: String,
    variant_code: Option<String>,
    family_code: Option<String>,
    specification_type: RollingStockCategory,
    rolling_stock_type: Option<String>,
    service_level: Option<ServiceLevel>,
    elements_count: Option<i64>,
    is_permanently_coupled: Option<bool>,
    is_motorized: bool,
    default_is_dummy: bool,
    is_custom: bool,
    usage_count: i64,
}

#[derive(Debug, sqlx::FromRow)]
struct TranslationRow {
    prototype_id: PrototypeId,
    language_code: String,
    series_label: Option<String>,
    friendly_name: Option<String>,
    notes: Option<String>,
}

/// A prototype with the facts that are not part of it.
struct Loaded {
    prototype: Prototype,
    railway_company_name: String,
    usage_count: i64,
}

impl PrototypeRow {
    fn into_loaded(self, texts: PrototypeTexts) -> Result<Loaded, DomainError> {
        let category = self.specification_type;
        let rolling_stock_type = self
            .rolling_stock_type
            .map(|value| RollingStockType::parse(category, &value))
            .transpose()
            .map_err(|error| DomainError::infrastructure(format!("{}: {error}", self.id)))?;

        Ok(Loaded {
            prototype: Prototype {
                id: self.id,
                railway_company_id: self.railway_company_id,
                category,
                series_code: self.series_code,
                variant_code: self.variant_code,
                family_code: self.family_code,
                rolling_stock_type,
                service_level: self.service_level,
                elements_count: self.elements_count,
                is_permanently_coupled: self.is_permanently_coupled,
                is_motorized: self.is_motorized,
                default_is_dummy: self.default_is_dummy,
                is_custom: self.is_custom,
                texts,
            },
            railway_company_name: self.railway_company_name,
            usage_count: self.usage_count,
        })
    }
}

async fn select_prototypes(
    executor: &mut SqliteConnection,
    id: Option<&PrototypeId>,
    company: Option<&RailwayCompanyId>,
) -> Result<Vec<Loaded>, DomainError> {
    let rows: Vec<PrototypeRow> = sqlx::query_as(SELECT_PROTOTYPES)
        .bind(id)
        .bind(company)
        .fetch_all(&mut *executor)
        .await?;
    let translations: Vec<TranslationRow> = sqlx::query_as(
        r#"SELECT t.prototype_id, t.language_code, t.series_label, t.friendly_name, t.notes
           FROM prototype_translations t
           JOIN prototypes p ON p.id = t.prototype_id
           WHERE (?1 IS NULL OR p.id = ?1) AND (?2 IS NULL OR p.railway_company_id = ?2)"#,
    )
    .bind(id)
    .bind(company)
    .fetch_all(&mut *executor)
    .await?;

    let mut texts: HashMap<PrototypeId, PrototypeTexts> = HashMap::new();
    for row in translations {
        let language =
            Language::try_from(row.language_code.as_str()).map_err(DomainError::infrastructure)?;
        let texts = texts.entry(row.prototype_id).or_default();
        texts.series_label.set(language, row.series_label);
        texts.friendly_name.set(language, row.friendly_name);
        texts.notes.set(language, row.notes);
    }

    rows.into_iter()
        .map(|row| {
            let texts = texts.remove(&row.id).unwrap_or_default();
            row.into_loaded(texts)
        })
        .collect()
}

/// Reads the prototypes to show, all or only the one with the given identifier.
pub async fn select_prototype_views(
    executor: &mut SqliteConnection,
    id: Option<&PrototypeId>,
    lang: Language,
) -> Result<Vec<PrototypeView>, DomainError> {
    Ok(select_prototypes(executor, id, None)
        .await?
        .into_iter()
        .map(|loaded| {
            PrototypeView::new(
                loaded.prototype,
                loaded.railway_company_name,
                loaded.usage_count,
                lang,
            )
        })
        .collect())
}

/// The type for the column of a category, `None` for the columns of the other ones.
fn type_for(prototype: &Prototype, category: RollingStockCategory) -> Option<String> {
    prototype
        .rolling_stock_type
        .filter(|value| value.category() == category)
        .map(|value| value.to_string())
}

fn map_save_error(error: sqlx::Error, prototype: &Prototype) -> DomainError {
    match &error {
        sqlx::Error::Database(cause) if cause.is_unique_violation() => DomainError::conflict(
            RefusalReason::AlreadyExists,
            format!("The prototype {} already exists", prototype.series_code),
        ),
        _ => error.into(),
    }
}

impl SqlitePrototypeRepository<'_> {
    /// Replaces the translations of a prototype.
    async fn save_texts(&mut self, prototype: &Prototype) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM prototype_translations WHERE prototype_id = ?1")
            .bind(&prototype.id)
            .execute(&mut *self.executor)
            .await?;

        for language in Language::ALL {
            let series_label = prototype.texts.series_label.get(language);
            let friendly_name = prototype.texts.friendly_name.get(language);
            let notes = prototype.texts.notes.get(language);
            if series_label.or(friendly_name).or(notes).is_none() {
                continue;
            }
            sqlx::query(
                r#"INSERT INTO prototype_translations
                       (prototype_id, language_code, series_label, friendly_name, notes)
                   VALUES (?1, ?2, ?3, ?4, ?5)"#,
            )
            .bind(&prototype.id)
            .bind(language.to_string())
            .bind(series_label)
            .bind(friendly_name)
            .bind(notes)
            .execute(&mut *self.executor)
            .await?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl PrototypeRepository for SqlitePrototypeRepository<'_> {
    async fn find_views(&mut self, lang: Language) -> Result<Vec<PrototypeView>, DomainError> {
        select_prototype_views(self.executor, None, lang).await
    }

    async fn find_view_by_id(
        &mut self,
        id: &PrototypeId,
        lang: Language,
    ) -> Result<Option<PrototypeView>, DomainError> {
        Ok(select_prototype_views(self.executor, Some(id), lang)
            .await?
            .pop())
    }

    async fn find_by_id(&mut self, id: &PrototypeId) -> Result<Option<Prototype>, DomainError> {
        Ok(select_prototypes(self.executor, Some(id), None)
            .await?
            .pop()
            .map(|loaded| loaded.prototype))
    }

    async fn find_by_company(
        &mut self,
        id: &RailwayCompanyId,
    ) -> Result<Vec<Prototype>, DomainError> {
        Ok(select_prototypes(self.executor, None, Some(id))
            .await?
            .into_iter()
            .map(|loaded| loaded.prototype)
            .collect())
    }

    async fn find_usage_count(&mut self, id: &PrototypeId) -> Result<i64, DomainError> {
        Ok(sqlx::query_scalar(
            r#"SELECT (SELECT COUNT(*) FROM rolling_stocks WHERE prototype_id = ?1)
                    + (SELECT COUNT(*) FROM formation_elements WHERE prototype_id = ?1)"#,
        )
        .bind(id)
        .fetch_one(&mut *self.executor)
        .await?)
    }

    async fn insert(&mut self, prototype: &Prototype) -> Result<(), DomainError> {
        sqlx::query(
            r#"INSERT INTO prototypes (
                   id, railway_company_id, series_code, variant_code, specification_type,
                   locomotive_type, passenger_car_type, freight_car_type, railcar_type,
                   electric_multiple_unit_type, service_level, elements_count,
                   is_permanently_coupled, is_motorized, default_is_dummy, is_custom, family_code
               ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)"#,
        )
        .bind(&prototype.id)
        .bind(&prototype.railway_company_id)
        .bind(&prototype.series_code)
        .bind(&prototype.variant_code)
        .bind(prototype.category)
        .bind(type_for(prototype, RollingStockCategory::Locomotive))
        .bind(type_for(prototype, RollingStockCategory::PassengerCar))
        .bind(type_for(prototype, RollingStockCategory::FreightCar))
        .bind(type_for(prototype, RollingStockCategory::Railcar))
        .bind(type_for(
            prototype,
            RollingStockCategory::ElectricMultipleUnit,
        ))
        .bind(prototype.service_level)
        .bind(prototype.elements_count)
        .bind(prototype.is_permanently_coupled)
        .bind(prototype.is_motorized)
        .bind(prototype.default_is_dummy)
        .bind(prototype.is_custom)
        .bind(&prototype.family_code)
        .execute(&mut *self.executor)
        .await
        .map_err(|error| map_save_error(error, prototype))?;

        self.save_texts(prototype).await
    }

    async fn update(&mut self, prototype: &Prototype) -> Result<(), DomainError> {
        let updated = sqlx::query(
            r#"UPDATE prototypes
               SET railway_company_id = ?2, series_code = ?3, variant_code = ?4,
                   specification_type = ?5, locomotive_type = ?6, passenger_car_type = ?7,
                   freight_car_type = ?8, railcar_type = ?9, electric_multiple_unit_type = ?10,
                   service_level = ?11, elements_count = ?12, is_permanently_coupled = ?13,
                   is_motorized = ?14, default_is_dummy = ?15, family_code = ?16,
                   updated_at = CURRENT_TIMESTAMP, version = version + 1
               WHERE id = ?1"#,
        )
        .bind(&prototype.id)
        .bind(&prototype.railway_company_id)
        .bind(&prototype.series_code)
        .bind(&prototype.variant_code)
        .bind(prototype.category)
        .bind(type_for(prototype, RollingStockCategory::Locomotive))
        .bind(type_for(prototype, RollingStockCategory::PassengerCar))
        .bind(type_for(prototype, RollingStockCategory::FreightCar))
        .bind(type_for(prototype, RollingStockCategory::Railcar))
        .bind(type_for(
            prototype,
            RollingStockCategory::ElectricMultipleUnit,
        ))
        .bind(prototype.service_level)
        .bind(prototype.elements_count)
        .bind(prototype.is_permanently_coupled)
        .bind(prototype.is_motorized)
        .bind(prototype.default_is_dummy)
        .bind(&prototype.family_code)
        .execute(&mut *self.executor)
        .await
        .map_err(|error| map_save_error(error, prototype))?;
        if updated.rows_affected() == 0 {
            return Err(DomainError::not_found(
                "Prototype",
                prototype.id.to_string(),
            ));
        }
        self.save_texts(prototype).await?;

        // An override is stored only as long as it differs from the prototype. The service level
        // goes second, as it is compared only when the type is the one of the prototype.
        sqlx::query(
            "UPDATE rolling_stocks SET type_override = NULL WHERE prototype_id = ?1 AND type_override = ?2",
        )
        .bind(&prototype.id)
        .bind(prototype.rolling_stock_type.map(|value| value.to_string()))
        .execute(&mut *self.executor)
        .await?;
        sqlx::query(
            r#"UPDATE rolling_stocks SET service_level_override = NULL
               WHERE prototype_id = ?1 AND type_override IS NULL AND service_level_override = ?2"#,
        )
        .bind(&prototype.id)
        .bind(prototype.service_level)
        .execute(&mut *self.executor)
        .await?;

        reindex_models(
            "SELECT DISTINCT railway_model_id FROM rolling_stocks WHERE prototype_id = ?1",
            prototype.id.as_ref(),
            self.executor,
        )
        .await
    }

    async fn save_family(
        &mut self,
        ids: Vec<PrototypeId>,
        family_code: String,
    ) -> Result<(), DomainError> {
        for id in ids {
            sqlx::query(
                r#"UPDATE prototypes
                   SET family_code = ?2, updated_at = CURRENT_TIMESTAMP, version = version + 1
                   WHERE id = ?1"#,
            )
            .bind(id)
            .bind(&family_code)
            .execute(&mut *self.executor)
            .await?;
        }
        Ok(())
    }

    async fn delete(&mut self, id: &PrototypeId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM prototypes WHERE id = ?1")
            .bind(id)
            .execute(&mut *self.executor)
            .await?;
        Ok(())
    }
}

impl PrototypeUowExt for SqliteUnitOfWork {
    fn prototype_repository(&mut self) -> Box<dyn PrototypeRepository + '_> {
        Box::new(SqlitePrototypeRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::domain::LocalizedText;
    use crate::core::infrastructure::seed_files::SeedFiles;
    use crate::core::infrastructure::seeder;
    use pretty_assertions::assert_eq;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_read_the_data_and_texts_of_a_prototype(pool: sqlx::SqlitePool) {
        seeder::seed(&pool, &SeedFiles::made_up())
            .await
            .expect("seed");
        let mut conn = pool.acquire().await.expect("connection");
        let id = PrototypeId::try_from("trn:prototype:alfa-1").expect("valid id");

        let prototype = SqlitePrototypeRepository::new(&mut conn)
            .find_by_id(&id)
            .await
            .expect("should run query without errors");

        let text = |value: &str| Some(value.to_string());
        assert_eq!(
            prototype,
            Some(Prototype {
                id,
                railway_company_id: RailwayCompanyId::try_from("trn:railway-company:alfa")
                    .expect("valid id"),
                category: RollingStockCategory::Locomotive,
                series_code: "Alfa 1".to_string(),
                variant_code: text("b"),
                family_code: text("Alfa"),
                rolling_stock_type: Some(
                    RollingStockType::parse(
                        RollingStockCategory::Locomotive,
                        "ELECTRIC_LOCOMOTIVE"
                    )
                    .expect("known type")
                ),
                service_level: None,
                elements_count: None,
                is_permanently_coupled: None,
                is_motorized: true,
                default_is_dummy: false,
                is_custom: false,
                texts: PrototypeTexts {
                    series_label: LocalizedText {
                        en: text("First series"),
                        it: text("Prima serie"),
                        de: text("1. Bauserie"),
                        fr: text("Première série"),
                    },
                    ..PrototypeTexts::default()
                },
            })
        );
    }
}
