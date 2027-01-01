//! Exercises the spare parts commands against a real database.

use super::command_handlers::*;
use super::spare_parts_args::*;
use super::spare_parts_handlers::*;
use crate::core::domain::currency::Currency;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::domain::validation::ValidationErrorParam;
use crate::core::infrastructure::error::CommandError;
use crate::maintenance::domain::spare_parts_views::SpareMovementKind;
use crate::maintenance::domain::{
    MaintenanceCardId, MaintenanceType, SparePartType, SpareProductId, SparePurchaseId,
};
use crate::state::AppState;
use pretty_assertions::assert_eq;
use sqlx::SqlitePool;

const VEHICLE: &str = "trn:owned-rolling-stock:d3606635-4c4e-462b-ae9f-02c7ce47bc70";

async fn setup(pool: &SqlitePool) -> (AppState, SpareProductId) {
    sqlx::query("INSERT INTO sellers (id, name, type) VALUES ('trn:seller:shop', 'Shop', 'SHOP')")
        .execute(pool)
        .await
        .expect("seller");
    let state = AppState::for_test(pool.clone());
    let id = create_spare_product_inner(&state, product("Close couplers", 50))
        .await
        .expect("create product");
    (state, id)
}

fn product(name: &str, package_size: u32) -> SpareProductArgs {
    SpareProductArgs {
        name: name.to_string(),
        manufacturer_id: "trn:manufacturer:acme".try_into().unwrap(),
        product_code: None,
        description: None,
        part_type: SparePartType::Couplers,
        package_size,
    }
}

fn packages(quantity: u32) -> SparePurchaseArgs {
    SparePurchaseArgs {
        seller_id: Some("trn:seller:shop".try_into().unwrap()),
        quantity,
        unit_price: MonetaryAmount::new(800, Currency::EUR),
        purchase_date: "2026-01-10".parse().unwrap(),
    }
}

async fn buy(state: &AppState, id: &SpareProductId, quantity: u32) -> SparePurchaseId {
    let args = NewSparePurchaseArgs {
        spare_product_id: id.clone(),
        purchase: packages(quantity),
    };
    add_spare_purchase_inner(state, args).await.expect("buy")
}

async fn replace_couplers(
    state: &AppState,
    id: &SpareProductId,
    quantity: u32,
    kind: MaintenanceType,
) -> Result<MaintenanceCardId, CommandError> {
    let args = LogMaintenanceArgs {
        owned_rolling_stock_id: VEHICLE.try_into().unwrap(),
        date_performed: "2026-02-01".parse().unwrap(),
        maintenance_type: Some(kind),
        notes: None,
        next_maintenance_date: None,
        spare_part: Some(UsedSparePartArgs {
            spare_product_id: id.clone(),
            quantity,
        }),
    };
    log_maintenance_inner(state, args).await
}

