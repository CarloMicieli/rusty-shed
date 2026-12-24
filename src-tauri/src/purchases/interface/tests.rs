//! Exercises the purchase command against a real database.

use super::command_args::*;
use super::command_handlers::record_purchase_inner;
use crate::core::domain::currency::Currency;
use crate::core::domain::{Language, MonetaryAmount};
use crate::core::infrastructure::error::CommandError;
use crate::search::interface::command_args::GlobalSearchArgs;
use crate::search::interface::command_handlers::global_search_inner;
use crate::state::AppState;
use chrono::{Days, Local};
use garde::Validate;
use pretty_assertions::assert_eq;
use rstest::rstest;
use serde_json::{Value, json};
use sqlx::SqlitePool;

const TABLES: [&str; 7] = [
    "collection_items",
    "purchase_infos",
    "decoder_purchases",
    "publication_purchases",
    "track_purchases",
    "scenery_purchases",
    "spare_purchases",
];

fn euros(amount: i64) -> MonetaryAmount {
    MonetaryAmount::new(amount, Currency::EUR)
}

fn model() -> RailwayModelPurchaseArgs {
    RailwayModelPurchaseArgs {
        manufacturer_id: "trn:manufacturer:acme".to_string(),
        product_code: "60100".to_string(),
        description: "Distinctive Krokodil".to_string(),
        category: "LOCOMOTIVES".to_string(),
        scale: "H0".to_string(),
        epoch: "IV".to_string(),
        power_method: "DC".to_string(),
        price_amount: 5000,
        price_currency: "EUR".to_string(),
    }
}

/// Written as the frontend sends them, which also covers the names of the fields
fn item(value: Value) -> PurchaseItemArgs {
    serde_json::from_value(value).expect("the item should be read")
}

fn decoder(id: &str) -> PurchaseItemArgs {
    item(json!({
        "type": "DECODER", "decoderId": id, "quantity": 2,
        "unitPrice": { "amount": 2500, "currency": "EUR" },
    }))
}

fn publication() -> PurchaseItemArgs {
    item(json!({
        "type": "PUBLICATION", "publicationId": "trn:publication:freight-cars",
        "price": { "amount": 1500, "currency": "EUR" },
    }))
}

fn track(quantity: u32) -> PurchaseItemArgs {
    item(json!({
        "type": "TRACK", "inventoryId": "trn:track-inventory:00000000-0000-0000-0000-000000000001",
        "trackId": "trn:track:acme:60100", "quantity": quantity,
        "price": { "amount": 4000, "currency": "EUR" },
    }))
}

fn scenery() -> PurchaseItemArgs {
    item(json!({
        "type": "SCENERY", "inventoryId": "trn:scenery-inventory:layout",
        "sceneryId": "trn:scenery:acme:110113", "quantity": 3,
        "price": { "amount": 7500, "currency": "EUR" },
    }))
}

fn spare_part() -> PurchaseItemArgs {
    item(json!({
        "type": "SPARE_PART", "spareProductId": "trn:spare-product:couplers", "quantity": 2,
        "unitPrice": { "amount": 800, "currency": "EUR" },
    }))
}

fn purchase(items: Vec<PurchaseItemArgs>) -> RecordPurchaseArgs {
    RecordPurchaseArgs {
        seller_id: Some("trn:seller:shop".to_string()),
        purchase_date: "2025-06-01".parse().expect("valid date"),
        lang: Language::Italian,
        items,
    }
}

async fn counts(pool: &SqlitePool) -> Vec<(&'static str, i64)> {
    let mut counts = Vec::new();
    for table in TABLES {
        let query = sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}"));
        let count = sqlx::query_scalar(query)
            .fetch_one(pool)
            .await
            .expect("count");
        counts.push((table, count));
    }
    counts
}

