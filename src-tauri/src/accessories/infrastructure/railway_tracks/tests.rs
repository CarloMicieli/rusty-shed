#[cfg(test)]
mod create_track_inventory {
    use crate::accessories::application::railway_tracks::{
        CreateTrackInventoryUseCase, NewTrackInventoryInput,
    };
    use crate::accessories::domain::railway_tracks::{TrackInventoryId, TracksInventoryUowExt};
    use crate::core::domain::test_utils::MockIdProvider;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use pretty_assertions::assert_eq;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_create_inventory(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("should create unit of work");

        let name = "My Inventory".to_string();
        let description = Some("Created by test".to_string());

        let fixed_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000002")
                .unwrap();
        let id_provider = MockIdProvider::new(fixed_id.clone());

        let input = NewTrackInventoryInput {
            name: name.clone(),
            description: description.clone(),
        };

        let id = CreateTrackInventoryUseCase::execute(&mut unit_of_work, id_provider, input)
            .await
            .expect("create should succeed");

        let mut repo = unit_of_work.track_inventories_repo();
        let reloaded = repo
            .find_by_id(&id)
            .await
            .expect("find")
            .expect("inventory exists");

        assert_eq!(reloaded.name, name);
        assert_eq!(reloaded.description, description);
    }
}

#[cfg(test)]
mod rename_track_inventory {
    use crate::accessories::application::railway_tracks::{
        RenameTrackInventoryInput, RenameTrackInventoryUseCase,
    };
    use crate::accessories::domain::railway_tracks::{TrackInventoryId, TracksInventoryUowExt};
    use crate::core::domain::IdProvider;
    use crate::core::domain::domain_error::DomainError;
    use crate::core::domain::test_utils::{DefaultMockIdProvider, MockIdProvider};
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use pretty_assertions::assert_eq;

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_rename_inventory(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("should create unit of work");

        let fixed_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();
        let id_provider = MockIdProvider::new(fixed_id.clone());
        let inventory_id = id_provider.next_id();

        let new_name = "Renamed Inventory".to_string();

        let input = RenameTrackInventoryInput {
            id: inventory_id.clone(),
            new_name: new_name.clone(),
        };

        RenameTrackInventoryUseCase::execute(&mut unit_of_work, input)
            .await
            .expect("rename should succeed");

        let mut repo = unit_of_work.track_inventories_repo();
        let reloaded = repo
            .find_by_id(&inventory_id)
            .await
            .expect("find")
            .expect("inventory exists");

        assert_eq!(reloaded.name, new_name);
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_not_found_when_inventory_missing(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("should create unit of work");

        let missing_provider = DefaultMockIdProvider::default();
        let missing_id: TrackInventoryId = missing_provider.value();

        let input = RenameTrackInventoryInput {
            id: missing_id.clone(),
            new_name: "No such inventory".to_string(),
        };

        let res = RenameTrackInventoryUseCase::execute(&mut unit_of_work, input).await;

        assert!(matches!(res, Err(DomainError::NotFound { .. })));
    }
}

#[cfg(test)]
mod delete_track_inventory {
    use crate::accessories::application::railway_tracks::{
        CreateTrackInventoryUseCase, DeleteTrackInventoryUseCase, NewTrackInventoryInput,
    };
    use crate::accessories::domain::railway_tracks::{TrackInventoryId, TracksInventoryUowExt};
    use crate::core::domain::domain_error::DomainError;
    use crate::core::domain::test_utils::MockIdProvider;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_delete_inventory(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool).await.unwrap();

        let fixed_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();
        let id_provider = MockIdProvider::new(fixed_id.clone());

        let input = NewTrackInventoryInput {
            name: "Test Inventory".to_string(),
            description: Some("To be deleted".to_string()),
        };

        let id = CreateTrackInventoryUseCase::execute(&mut unit_of_work, id_provider, input)
            .await
            .unwrap();

        unit_of_work.commit().await.unwrap();

        let mut unit_of_work = SqliteUnitOfWork::new(&pool).await.unwrap();
        let result = DeleteTrackInventoryUseCase::execute(&mut unit_of_work, &id).await;
        assert!(result.is_ok());

        unit_of_work.commit().await.unwrap();

        let mut unit_of_work = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = unit_of_work.track_inventories_repo();
        let reloaded = repo.find_by_id(&id).await.unwrap();
        assert!(reloaded.is_none());
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_fail_for_nonexistent_inventory(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool).await.unwrap();

        let fake_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-999999999999")
                .unwrap();

        let result = DeleteTrackInventoryUseCase::execute(&mut unit_of_work, &fake_id).await;
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), DomainError::NotFound { .. }));
    }
}

