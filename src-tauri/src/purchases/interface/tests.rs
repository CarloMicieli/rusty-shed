//! Exercises the purchase command against a real database.

use super::command_args::*;
use super::command_handlers::{
    convert_purchases_inner, get_purchase_currency_status_inner, record_purchase_inner,
};
use crate::collecting::interface::command_handlers::{
    add_railway_model_to_collection_inner, receive_preorder_inner, update_collection_item_inner,
};
use crate::collecting::interface::{
    AddRailwayModelToCollectionArgs, CollectionItemUpdateArgs, ReceivePreorderArgs,
    UpdateCollectionItemArgs,
};
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::ExchangeRateFailure;
use crate::core::domain::{Language, MonetaryAmount};
use crate::core::infrastructure::error::CommandError;
use crate::purchases::application::pricing_testing::{FakeRates, FakeSettings, pricing_with};
use crate::purchases::application::{PurchaseConversionReport, PurchasePricing};
use crate::purchases::domain::PurchaseCurrencyStatus;
use crate::search::interface::command_args::GlobalSearchArgs;
use crate::search::interface::command_handlers::global_search_inner;
use crate::settings::application::update_settings::UpdateSettingsInput;
use crate::settings::interface::commands::update_settings_inner;
use crate::state::AppState;
use chrono::{Days, Local, NaiveDate};
use garde::Validate;
use pretty_assertions::assert_eq;
use rstest::rstest;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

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
        railway_model: serde_json::from_value(json!({
            "manufacturerId": "trn:manufacturer:acme",
            "productCode": "60100",
            "description": { "it": "Distinctive Krokodil" },
            "category": "LOCOMOTIVES",
            "scale": "H0",
            "epoch": "IV",
            "powerMethod": "DC",
            "rollingStocks": [],
        }))
        .expect("the model should be read"),
        price_amount: 5000,
        price_currency: "EUR".to_string(),
        purchase_condition: None,
        model_condition: None,
        box_condition: None,
        notes: None,
        preorder: None,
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
        PurchaseItemArgs::RailwayModel(Box::new(model())),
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
            PurchaseItemArgs::RailwayModel(Box::new(model())),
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
async fn it_should_record_every_kind_of_item_without_a_seller(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let items = vec![
        PurchaseItemArgs::RailwayModel(Box::new(model())),
        decoder("trn:decoder:acme:d-100"),
        spare_part(),
        publication(),
        track(1),
        scenery(),
    ];
    let args = RecordPurchaseArgs {
        seller_id: None,
        ..purchase(items)
    };
    record_purchase_inner(&state, args)
        .await
        .expect("the purchase should be recorded");

    for table in ["decoder_purchases", "spare_purchases"] {
        let sellers: Vec<Option<String>> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT seller_id FROM {table}"
        )))
        .fetch_all(&pool)
        .await
        .expect("the purchases should be read");
        assert_eq!(sellers, [None]);
    }
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_record_the_same_product_twice(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let items = vec![
        PurchaseItemArgs::RailwayModel(Box::new(model())),
        track(4),
        PurchaseItemArgs::RailwayModel(Box::new(model())),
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
async fn it_should_record_the_vehicles_of_a_new_model(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    sqlx::query(
        "INSERT INTO railway_companies (id, name, registered_company_name, country_code, status,
                                        created_at, updated_at)
         VALUES ('trn:railway-company:fs', 'FS', NULL, 'IT', 'ACTIVE',
                 '2025-01-01T00:00:00+00:00', '2025-01-01 00:00:00')",
    )
    .execute(&pool)
    .await
    .expect("a railway company");
    let vehicle = json!({
        "prototype": {
            "kind": "described", "railwayCompanyId": "trn:railway-company:fs", "category": "FREIGHT_CAR",
            "seriesCode": "Test 123", "series": null, "language": "en",
        },
        "roadNumber": "0001",
    });
    let mut model = model();
    model.railway_model.rolling_stocks =
        vec![serde_json::from_value(vehicle).expect("the vehicle should be read")];

    record_purchase_inner(
        &state,
        purchase(vec![PurchaseItemArgs::RailwayModel(Box::new(model))]),
    )
    .await
    .expect("the purchase should be recorded");

    let owned = "SELECT COUNT(*) FROM owned_rolling_stocks ors
                 JOIN rolling_stocks rs ON rs.id = ors.rolling_stock_id
                 WHERE rs.road_number = '0001'";
    assert_eq!(number(&pool, owned).await, 1);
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
        purchase(vec![PurchaseItemArgs::RailwayModel(Box::new(unpriced))]),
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
async fn it_should_keep_the_details_of_each_model(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let used = RailwayModelPurchaseArgs {
        purchase_condition: Some("PRE_OWNED".to_string()),
        model_condition: Some("VERY_GOOD".to_string()),
        box_condition: Some("NO_BOX".to_string()),
        notes: Some("One buffer is missing".to_string()),
        ..model()
    };

    record_purchase_inner(
        &state,
        purchase(vec![
            PurchaseItemArgs::RailwayModel(Box::new(used)),
            PurchaseItemArgs::RailwayModel(Box::new(model())),
        ]),
    )
    .await
    .expect("the purchase should be recorded");

    let used = "SELECT COUNT(*) FROM collection_items
                WHERE purchase_condition = 'PRE_OWNED' AND model_condition = 'VERY_GOOD'
                  AND box_condition = 'NO_BOX' AND notes = 'One buffer is missing'";
    assert_eq!(number(&pool, used).await, 1);
    let plain = "SELECT COUNT(*) FROM collection_items
                 WHERE purchase_condition IS NULL AND model_condition IS NULL
                   AND box_condition IS NULL AND notes IS NULL";
    assert_eq!(number(&pool, plain).await, 1);
}

fn preorder(deposit_amount: i64) -> PurchaseItemArgs {
    PurchaseItemArgs::RailwayModel(Box::new(RailwayModelPurchaseArgs {
        // No rate is needed until it is received
        price_currency: "CHF".to_string(),
        preorder: Some(PreorderTermsArgs {
            deposit_amount,
            expected_date: NaiveDate::from_ymd_opt(2030, 5, 1),
        }),
        ..model()
    }))
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_record_a_preorder_with_the_rest_of_a_purchase(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());

    record_purchase_inner(&state, purchase(vec![preorder(1000), track(1)]))
        .await
        .expect("the purchase should be recorded");

    let preorders = "SELECT COUNT(*) FROM purchase_infos
                     WHERE purchase_type = 'PREORDER' AND purchased_price_amount IS NULL
                       AND deposit_amount = 1000 AND deposit_currency = 'CHF'
                       AND preorder_total_amount = 5000 AND preorder_total_currency = 'CHF'
                       AND expected_date = '2030-05-01'";
    assert_eq!(number(&pool, preorders).await, 1);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_refuse_a_deposit_above_the_total(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let nothing = counts(&pool).await;

    let result = record_purchase_inner(&state, purchase(vec![track(1), preorder(5001)])).await;

    assert!(
        matches!(result, Err(CommandError::BusinessRule { .. })),
        "{result:?}"
    );
    assert_eq!(counts(&pool).await, nothing);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_find_a_new_model_with_the_search(pool: SqlitePool) {
    let state = AppState::for_test(pool);
    record_purchase_inner(
        &state,
        purchase(vec![PurchaseItemArgs::RailwayModel(Box::new(model()))]),
    )
    .await
    .expect("the purchase should be recorded");

    let search = GlobalSearchArgs {
        query: "krokodil".to_string(),
        lang: Language::Italian,
        offset: 0,
    };
    let page = global_search_inner(&state, search)
        .await
        .expect("search should succeed");
    assert_eq!(page.results.len(), 1);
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
    let args = |date: &str| json!({ "sellerId": null, "purchaseDate": date, "items": [] });
    assert!(serde_json::from_value::<RecordPurchaseArgs>(args("2025-06-01")).is_ok());
    assert!(serde_json::from_value::<RecordPurchaseArgs>(args("06-01-2025")).is_err());
}

#[rstest]
#[case::price("price_amount", None, |item: &mut RailwayModelPurchaseArgs| item.price_amount = -1)]
#[case::currency("price_currency", None, |item: &mut RailwayModelPurchaseArgs| item.price_currency = "EU".into())]
#[case::purchase_condition("purchase_condition", None, |item: &mut RailwayModelPurchaseArgs| item.purchase_condition = Some("STOLEN".into()))]
#[case::model_condition("model_condition", None, |item: &mut RailwayModelPurchaseArgs| item.model_condition = Some("SHINY".into()))]
#[case::box_condition("box_condition", None, |item: &mut RailwayModelPurchaseArgs| item.box_condition = Some("A_BAG".into()))]
#[case::notes("notes", None, |item: &mut RailwayModelPurchaseArgs| item.notes = Some("a".repeat(2001)))]
#[case::deposit("preorder.deposit_amount", None, |item: &mut RailwayModelPurchaseArgs| item.preorder = Some(PreorderTermsArgs { deposit_amount: -1, expected_date: None }))]
#[case::category("railway_model.category", Some("error_invalid_category"), |item: &mut RailwayModelPurchaseArgs| item.railway_model.category = "NOT_A_CATEGORY".into())]
#[case::scale("railway_model.scale", Some("error_invalid_scale"), |item: &mut RailwayModelPurchaseArgs| item.railway_model.scale = "NOSCALE".into())]
#[case::power_method("railway_model.power_method", Some("error_invalid_power_method"), |item: &mut RailwayModelPurchaseArgs| item.railway_model.power_method = "STEAM".into())]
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

// ── Other currencies ─────────────────────────────────────────────────────

fn one_of_each(currency: &str) -> Vec<PurchaseItemArgs> {
    let price = |amount: i64| json!({ "amount": amount, "currency": currency });
    let model = PurchaseItemArgs::RailwayModel(Box::new(RailwayModelPurchaseArgs {
        price_currency: currency.to_string(),
        ..model()
    }));
    let others = [
        json!({
            "type": "DECODER", "decoderId": "trn:decoder:acme:d-100", "quantity": 2,
            "unitPrice": price(2500),
        }),
        json!({
            "type": "PUBLICATION", "publicationId": "trn:publication:freight-cars",
            "price": price(1500),
        }),
        json!({
            "type": "TRACK", "trackId": "trn:track:acme:60100", "quantity": 4,
            "inventoryId": "trn:track-inventory:00000000-0000-0000-0000-000000000001",
            "price": price(4000),
        }),
        json!({
            "type": "SCENERY", "inventoryId": "trn:scenery-inventory:layout",
            "sceneryId": "trn:scenery:acme:110113", "quantity": 3, "price": price(7500),
        }),
        json!({
            "type": "SPARE_PART", "spareProductId": "trn:spare-product:couplers", "quantity": 2,
            "unitPrice": price(800),
        }),
    ];
    [model].into_iter().chain(others.map(item)).collect()
}

/// The state, in euros, and the provider, which can be told to fail.
fn online(pool: &SqlitePool, rate: Decimal) -> (AppState, Arc<FakeRates>) {
    let (pricing, rates) = pricing_with(Some(rate));
    let state = AppState::for_test(pool.clone()).with_pricing(pricing);
    (state, rates)
}

type ValueRow = (String, i64, String, i64, String, Option<String>);

async fn values(pool: &SqlitePool) -> Vec<ValueRow> {
    sqlx::query_as(
        "SELECT kind, purchase_amount, purchase_currency, collection_value, collection_currency, \
                exchange_rate \
         FROM purchase_values ORDER BY kind",
    )
    .fetch_all(pool)
    .await
    .expect("values")
}

async fn total(pool: &SqlitePool) -> (i64, String) {
    sqlx::query_as("SELECT total_value_amount, total_value_currency FROM collections")
        .fetch_one(pool)
        .await
        .expect("total")
}

fn is_unreachable<T>(result: &Result<T, CommandError>) -> bool {
    matches!(
        result,
        Err(CommandError::ExchangeRateUnavailable {
            reason: ExchangeRateFailure::Unreachable,
            ..
        })
    )
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_value_every_kind_in_the_currency_of_the_user(pool: SqlitePool) {
    let (state, rates) = online(&pool, dec!(0.5));

    record_purchase_inner(&state, purchase(one_of_each("USD")))
        .await
        .expect("the purchase should be recorded");

    let row = |kind: &str, paid, value| {
        let rate = Some("0.5".to_string());
        (kind.into(), paid, "USD".into(), value, "EUR".into(), rate)
    };
    assert_eq!(
        values(&pool).await,
        [
            row("DECODER", 5000, 2500),
            row("PUBLICATION", 1500, 750),
            row("RAILWAY_MODEL", 5000, 2500),
            row("SCENERY", 7500, 3750),
            row("SPARE_PART", 1600, 800),
            row("TRACK", 4000, 2000),
        ]
    );
    assert_eq!(total(&pool).await, (2500, "EUR".to_string()));
    let origin: (String, String) =
        sqlx::query_as("SELECT exchange_rate_date, exchange_rate_provider FROM track_purchases")
            .fetch_one(&pool)
            .await
            .expect("origin");
    assert_eq!(origin, ("2025-05-31".into(), "TEST".into()));
    assert_eq!(rates.asked.lock().len(), 1);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_save_the_currency_of_the_user_as_it_is(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    record_purchase_inner(&state, purchase(one_of_each("EUR")))
        .await
        .expect("no rate is needed");
    for (kind, paid, _, value, currency, rate) in values(&pool).await {
        assert_eq!(
            (value, currency.as_str(), rate),
            (paid, "EUR", None),
            "{kind}"
        );
    }
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_save_nothing_without_a_rate(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let nothing = counts(&pool).await;
    for item in one_of_each("USD") {
        let result = record_purchase_inner(&state, purchase(vec![track(1), item])).await;
        assert!(is_unreachable(&result), "{result:?}");
        assert_eq!(counts(&pool).await, nothing);
    }
}

async fn change(
    state: &AppState,
    id: &str,
    update: CollectionItemUpdateArgs,
) -> Result<(), CommandError> {
    let args = UpdateCollectionItemArgs {
        collection_item_id: id.to_string(),
        update,
    };
    update_collection_item_inner(state, args).await.map(|_| ())
}

fn price(amount: i64, currency: &str) -> CollectionItemUpdateArgs {
    CollectionItemUpdateArgs::Price {
        amount: Some(amount),
        currency: Some(currency.to_string()),
    }
}

async fn item_id(pool: &SqlitePool) -> String {
    sqlx::query_scalar("SELECT id FROM collection_items")
        .fetch_one(pool)
        .await
        .expect("an item")
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_value_a_changed_purchase_again(pool: SqlitePool) {
    let (state, rates) = online(&pool, dec!(0.5));
    let in_dollars = one_of_each("USD").into_iter().take(1).collect();
    record_purchase_inner(&state, purchase(in_dollars))
        .await
        .expect("the purchase should be recorded");
    let id = item_id(&pool).await;
    let on = |date: &str| CollectionItemUpdateArgs::PurchaseDate {
        purchase_date: Some(date.parse().expect("valid date")),
    };

    // The rate of the day is already known
    *rates.rate.lock() = None;
    change(&state, &id, price(8000, "USD"))
        .await
        .expect("offline");
    assert_eq!(total(&pool).await.0, 4000);

    let moved = change(&state, &id, on("2025-06-10")).await;
    assert!(is_unreachable(&moved), "{moved:?}");
    let date = "SELECT COUNT(*) FROM purchase_infos WHERE purchase_date = '2025-06-01'";
    assert_eq!(number(&pool, date).await, 1);

    *rates.rate.lock() = Some(dec!(0.25));
    change(&state, &id, on("2025-06-10")).await.expect("online");
    assert_eq!(total(&pool).await.0, 2000);

    change(&state, &id, price(900, "EUR"))
        .await
        .expect("no rate is needed");
    assert_eq!(total(&pool).await.0, 900);
    let converted = "SELECT COUNT(*) FROM purchase_infos WHERE exchange_rate IS NOT NULL";
    assert_eq!(number(&pool, converted).await, 0);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_value_a_preorder_when_it_is_received(pool: SqlitePool) {
    let (state, rates) = online(&pool, dec!(0.5));
    *rates.rate.lock() = None;
    let args: AddRailwayModelToCollectionArgs = serde_json::from_value(json!({
        "railwayModel": {
            "manufacturerId": "trn:manufacturer:acme", "productCode": "1", "description": {"en": "Model"},
            "category": "LOCOMOTIVES", "scale": "H0", "epoch": "IV", "powerMethod": "DC",
            "rollingStocks": [], "details": {}, "deliveryDate": null, "availabilityStatus": null,
        },
        "priceAmount": 9000, "priceCurrency": "USD", "sellerId": null,
        "addedDate": "2025-03-01", "purchaseDate": "2025-03-01",
        "purchaseCondition": null, "modelCondition": null, "boxCondition": null, "notes": null,
        "purchaseType": "PREORDER", "depositAmount": 1000, "depositCurrency": "USD",
        "preorderTotalAmount": 9000, "preorderTotalCurrency": "USD", "expectedDate": null,
    }))
    .expect("arguments");
    add_railway_model_to_collection_inner(&state, args)
        .await
        .expect("a pre-order needs no rate");
    assert_eq!(total(&pool).await.0, 0);

    let item_id = item_id(&pool).await;
    let receive = || {
        receive_preorder_inner(
            &state,
            ReceivePreorderArgs {
                item_id: item_id.clone(),
                received_date: "2025-05-02".to_string(),
            },
        )
    };
    let offline = receive().await;
    assert!(is_unreachable(&offline), "{offline:?}");
    let waiting = "SELECT COUNT(*) FROM purchase_infos WHERE purchase_type = 'PREORDER'";
    assert_eq!(number(&pool, waiting).await, 1);

    *rates.rate.lock() = Some(dec!(0.5));
    receive().await.expect("the pre-order should be received");
    assert_eq!(total(&pool).await, (4500, "EUR".to_string()));
    let asked = rates.asked.lock().last().copied();
    assert_eq!(
        asked,
        Some((Currency::USD, "2025-05-02".parse().expect("valid date")))
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_keep_the_currency_while_there_are_purchases(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    let to = |currency: &str| UpdateSettingsInput {
        currency: Some(currency.to_string()),
        favourite_scale: Some("N".to_string()),
        ..UpdateSettingsInput::default()
    };
    let euros = || FakeSettings::in_currency("EUR");

    let changed = update_settings_inner(&state, euros(), to("CHF")).await;
    assert_eq!(changed.expect("there are no purchases").currency, "CHF");
    let unknown = update_settings_inner(&state, euros(), to("XYZ")).await;
    assert!(matches!(unknown, Err(CommandError::ValidationError { .. })));

    record_purchase_inner(&state, purchase(vec![track(1)]))
        .await
        .expect("the purchase should be recorded");
    let refused = update_settings_inner(&state, euros(), to("CHF")).await;
    assert!(
        matches!(refused, Err(CommandError::BusinessRule { .. })),
        "{refused:?}"
    );
    let others = update_settings_inner(&state, euros(), to("EUR")).await;
    assert_eq!(
        others.expect("the currency is the same").favourite_scale,
        "N"
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_convert_the_purchases_in_another_currency(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    record_purchase_inner(&state, purchase(one_of_each("EUR")))
        .await
        .expect("the purchase should be recorded");
    // As they were before purchases were converted
    for sql in [
        "UPDATE purchase_infos SET purchased_price_currency = 'USD'",
        "UPDATE decoder_purchases SET price_currency = 'USD'",
        "UPDATE track_purchases SET price_currency = 'GBP'",
    ] {
        sqlx::query(sql).execute(&pool).await.expect("update");
    }
    let status = |unconverted_count| PurchaseCurrencyStatus {
        purchase_count: 6,
        unconverted_count,
    };
    let current = || async {
        get_purchase_currency_status_inner(&state)
            .await
            .expect("status")
    };
    assert_eq!(current().await, status(3));

    let (online, rates) = online(&pool, dec!(0.5));
    *rates.unknown.lock() = Some(Currency::GBP);
    let report = convert_purchases_inner(&online).await.expect("a report");
    assert_eq!(
        report,
        PurchaseConversionReport {
            converted_count: 2,
            failed_count: 1
        }
    );
    assert_eq!(rates.asked.lock().len(), 2);
    assert_eq!(current().await, status(1));
    assert_eq!(total(&pool).await, (2500, "EUR".to_string()));

    // With no connection nothing changes
    let report = convert_purchases_inner(&state).await.expect("a report");
    assert_eq!(
        report,
        PurchaseConversionReport {
            converted_count: 0,
            failed_count: 1
        }
    );
    assert_eq!(current().await, status(1));

    // Somebody whose currency is the one they were paid in needs no rate
    let dollars = PurchasePricing::new(
        Arc::new(FakeSettings::in_currency("USD")),
        Arc::new(FakeRates::default()),
    );
    let dollars = AppState::for_test(pool.clone()).with_pricing(dollars);
    let report = convert_purchases_inner(&dollars).await.expect("a report");
    assert_eq!(report.converted_count, 2);
    assert_eq!(total(&pool).await, (5000, "USD".to_string()));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_put_new_items_of_a_kind_in_the_same_new_inventory(pool: SqlitePool) {
    for sql in [
        "DELETE FROM track_inventories",
        "DELETE FROM scenery_inventories",
    ] {
        sqlx::query(sql).execute(&pool).await.expect("delete");
    }
    let state = AppState::for_test(pool.clone());
    let price = json!({ "amount": 1000, "currency": "EUR" });
    let track = || {
        item(json!({
            "type": "TRACK", "inventoryId": null, "newInventoryName": "My track",
            "trackId": "trn:track:acme:60100", "quantity": 2, "price": price,
        }))
    };
    let scenery = || {
        item(json!({
            "type": "SCENERY", "inventoryId": null, "newInventoryName": "My scenery",
            "sceneryId": "trn:scenery:acme:110113", "quantity": 1, "price": price,
        }))
    };
    const INVENTORIES: &str = "SELECT (SELECT COUNT(*) FROM track_inventories) \
         + (SELECT COUNT(*) FROM scenery_inventories)";

    let failing = vec![track(), scenery(), decoder("trn:decoder:acme:missing")];
    record_purchase_inner(&state, purchase(failing))
        .await
        .expect_err("the decoder is missing");
    assert_eq!(number(&pool, INVENTORIES).await, 0);

    let items = vec![track(), scenery(), track(), scenery()];
    record_purchase_inner(&state, purchase(items))
        .await
        .expect("the purchase should be recorded");
    assert_eq!(number(&pool, INVENTORIES).await, 2);
    for (query, expected) in [
        ("SELECT SUM(quantity) FROM track_inventory_items", 4),
        ("SELECT SUM(quantity) FROM scenery_inventory_items", 2),
    ] {
        assert_eq!(number(&pool, query).await, expected, "{query}");
    }
}