async fn number(pool: &SqlitePool, query: &'static str) -> i64 {
    sqlx::query_scalar(query)
        .fetch_one(pool)
        .await
        .expect("a number")
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_record_products_of_every_kind(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let items = vec![
        PurchaseItemArgs::RailwayModel(model()),
        decoder("trn:decoder:acme:d-100"),
        publication(),
        track(4),
        scenery(),
        spare_part(),
    ];

    record_purchase_inner(&state, purchase(items))
        .await
        .expect("the purchase should be recorded");

    assert_eq!(counts(&pool).await, TABLES.map(|table| (table, 1)).to_vec());
    for table in &TABLES[1..] {
        let shared: (Option<String>, String) = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT seller_id, purchase_date FROM {table}"
        )))
        .fetch_one(&pool)
        .await
        .expect("a purchase");
        assert_eq!(
            shared,
            (Some("trn:seller:shop".into()), "2025-06-01".into()),
            "{table}"
        );
    }
    let owned = "SELECT COUNT(*) FROM user_publications
                 WHERE status = 'OWNED' AND acquired_at = '2025-06-01'";
    assert_eq!(number(&pool, owned).await, 1);
    let tracks = "SELECT quantity FROM track_inventory_items";
    assert_eq!(number(&pool, tracks).await, 4);
    let sceneries = "SELECT quantity FROM scenery_inventory_items";
    assert_eq!(number(&pool, sceneries).await, 3);
    let spares = "SELECT quantity * package_size FROM spare_purchases";
    assert_eq!(number(&pool, spares).await, 20);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_record_nothing_when_an_item_fails(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let nothing = counts(&pool).await;
    let valid = || {
        vec![
            PurchaseItemArgs::RailwayModel(model()),
            decoder("trn:decoder:acme:d-100"),
            publication(),
            track(4),
            scenery(),
            spare_part(),
        ]
    };

    let mut unknown = valid();
    unknown.push(decoder("trn:decoder:acme:missing"));
    let error = record_purchase_inner(&state, purchase(unknown)).await;
    assert!(
        matches!(error, Err(CommandError::NotFound { .. })),
        "{error:?}"
    );
    assert_eq!(counts(&pool).await, nothing);

    let mut twice = valid();
    twice.push(publication());
    let error = record_purchase_inner(&state, purchase(twice)).await;
    assert!(
        matches!(error, Err(CommandError::Conflict { .. })),
        "{error:?}"
    );
    assert_eq!(counts(&pool).await, nothing);
    assert_eq!(
        number(&pool, "SELECT COUNT(*) FROM railway_models").await,
        0
    );
    assert_eq!(
        number(&pool, "SELECT COUNT(*) FROM track_inventory_items").await,
        0
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_need_a_seller_only_for_decoders_and_spare_parts(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let without_seller = |items| RecordPurchaseArgs {
        seller_id: None,
        ..purchase(items)
    };

    for item in [decoder("trn:decoder:acme:d-100"), spare_part()] {
        let error = record_purchase_inner(&state, without_seller(vec![track(1), item])).await;
        assert!(
            matches!(error, Err(CommandError::ValidationError { .. })),
            "{error:?}"
        );
    }
    assert_eq!(
        number(&pool, "SELECT COUNT(*) FROM track_purchases").await,
        0
    );

    let items = vec![
        PurchaseItemArgs::RailwayModel(model()),
        publication(),
        track(1),
        scenery(),
    ];
    record_purchase_inner(&state, without_seller(items))
        .await
        .expect("these need no seller");
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_record_the_same_product_twice(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let items = vec![
        PurchaseItemArgs::RailwayModel(model()),
        track(4),
        PurchaseItemArgs::RailwayModel(model()),
        track(6),
    ];

    record_purchase_inner(&state, purchase(items))
        .await
        .expect("the purchase should be recorded");

    assert_eq!(
        number(&pool, "SELECT COUNT(*) FROM railway_models").await,
        1
    );
    assert_eq!(
        number(&pool, "SELECT COUNT(*) FROM collection_items").await,
        2
    );
    assert_eq!(
        number(&pool, "SELECT quantity FROM track_inventory_items").await,
        10
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_record_a_model_without_a_price(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let unpriced = RailwayModelPurchaseArgs {
        price_amount: 0,
        ..model()
    };

    record_purchase_inner(
        &state,
        purchase(vec![PurchaseItemArgs::RailwayModel(unpriced)]),
    )
    .await
    .expect("a model needs no price");

    let unpriced = "SELECT COUNT(*) FROM purchase_infos
                    WHERE purchase_type = 'PURCHASED' AND purchased_price_amount IS NULL
                      AND purchased_price_currency IS NULL";
    assert_eq!(number(&pool, unpriced).await, 1);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_find_a_new_model_with_the_search(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    record_purchase_inner(
        &state,
        purchase(vec![PurchaseItemArgs::RailwayModel(model())]),
    )
    .await
    .expect("the purchase should be recorded");

    let search = GlobalSearchArgs {
        query: "krokodil".to_string(),
        lang: Language::Italian,
    };
    let results = global_search_inner(&state, search)
        .await
        .expect("search should succeed");
    assert_eq!(results.len(), 1);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_refuse_invalid_arguments(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let nothing = counts(&pool).await;
    let tomorrow = Local::now().date_naive() + Days::new(1);
    let refused = [
        purchase(vec![]),
        RecordPurchaseArgs {
            purchase_date: tomorrow,
            ..purchase(vec![track(1)])
        },
        purchase(vec![track(0)]),
        RecordPurchaseArgs {
            seller_id: Some("not-a-trn".to_string()),
            ..purchase(vec![track(1)])
        },
    ];

    for args in refused {
        let error = record_purchase_inner(&state, args).await;
        assert!(
            matches!(error, Err(CommandError::ValidationError { .. })),
            "{error:?}"
        );
    }
    assert_eq!(counts(&pool).await, nothing);
}

#[test]
fn it_should_point_at_the_invalid_item() {
    let free = PurchaseItemArgs::Publication(PublicationItemArgs {
        publication_id: "trn:publication:freight-cars".try_into().expect("valid id"),
        price: euros(0),
    });
    let report = purchase(vec![track(1), free]).validate().unwrap_err();
    let paths: Vec<_> = report.iter().map(|(path, _)| path.to_string()).collect();
    assert_eq!(paths.len(), 1);
    assert!(paths[0].starts_with("items[1]"), "{paths:?}");
}

#[test]
fn it_should_not_read_a_malformed_date() {
    let args =
        |date: &str| json!({ "sellerId": null, "purchaseDate": date, "lang": "en", "items": [] });
    assert!(serde_json::from_value::<RecordPurchaseArgs>(args("2025-06-01")).is_ok());
    assert!(serde_json::from_value::<RecordPurchaseArgs>(args("06-01-2025")).is_err());
}

#[rstest]
#[case::price("price_amount", None, |item: &mut RailwayModelPurchaseArgs| item.price_amount = -1)]
#[case::currency("price_currency", None, |item: &mut RailwayModelPurchaseArgs| item.price_currency = "EU".into())]
#[case::category("category", Some("error_invalid_category"), |item: &mut RailwayModelPurchaseArgs| item.category = "NOT_A_CATEGORY".into())]
#[case::scale("scale", Some("error_invalid_scale"), |item: &mut RailwayModelPurchaseArgs| item.scale = "NOSCALE".into())]
#[case::power_method("power_method", Some("error_invalid_power_method"), |item: &mut RailwayModelPurchaseArgs| item.power_method = "STEAM".into())]
fn it_should_refuse_an_invalid_model(
    #[case] field: &str,
    #[case] message: Option<&str>,
    #[case] change: fn(&mut RailwayModelPurchaseArgs),
) {
    let mut item = model();
    assert!(item.validate().is_ok());
    change(&mut item);
    let report = item.validate().unwrap_err();
    assert!(
        report.iter().any(|(path, error)| path.to_string() == field
            && message.is_none_or(|message| error.to_string().contains(message))),
        "{report}"
    );
}