#[cfg(test)]
mod add_purchase {
    use crate::accessories::application::railway_tracks::{
        AddTrackPurchaseInput, AddTrackPurchaseUseCase,
    };
    use crate::accessories::domain::railway_tracks::{
        TrackId, TrackInventoryId, TrackPurchaseId, TracksInventoryUowExt,
    };
    use crate::core::domain::currency::Currency;
    use crate::core::domain::monetary_amount::MonetaryAmount;
    use crate::core::domain::test_utils::MockIdProvider;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use crate::sellers::domain::seller_id::SellerId;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_add_purchase(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("should create unit of work");

        let inventory_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();

        let input = AddTrackPurchaseInput {
            id: inventory_id.clone(),
            track_id: TrackId::try_from("trn:track:acme:60100").unwrap(),
            quantity: 2,
            price: MonetaryAmount::new(1234, Currency::EUR),
            seller_id: Some(SellerId::try_from("trn:seller:model-train-shop").unwrap()),
            purchase_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
        };

        let fixed_purchase_id =
            TrackPurchaseId::try_from("trn:track-purchase:00000000-0000-0000-0000-000000000009")
                .unwrap();
        let purchase_id_provider = MockIdProvider::new(fixed_purchase_id.clone());

        let returned =
            AddTrackPurchaseUseCase::execute(&mut unit_of_work, purchase_id_provider, input)
                .await
                .expect("execute should succeed");

        assert_eq!(returned, fixed_purchase_id);

        let mut repo = unit_of_work.track_inventories_repo();
        let reloaded = repo
            .find_by_id(&inventory_id)
            .await
            .expect("find")
            .expect("inventory exists");

        assert!(
            reloaded
                .purchase_history
                .iter()
                .any(|p| p.track_id.to_string() == "trn:track:acme:60100" && p.quantity == 2)
        );
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_not_duplicate_repeated_purchase_id(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("should create unit of work");
        let inventory_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();
        let fixed_purchase_id =
            TrackPurchaseId::try_from("trn:track-purchase:00000000-0000-0000-0000-000000000010")
                .unwrap();

        for _ in 0..2 {
            let input = AddTrackPurchaseInput {
                id: inventory_id.clone(),
                track_id: TrackId::try_from("trn:track:acme:60100").unwrap(),
                quantity: 2,
                price: MonetaryAmount::new(1234, Currency::EUR),
                seller_id: None,
                purchase_date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
            };
            AddTrackPurchaseUseCase::execute(
                &mut unit_of_work,
                MockIdProvider::new(fixed_purchase_id.clone()),
                input,
            )
            .await
            .expect("purchase should be accepted");
        }

        let mut repo = unit_of_work.track_inventories_repo();
        let reloaded = repo
            .find_by_id(&inventory_id)
            .await
            .expect("find")
            .expect("inventory exists");

        assert_eq!(reloaded.purchase_history.len(), 1);
        assert_eq!(
            reloaded.inventory[&TrackId::try_from("trn:track:acme:60100").unwrap()].quantity,
            3
        );
    }
}

#[cfg(test)]
mod set_item_quantities {
    use crate::accessories::application::railway_tracks::{
        SetTrackItemQuantitiesInput, SetTrackItemQuantitiesUseCase,
    };
    use crate::accessories::domain::railway_tracks::{
        TrackId, TrackInventoryId, TracksInventoryUowExt,
    };
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use pretty_assertions::assert_eq;

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_set_item_quantity(pool: sqlx::SqlitePool) {
        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("should create unit of work");

        let inventory_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();

        let track_id = TrackId::try_from("trn:track:acme:60100").unwrap();

        let input = SetTrackItemQuantitiesInput {
            inventory_id: inventory_id.clone(),
            track_id: track_id.clone(),
            quantity: Some(5),
            required: None,
        };

        SetTrackItemQuantitiesUseCase::execute(&mut unit_of_work, input)
            .await
            .expect("set quantity should succeed");

        let mut repo = unit_of_work.track_inventories_repo();
        let reloaded = repo
            .find_by_id(&inventory_id)
            .await
            .expect("find")
            .expect("inventory exists");

        let qty = reloaded
            .inventory
            .get(&track_id)
            .map(|t| t.quantity)
            .unwrap_or_default();

        assert_eq!(qty, 5);
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_correct_quantities_stored_above_the_limit(pool: sqlx::SqlitePool) {
        const STORED: i64 = 99_999_999_999;
        let inventory_id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();
        let track_id = TrackId::try_from("trn:track:acme:60100").unwrap();
        sqlx::query("UPDATE track_inventory_items SET quantity = ?1, required = ?1")
            .bind(STORED)
            .execute(&pool)
            .await
            .expect("store the quantities");
        sqlx::query(
            "INSERT INTO track_purchases (id, inventory_id, track_id, quantity, price_amount, \
              price_currency, purchase_date) \
             VALUES ('trn:track-purchase:old', ?1, ?2, ?3, 100, 'EUR', '2026-01-31')",
        )
        .bind(inventory_id.to_string())
        .bind(track_id.to_string())
        .bind(STORED)
        .execute(&pool)
        .await
        .expect("store the purchase");
        let mut unit_of_work = SqliteUnitOfWork::new(&pool)
            .await
            .expect("should create unit of work");
        let mut repo = unit_of_work.track_inventories_repo();

        let mut inventory = repo
            .find_by_id(&inventory_id)
            .await
            .expect("find")
            .expect("inventory exists");
        assert_eq!(inventory.inventory[&track_id].quantity, STORED);
        let mut purchase = inventory.purchase_history[0].clone();
        assert_eq!(purchase.quantity, STORED);

        purchase.quantity = 9;
        inventory.update_purchase(purchase).expect("valid purchase");
        inventory
            .set_item_required(track_id.clone(), 4)
            .expect("valid quantity");
        repo.save(&mut inventory).await.expect("save");

        let reloaded = repo
            .find_by_id(&inventory_id)
            .await
            .expect("find")
            .expect("inventory exists");
        assert_eq!(reloaded.inventory[&track_id].quantity, 9);
        assert_eq!(reloaded.purchase_history[0].quantity, 9);
    }
}

#[cfg(test)]
mod get_track_inventories {
    use crate::accessories::application::railway_tracks::GetTrackInventoriesQuery;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_list_no_inventories_when_there_are_none(pool: sqlx::SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let result = GetTrackInventoriesQuery::execute(&mut uow).await.unwrap();
        assert!(result.is_empty());
    }
}

#[cfg(test)]
mod get_track_products {
    use crate::accessories::application::railway_tracks::GetTrackProductsQuery;
    use crate::core::domain::Language;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_list_no_products_when_there_are_none(pool: sqlx::SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let result = GetTrackProductsQuery::execute(&mut uow, Language::English)
            .await
            .unwrap();
        assert!(result.is_empty());
    }
}

#[cfg(test)]
mod find_track_inventory_view {
    use crate::accessories::domain::railway_tracks::{TrackInventoryId, TracksInventoryUowExt};
    use crate::core::domain::Language;
    use crate::core::infrastructure::unit_of_work::SqliteUnitOfWork;
    use pretty_assertions::assert_eq;

