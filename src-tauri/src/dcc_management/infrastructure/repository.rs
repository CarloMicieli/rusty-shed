use crate::core::domain::Language;
use crate::core::domain::domain_error::DomainError;
use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
use crate::dcc_management::application::{
    CheckDuplicateAddressResult, DigitalRollingStockView, DigitalSummary,
    InstallableRollingStockView,
};
use crate::dcc_management::domain::{
    DccAddress, DccManagementUowExt, Decoder, DecoderStockRepository, DigitalRollingStock,
    DigitalRollingStockEvent, DigitalRollingStockId, DigitalRollingStockRepository,
};
use crate::dcc_management::infrastructure::{SqliteDecoderStockRepository, database};
use sqlx::SqliteConnection;

/// SQLite implementation of the [`DigitalRollingStockRepository`].
///
/// Each instance borrows a single [`SqliteConnection`] for its lifetime,
/// ensuring all operations within a unit of work share the same connection
/// (and therefore the same transaction).
pub struct SqliteDigitalRollingStockRepository<'conn> {
    executor: &'conn mut SqliteConnection,
}

impl<'conn> SqliteDigitalRollingStockRepository<'conn> {
    /// Create a new repository that executes queries against `executor`.
    ///
    /// # Parameters
    /// - `executor`: Mutable reference to an open [`SqliteConnection`].
    pub fn new(executor: &'conn mut SqliteConnection) -> Self {
        Self { executor }
    }