async fn stock(state: &AppState) -> i64 {
    get_spare_products_inner(state).await.expect("products")[0].stock
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .expect("count")
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_update_stock_on_purchases_and_services(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    let purchase_id = buy(&state, &id, 2).await;
    assert_eq!(stock(&state).await, 100);

    let card_id = replace_couplers(&state, &id, 4, MaintenanceType::CouplerChange)
        .await
        .expect("enough couplers");
    assert_eq!(stock(&state).await, 96);

    let history = get_spare_product_history_inner(&state, id.clone())
        .await
        .expect("history");
    let movements: Vec<_> = history
        .movements
        .iter()
        .map(|movement| (movement.kind, movement.quantity))
        .collect();
    assert_eq!(
        movements,
        [
            (SpareMovementKind::Maintenance, -4),
            (SpareMovementKind::Purchase, 100)
        ]
    );
    assert_eq!(
        history.movements[0].maintenance_card_id,
        Some(card_id.clone())
    );
    assert_eq!(history.purchases[0].total_price.amount, 1_600);
    assert_eq!(history.purchases[0].seller_name.as_deref(), Some("Shop"));

    // The service remembers what it used
    let card = get_maintenance_card_inner(&state, card_id)
        .await
        .expect("card")
        .expect("the vehicle has a card");
    let service = &card.events[0];
    let used = service.spare_part.as_ref().expect("spare part");
    assert_eq!((used.name.as_str(), used.quantity), ("Close couplers", 4));
    assert!(card.events[1].spare_part.is_none());

    // The purchase can shrink, and its movement with it
    let args = UpdateSparePurchaseArgs {
        spare_product_id: id.clone(),
        purchase_id,
        purchase: packages(1),
    };
    update_spare_purchase_inner(&state, args)
        .await
        .expect("46 pieces are left");
    assert_eq!(stock(&state).await, 46);

    delete_maintenance_event_inner(&state, service.id)
        .await
        .expect("delete");
    assert_eq!(stock(&state).await, 50);
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_leave_nothing_behind_on_a_shortage(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    buy(&state, &id, 1).await;
    // A vehicle without a card, which would get one
    sqlx::query("DELETE FROM maintenance_cards")
        .execute(&pool)
        .await
        .expect("no cards");

    let error = replace_couplers(&state, &id, 53, MaintenanceType::CouplerChange)
        .await
        .expect_err("three pieces short");

    let CommandError::ValidationError { fields, .. } = error else {
        panic!("expected a validation error, got {error:?}");
    };
    let error = &fields["quantity"][0];
    assert_eq!(error.code, "error_insufficient_stock");
    assert_eq!(error.params["available"], ValidationErrorParam::Number(50));
    assert_eq!(error.params["missing"], ValidationErrorParam::Number(3));
    assert_eq!(count(&pool, "maintenance_cards").await, 0);
    assert_eq!(count(&pool, "maintenance_events").await, 0);
    assert_eq!(stock(&state).await, 50);

    // Using exactly what is left works, and creates the card
    replace_couplers(&state, &id, 50, MaintenanceType::CouplerChange)
        .await
        .expect("enough couplers");
    assert_eq!(count(&pool, "maintenance_cards").await, 1);
    assert_eq!(stock(&state).await, 0);
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_not_use_couplers_in_other_services(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    buy(&state, &id, 1).await;
    let events = count(&pool, "maintenance_events").await;

    let result = replace_couplers(&state, &id, 2, MaintenanceType::Lubrication).await;

    assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    assert_eq!(count(&pool, "maintenance_events").await, events);
    assert_eq!(stock(&state).await, 50);
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_keep_pieces_used_when_the_vehicle_leaves(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    buy(&state, &id, 1).await;
    replace_couplers(&state, &id, 2, MaintenanceType::CouplerChange)
        .await
        .expect("enough couplers");

    sqlx::query("DELETE FROM owned_rolling_stocks")
        .execute(&pool)
        .await
        .expect("remove the vehicle");

    assert_eq!(count(&pool, "maintenance_events").await, 0);
    assert_eq!(stock(&state).await, 48);
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_keep_purchases_with_used_pieces(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    let purchase_id = buy(&state, &id, 1).await;
    let delete = || DeleteSparePurchaseArgs {
        spare_product_id: id.clone(),
        purchase_id: purchase_id.clone(),
    };
    let card_id = replace_couplers(&state, &id, 2, MaintenanceType::CouplerChange)
        .await
        .expect("enough couplers");

    let result = delete_spare_purchase_inner(&state, delete()).await;
    assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    let result = delete_spare_product_inner(&state, id.clone()).await;
    assert!(matches!(result, Err(CommandError::Conflict { .. })));

    let card = get_maintenance_card_inner(&state, card_id)
        .await
        .expect("card")
        .expect("the vehicle has a card");
    delete_maintenance_event_inner(&state, card.events[0].id)
        .await
        .expect("delete the service");
    delete_spare_purchase_inner(&state, delete())
        .await
        .expect("nothing uses it any more");
    assert_eq!(count(&pool, "spare_stock_movements").await, 0);
    delete_spare_product_inner(&state, id)
        .await
        .expect("never bought");
    assert_eq!(count(&pool, "spare_products").await, 0);
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_keep_past_purchases_of_a_changed_product(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    buy(&state, &id, 2).await;

    let args = UpdateSpareProductArgs {
        id: id.clone(),
        product: product("Close couplers", 10),
    };
    update_spare_product_inner(&state, args)
        .await
        .expect("update");
    assert_eq!(stock(&state).await, 100);
    buy(&state, &id, 1).await;
    assert_eq!(stock(&state).await, 110);

    // Names are unique for each manufacturer, whatever their case
    let result = create_spare_product_inner(&state, product("CLOSE couplers", 5)).await;
    assert!(matches!(result, Err(CommandError::Conflict { .. })));
    let result = create_spare_product_inner(&state, product("Other", 0)).await;
    assert!(matches!(result, Err(CommandError::ValidationError { .. })));
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_change_and_remove_the_code_of_a_product(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    for (code, stored) in [(Some(" 40270 "), Some("40270")), (Some(" "), None)] {
        let args = UpdateSpareProductArgs {
            id: id.clone(),
            product: SpareProductArgs {
                product_code: code.map(str::to_string),
                ..product("Close couplers", 50)
            },
        };
        update_spare_product_inner(&state, args)
            .await
            .expect("update");
        let products = get_spare_products_inner(&state).await.expect("products");
        assert_eq!(products[0].product_code.as_deref(), stored);
    }
}

#[sqlx::test(fixtures("../../../fixtures/test_maintenance.sql"))]
async fn it_should_refuse_a_purchase_in_the_future(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    let args = NewSparePurchaseArgs {
        spare_product_id: id,
        purchase: SparePurchaseArgs {
            purchase_date: "2099-12-31".parse().unwrap(),
            ..packages(1)
        },
    };

    let result = add_spare_purchase_inner(&state, args).await;

    assert!(matches!(result, Err(CommandError::ValidationError { .. })));
    assert_eq!(stock(&state).await, 0);
}