    #[sqlx::test(migrations = "./migrations")]
    async fn it_should_return_none_for_a_missing_inventory(pool: sqlx::SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.track_inventories_repo();

        let id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-999999999999")
                .unwrap();

        let result = repo.find_view_by_id(&id, Language::English).await.unwrap();

        assert!(result.is_none());
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_return_a_populated_view_for_a_seeded_inventory(pool: sqlx::SqlitePool) {
        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.track_inventories_repo();

        let id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();

        let result = repo
            .find_view_by_id(&id, Language::English)
            .await
            .expect("view query should succeed")
            .expect("view should exist");

        assert_eq!(result.id, id);
        assert_eq!(result.name, "Test Inventory");
        assert_eq!(result.items.len(), 1);
        assert!(result.purchases.is_empty());

        let item = &result.items[0];
        assert_eq!(item.quantity, 1);
        assert_eq!(item.required, 0);
        assert_eq!(item.track_id.to_string(), "trn:track:acme:60100");
    }

    #[sqlx::test(
        migrations = "./migrations",
        fixtures("../../../../fixtures/test_tracks_inventory.sql")
    )]
    async fn it_should_describe_the_pieces_in_the_requested_language(pool: sqlx::SqlitePool) {
        sqlx::query(
            "INSERT INTO track_product_translations (track_id, language_code, description)
             VALUES ('trn:track:acme:60100', 'de', 'Gerades Gleis')",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO track_purchases
                 (id, inventory_id, track_id, quantity, price_amount, price_currency, purchase_date)
             VALUES ('trn:track-purchase:00000000-0000-0000-0000-000000000001',
                     'trn:track-inventory:00000000-0000-0000-0000-000000000001',
                     'trn:track:acme:60100', 1, 100, 'EUR', '2026-01-31')",
        )
        .execute(&pool)
        .await
        .unwrap();
        let mut uow = SqliteUnitOfWork::new(&pool).await.unwrap();
        let mut repo = uow.track_inventories_repo();
        let id =
            TrackInventoryId::try_from("trn:track-inventory:00000000-0000-0000-0000-000000000001")
                .unwrap();

        // There is no Italian text, so the English one is used
        for (lang, expected) in [
            (Language::German, "Gerades Gleis"),
            (Language::Italian, "Straight track"),
        ] {
            let view = repo.find_view_by_id(&id, lang).await.unwrap().unwrap();
            assert_eq!(view.items[0].track_product.description, expected);
            assert_eq!(view.purchases[0].track_product.description, expected);
        }
    }
}