    /// Dispatch a single domain event to the correct SQL operation.
    ///
    /// The match is exhaustive so that adding a new event variant forces the
    /// compiler to require a corresponding persistence branch here.
    ///
    /// # Errors
    /// Returns [`DomainError`] if the underlying SQL call fails.
    async fn handle_event(
        &mut self,
        id: &DigitalRollingStockId,
        event: DigitalRollingStockEvent,
    ) -> Result<(), DomainError> {
        match event {
            DigitalRollingStockEvent::Created {
                owned_rolling_stock_id,
                dcc_address,
                decoder_id,
                from_stock,
            } => {
                database::insert_digital_rolling_stock(
                    &mut *self.executor,
                    id,
                    &owned_rolling_stock_id,
                    *dcc_address,
                    decoder_id,
                    from_stock,
                )
                .await
                .map_err(DomainError::from)?;
            }
            DigitalRollingStockEvent::DecoderChanged {
                decoder_id,
                from_stock,
            } => {
                database::update_digital_rolling_stock_decoder(
                    &mut *self.executor,
                    id,
                    decoder_id,
                    from_stock,
                )
                .await
                .map_err(DomainError::from)?;
            }
            DigitalRollingStockEvent::DccAddressChanged { dcc_address } => {
                database::update_digital_rolling_stock_address(
                    &mut *self.executor,
                    id,
                    dcc_address.map(|address| *address),
                )
                .await
                .map_err(DomainError::from)?;
            }
            DigitalRollingStockEvent::DecoderRemoved => {
                database::clear_digital_rolling_stock(&mut *self.executor, id)
                    .await
                    .map_err(DomainError::from)?;
            }
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl<'conn> DigitalRollingStockRepository for SqliteDigitalRollingStockRepository<'conn> {
    async fn find_by_id(
        &mut self,
        id: &DigitalRollingStockId,
    ) -> Result<Option<DigitalRollingStock>, DomainError> {
        let row = database::find_digital_rolling_stock_by_id(&mut *self.executor, id)
            .await
            .map_err(DomainError::from)?;

        // Transpose Option<Result<…>> into Result<Option<…>>
        row.map(DigitalRollingStock::try_from).transpose()
    }

    async fn save(
        &mut self,
        mut digital_rolling_stock: DigitalRollingStock,
    ) -> Result<(), DomainError> {
        // Clone required: `pull_events()` consumes the aggregate's pending_events
        // via mutable borrow, preventing use of other fields; cloning `id` first
        // allows it to be referenced independently throughout the loop.
        let id = digital_rolling_stock.id.clone();
        for ev in digital_rolling_stock.pull_events() {
            self.handle_event(&id, ev).await?;
        }
        Ok(())
    }

    async fn find_all_decoders(&mut self) -> Result<Vec<Decoder>, DomainError> {
        let rows = database::find_all_decoders(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        Ok(rows.into_iter().map(Decoder::from).collect())
    }

    async fn has_decoder(&mut self, decoder: &Decoder) -> Result<bool, DomainError> {
        database::has_decoder(&mut *self.executor, decoder)
            .await
            .map_err(DomainError::from)
    }

    async fn insert_decoder(&mut self, decoder: &Decoder) -> Result<(), DomainError> {
        database::insert_decoder(&mut *self.executor, decoder)
            .await
            .map_err(DomainError::from)
    }

    async fn find_all_digital_rolling_stocks(
        &mut self,
        lang: Language,
    ) -> Result<Vec<DigitalRollingStockView>, DomainError> {
        let rows = database::find_all_digital_rolling_stocks_view(&mut *self.executor, lang)
            .await
            .map_err(DomainError::from)?;

        rows.into_iter()
            .map(DigitalRollingStockView::try_from)
            .collect()
    }

    async fn get_digital_summary(&mut self) -> Result<DigitalSummary, DomainError> {
        let row = database::get_digital_summary(&mut *self.executor)
            .await
            .map_err(DomainError::from)?;

        Ok(DigitalSummary::from(row))
    }

    async fn check_address_exists(
        &mut self,
        address: DccAddress,
        exclude_id: Option<DigitalRollingStockId>,
    ) -> Result<CheckDuplicateAddressResult, DomainError> {
        let existing_id =
            database::check_address_exists(&mut *self.executor, *address, exclude_id.as_ref())
                .await
                .map_err(DomainError::from)?;

        Ok(CheckDuplicateAddressResult {
            is_duplicate: existing_id.is_some(),
            existing_rolling_stock_id: existing_id,
        })
    }

    async fn find_installable_rolling_stocks(
        &mut self,
        lang: Language,
    ) -> Result<Vec<InstallableRollingStockView>, DomainError> {
        let rows = database::find_installable_rolling_stocks(&mut *self.executor, lang)
            .await
            .map_err(DomainError::from)?;

        Ok(rows
            .into_iter()
            .map(InstallableRollingStockView::from)
            .collect())
    }
}

impl DccManagementUowExt for SqliteUnitOfWork {
    fn digital_rolling_stocks_repository(&mut self) -> Box<dyn DigitalRollingStockRepository + '_> {
        Box::new(SqliteDigitalRollingStockRepository::new(&mut self.tx))
    }

    fn decoder_stock_repository(&mut self) -> Box<dyn DecoderStockRepository + '_> {
        Box::new(SqliteDecoderStockRepository::new(&mut self.tx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::domain::scale::Scale;
    use crate::collecting::domain::OwnedRollingStockId;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use crate::dcc_management::domain::DecoderId;
    use crate::dcc_management::domain::DigitalRollingStockId;
    use pretty_assertions::assert_eq;
    use sqlx::SqlitePool;

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_find_digital_rolling_stock_and_decoders(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let id = DigitalRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .unwrap();

        let res = repo.find_by_id(&id).await.expect("query should run");
        assert!(res.is_some());

        let drs = res.unwrap();
        assert_eq!(
            drs.id.as_ref(),
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111"
        );

        let views = repo
            .find_all_digital_rolling_stocks(Language::English)
            .await
            .expect("views query");
        assert!(!views.is_empty());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_save_digital_rolling_stock(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let id = DigitalRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .unwrap();

        // Load existing aggregate, then re-save it to exercise the `save` path.
        let drs = repo
            .find_by_id(&id)
            .await
            .expect("query should run")
            .expect("should exist");

        // Call save (consumes the aggregate) — should persist without error.
        repo.save(drs).await.expect("save should succeed");

        // Verify it can still be loaded afterwards.
        let res = repo.find_by_id(&id).await.expect("query should run");
        assert!(res.is_some());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_find_all_decoders(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");

        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let decoders = repo.find_all_decoders().await.expect("decoders query");
        assert!(!decoders.is_empty());

        // Basic shape assertions for the first decoder
        let d = &decoders[0];
        assert!(!d.id.to_string().is_empty());
        assert!(!d.manufacturer_id.to_string().is_empty());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_save_created_event(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let id = DigitalRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .expect("valid id");
        let owned_id = OwnedRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .expect("valid owned id");
        let decoder_id = DecoderId::try_from("trn:decoder:acme:d-100").expect("valid decoder id");
        let dcc_address = DccAddress::new(777).expect("valid dcc address");

        let drs = DigitalRollingStock::new(
            id.clone(),
            owned_id.clone(),
            dcc_address,
            Some(decoder_id.clone()),
            false,
        );
        repo.save(drs)
            .await
            .expect("save should insert created aggregate");

        let saved = repo
            .find_by_id(&id)
            .await
            .expect("query should run")
            .expect("expected created aggregate to be persisted");

        assert_eq!(
            saved.id.as_ref(),
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111"
        );
        assert_eq!(saved.owned_rolling_stock_id, owned_id);
        assert_eq!(saved.dcc_address, Some(dcc_address));
        assert_eq!(saved.decoder_id, Some(decoder_id));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_save_decoder_changed_event(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let id = DigitalRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .expect("valid id");
        let decoder_id = DecoderId::try_from("trn:decoder:acme:d-100").expect("valid decoder id");

        let mut drs = repo
            .find_by_id(&id)
            .await
            .expect("query should run")
            .expect("aggregate should exist");
        drs.change_decoder(Some(decoder_id), false);

        repo.save(drs)
            .await
            .expect("save should persist decoder change");

        let installed_decoder: Option<String> = sqlx::query_scalar(
            "SELECT installed_decoder_id FROM owned_rolling_stocks WHERE id = ?1",
        )
        .bind(id.as_ref())
        .fetch_one(&pool)
        .await
        .expect("row should be queryable");

        assert_eq!(installed_decoder.as_deref(), Some("trn:decoder:acme:d-100"));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_save_dcc_address_changed_event(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let id = DigitalRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .expect("valid id");

        let mut drs = repo
            .find_by_id(&id)
            .await
            .expect("query should run")
            .expect("aggregate should exist");
        drs.change_dcc_address(Some(DccAddress::new(501).expect("valid dcc address")));

        repo.save(drs)
            .await
            .expect("save should persist dcc address change");

        let updated_address: i64 =
            sqlx::query_scalar("SELECT dcc_address FROM owned_rolling_stocks WHERE id = ?1")
                .bind(id.as_ref())
                .fetch_one(&pool)
                .await
                .expect("row should be queryable");

        assert_eq!(updated_address, 501);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_check_duplicate_address_with_and_without_exclusion(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let free = repo
            .check_address_exists(DccAddress::new(777).expect("valid dcc address"), None)
            .await
            .expect("query should succeed");
        assert!(!free.is_duplicate);
        assert!(free.existing_rolling_stock_id.is_none());

        let duplicate = repo
            .check_address_exists(DccAddress::new(500).expect("valid dcc address"), None)
            .await
            .expect("query should succeed");
        assert!(duplicate.is_duplicate);
        assert_eq!(
            duplicate
                .existing_rolling_stock_id
                .as_ref()
                .map(AsRef::as_ref),
            Some("trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111")
        );

        let excluded = repo
            .check_address_exists(
                DccAddress::new(500).expect("valid dcc address"),
                Some(
                    DigitalRollingStockId::try_from(
                        "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
                    )
                    .expect("valid id"),
                ),
            )
            .await
            .expect("query should succeed");
        assert!(!excluded.is_duplicate);
        assert!(excluded.existing_rolling_stock_id.is_none());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_find_installable_rolling_stocks_with_decoder_flag(pool: SqlitePool) {
        sqlx::query(
            "INSERT INTO collection_items (id, collection_id, railway_model_id, added_date) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind("trn:collection-item:test-2")
        .bind("trn:collection:test")
        .bind("trn:railway-model:acme:test-001")
        .bind("2026-01-02")
        .execute(&pool)
        .await
        .expect("insert collection item");

        sqlx::query(
            "INSERT INTO owned_rolling_stocks (id, rolling_stock_id, collection_item_id, dcc_address, installed_decoder_id) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind("trn:owned-rolling-stock:22222222-2222-2222-2222-222222222222")
        .bind("trn:rolling-stock:test")
        .bind("trn:collection-item:test-2")
        .bind(777_i64)
        .bind(Option::<String>::None)
        .execute(&pool)
        .await
        .expect("insert owned rolling stock");

        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let rows = repo
            .find_installable_rolling_stocks(Language::English)
            .await
            .expect("query should succeed");

        assert_eq!(rows.len(), 2);

        let first = rows
            .iter()
            .find(|row| {
                row.owned_rolling_stock_id
                    .as_ref()
                    .ends_with("111111111111")
            })
            .expect("expected first seeded rolling stock");
        assert!(first.has_decoder);

        let second = rows
            .iter()
            .find(|row| {
                row.owned_rolling_stock_id
                    .as_ref()
                    .ends_with("222222222222")
            })
            .expect("expected second seeded rolling stock");
        assert!(!second.has_decoder);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_read_the_scale_and_the_epoch_of_the_models(pool: SqlitePool) {
        sqlx::query("UPDATE railway_models SET scale = 'N', epoch = 'V'")
            .execute(&pool)
            .await
            .expect("change the models");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let digital = repo
            .find_all_digital_rolling_stocks(Language::English)
            .await
            .expect("query should succeed");
        let installable = repo
            .find_installable_rolling_stocks(Language::English)
            .await
            .expect("query should succeed");

        assert_eq!(digital[0].scale, Some(Scale::N));
        assert_eq!(digital[0].epoch, Some("V".into()));
        assert_eq!(installable[0].scale, Some(Scale::N));
        assert_eq!(installable[0].epoch, Some("V".into()));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_list_ids_that_the_commands_accept(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let views = repo
            .find_all_digital_rolling_stocks(Language::English)
            .await
            .expect("views");
        let listed = views[0].id.to_string();
        let parsed = DigitalRollingStockId::try_from(listed.as_str());
        assert_eq!(parsed.as_ref(), Ok(&views[0].id));
        assert_eq!(
            views[0].collection_item_id.to_string(),
            "trn:collection-item:test"
        );
        assert_eq!(views[0].description.as_deref(), Some("Test Model"));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_describe_models_in_the_given_language(pool: SqlitePool) {
        sqlx::query(
            "INSERT INTO railway_model_translations (railway_model_id, language_code, description)
             SELECT railway_model_id, 'it', 'Modello' FROM railway_model_translations",
        )
        .execute(&pool)
        .await
        .expect("add Italian texts");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        for (lang, expected) in [
            (Language::Italian, "Modello"),
            (Language::German, "Test Model"),
        ] {
            let digital = repo.find_all_digital_rolling_stocks(lang).await;
            let installable = repo.find_installable_rolling_stocks(lang).await;
            assert_eq!(
                digital.expect("views")[0].description.as_deref(),
                Some(expected)
            );
            assert_eq!(
                installable.expect("views")[0].description.as_deref(),
                Some(expected)
            );
        }
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_leave_removed_models_out_and_free_their_address(pool: SqlitePool) {
        sqlx::query("UPDATE collection_items SET removed_date = '2026-01-01'")
            .execute(&pool)
            .await
            .expect("set removed date");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let views = repo
            .find_all_digital_rolling_stocks(Language::English)
            .await
            .expect("views");
        assert!(views.is_empty());
        let installable = repo
            .find_installable_rolling_stocks(Language::English)
            .await
            .expect("views");
        assert!(installable.is_empty());
        let summary = repo.get_digital_summary().await.expect("summary");
        assert_eq!((summary.total_non_dummy, summary.digital_count), (0, 0));
        let check = repo
            .check_address_exists(DccAddress::new(500).expect("valid dcc address"), None)
            .await
            .expect("check");
        assert!(!check.is_duplicate);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_leave_preorders_out(pool: SqlitePool) {
        sqlx::query(
            "INSERT INTO purchase_infos (id, collection_item_id, purchase_type, purchase_date) \
             VALUES ('trn:purchase-info:test', 'trn:collection-item:test', 'PREORDER', '2026-01-01')",
        )
        .execute(&pool)
        .await
        .expect("turn the model into a preorder");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let views = repo
            .find_all_digital_rolling_stocks(Language::English)
            .await
            .expect("views");
        assert!(views.is_empty());
        let installable = repo
            .find_installable_rolling_stocks(Language::English)
            .await
            .expect("views");
        assert!(installable.is_empty());
        let summary = repo.get_digital_summary().await.expect("summary");
        assert_eq!((summary.total_non_dummy, summary.digital_count), (0, 0));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_keep_a_decoder_without_address_on_the_roster(pool: SqlitePool) {
        sqlx::query("UPDATE owned_rolling_stocks SET dcc_address = NULL")
            .execute(&pool)
            .await
            .expect("clear address");
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let views = repo
            .find_all_digital_rolling_stocks(Language::English)
            .await
            .expect("views");
        assert_eq!(views.len(), 1);
        assert_eq!(views[0].dcc_address, None);
        assert!(views[0].decoder.is_some());
        let installable = repo
            .find_installable_rolling_stocks(Language::English)
            .await
            .expect("views");
        assert_eq!(installable.len(), 1);
        assert!(installable[0].has_decoder);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_save_decoder_removed_event(pool: SqlitePool) {
        let mut conn = pool.acquire().await.expect("should acquire connection");
        let mut repo = SqliteDigitalRollingStockRepository::new(&mut conn);

        let id = DigitalRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .expect("valid id");
        let mut drs = repo.find_by_id(&id).await.expect("query").expect("exists");
        drs.remove_decoder();
        repo.save(drs)
            .await
            .expect("save should remove the decoder");

        let (address, decoder): (Option<i64>, Option<String>) =
            sqlx::query_as("SELECT dcc_address, installed_decoder_id FROM owned_rolling_stocks")
                .fetch_one(&pool)
                .await
                .expect("the vehicle is still there");
        assert_eq!((address, decoder), (None, None));
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../fixtures/test_dcc_management.sql")
    )]
    async fn it_should_rollback_failed_multi_event_save_when_uow_is_not_committed(
        pool: SqlitePool,
    ) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.expect("create uow");

        let id = DigitalRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .expect("valid id");
        let owned_id = OwnedRollingStockId::try_from(
            "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111",
        )
        .expect("valid owned id");
        let valid_decoder =
            DecoderId::try_from("trn:decoder:acme:d-100").expect("valid decoder id");
        let invalid_decoder =
            DecoderId::try_from("trn:decoder:acme:not-existing").expect("valid decoder urn shape");

        let mut aggregate = DigitalRollingStock::new(
            id.clone(),
            owned_id,
            DccAddress::new(777).expect("valid dcc address"),
            Some(valid_decoder),
            false,
        );
        aggregate.change_decoder(Some(invalid_decoder), false);

        let result = {
            let mut repo = uow.digital_rolling_stocks_repository();
            repo.save(aggregate).await
        };
        assert!(result.is_err(), "save should fail on invalid decoder FK");

        drop(uow);

        let persisted: (i64, Option<String>) = sqlx::query_as(
            "SELECT dcc_address, installed_decoder_id FROM owned_rolling_stocks WHERE id = ?1",
        )
        .bind("trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111")
        .fetch_one(&pool)
        .await
        .expect("row should be queryable");

        assert_eq!(persisted.0, 500);
        assert_eq!(persisted.1.as_deref(), Some("trn:decoder:acme:d-100"));
    }
}
