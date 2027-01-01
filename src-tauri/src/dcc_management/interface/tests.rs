//! The decoder stock from the commands down to the database.

use super::command_args::{
    DecoderPurchaseArgs, NewDecoderArgs, NewDigitalRollingStockArgs, RemoveDecoderArgs,
    UpdateDigitalRollingStockArgs,
};
use super::command_handlers::*;
use crate::catalog::domain::railway_model::DccInterface;
use crate::core::domain::Language;
use crate::core::domain::currency::Currency;
use crate::core::domain::domain_error::RefusalReason;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::infrastructure::error::CommandError;
use crate::dcc_management::domain::{DecoderId, DecoderPurchaseId, DecoderType, DigitalProtocol};
use crate::sellers::domain::seller_id::SellerId;
use crate::state::AppState;
use chrono::NaiveDate;
use pretty_assertions::assert_eq;
use sqlx::SqlitePool;

/// From the fixture: a DCC-ready vehicle with a decoder that was never bought.
const VEHICLE: &str = "trn:owned-rolling-stock:11111111-1111-1111-1111-111111111111";
const DECODER: &str = "trn:decoder:acme:d-100";
const OTHER_DECODER: &str = "trn:decoder:acme:d-200";

async fn state(pool: &SqlitePool) -> AppState {
    for sql in [
        "INSERT INTO sellers (id, name, type) VALUES ('trn:seller:shop', 'Shop', 'SHOP')",
        "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
         VALUES ('trn:decoder:acme:d-200', 'trn:manufacturer:acme', 'D-200', 'SOUND', 'DCC', 'NEM_652')",
        "UPDATE rolling_stocks SET dcc_interface = 'PLUX_22'",
    ] {
        sqlx::query(sql).execute(pool).await.expect("seed");
    }
    AppState::for_test(pool.clone())
}

fn purchase(decoder: &str, quantity: i64) -> DecoderPurchaseArgs {
    DecoderPurchaseArgs {
        decoder_id: DecoderId::try_from(decoder).expect("valid id"),
        quantity,
        unit_price: MonetaryAmount::new(2_500, Currency::EUR),
        seller_id: Some(SellerId::try_from("trn:seller:shop").expect("valid id")),
        purchase_date: NaiveDate::from_ymd_opt(2026, 3, 1).expect("valid date"),
    }
}

async fn buy(state: &AppState, decoder: &str, quantity: i64) -> DecoderPurchaseId {
    add_decoder_purchase_inner(state, purchase(decoder, quantity))
        .await
        .expect("purchase")
}

async fn install(state: &AppState, decoder: impl Into<Option<&str>>) -> Result<(), CommandError> {
    let args = NewDigitalRollingStockArgs {
        owned_rolling_stock_id: VEHICLE.to_string(),
        dcc_address: 3,
        decoder_id: decoder.into().map(str::to_string),
    };
    new_digital_rolling_stock_inner(state, args)
        .await
        .map(|_| ())
}

async fn change(state: &AppState, decoder: impl Into<Option<&str>>) -> Result<(), CommandError> {
    update(state, decoder, 3).await
}

async fn update(
    state: &AppState,
    decoder: impl Into<Option<&str>>,
    dcc_address: impl Into<Option<u16>>,
) -> Result<(), CommandError> {
    let args = UpdateDigitalRollingStockArgs {
        id: VEHICLE.to_string(),
        decoder_id: decoder.into().map(str::to_string),
        dcc_address: dcc_address.into(),
    };
    update_digital_rolling_stock_inner(state, args).await
}

async fn remove(state: &AppState) {
    let args = RemoveDecoderArgs {
        id: VEHICLE.to_string(),
    };
    remove_decoder_inner(state, args).await.expect("remove");
}

/// `(product code, available, installed, total)` of every decoder in the inventory.
async fn stock(state: &AppState) -> Vec<(String, i64, i64, i64)> {
    get_decoder_inventory_inner(state)
        .await
        .expect("inventory")
        .into_iter()
        .map(|row| {
            (
                row.decoder.product_code,
                row.available,
                row.installed,
                row.total,
            )
        })
        .collect()
}

fn row(code: &str, available: i64, installed: i64, total: i64) -> (String, i64, i64, i64) {
    (code.to_string(), available, installed, total)
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_move_one_unit_on_install_and_removal(pool: SqlitePool) {
    let state = state(&pool).await;
    remove(&state).await;
    buy(&state, DECODER, 2).await;
    buy(&state, DECODER, 1).await;
    assert_eq!(stock(&state).await, [row("D-100", 3, 0, 3)]);

    install(&state, DECODER).await.expect("install");
    assert_eq!(stock(&state).await, [row("D-100", 2, 1, 3)]);
    let views = get_digital_rolling_stocks_inner(&state, Language::English)
        .await
        .expect("views");
    assert!(views[0].decoder_from_stock);

    remove(&state).await;
    assert_eq!(stock(&state).await, [row("D-100", 3, 0, 3)]);
    assert_eq!(
        get_decoder_purchases_inner(&state)
            .await
            .expect("purchases")
            .len(),
        2
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_keep_decoders_installed_without_a_purchase_out_of_stock(pool: SqlitePool) {
    let state = state(&pool).await;
    assert!(stock(&state).await.is_empty());

    buy(&state, DECODER, 1).await;
    change(&state, DECODER).await.expect("same decoder");
    assert_eq!(stock(&state).await, [row("D-100", 1, 0, 1)]);

    remove(&state).await;
    assert_eq!(stock(&state).await, [row("D-100", 1, 0, 1)]);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_refuse_decoders_that_do_not_fit_or_are_out_of_stock(pool: SqlitePool) {
    let state = state(&pool).await;
    remove(&state).await;

    let none_left = install(&state, DECODER).await;
    assert!(matches!(none_left, Err(CommandError::Conflict { .. })));

    buy(&state, OTHER_DECODER, 1).await;
    let wrong_socket = install(&state, OTHER_DECODER).await;
    assert!(matches!(wrong_socket, Err(CommandError::Conflict { .. })));
    assert_eq!(stock(&state).await, [row("D-200", 1, 0, 1)]);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_put_the_old_decoder_back_on_replacement(pool: SqlitePool) {
    let state = state(&pool).await;
    sqlx::query("UPDATE rolling_stocks SET dcc_interface = NULL")
        .execute(&pool)
        .await
        .expect("forget the socket");
    remove(&state).await;
    buy(&state, DECODER, 1).await;
    buy(&state, OTHER_DECODER, 1).await;

    install(&state, DECODER).await.expect("install");
    change(&state, OTHER_DECODER).await.expect("change");
    assert_eq!(
        stock(&state).await,
        [row("D-100", 1, 0, 1), row("D-200", 0, 1, 1)]
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_not_use_the_stock_for_factory_fitted_vehicles(pool: SqlitePool) {
    let state = state(&pool).await;
    sqlx::query("UPDATE rolling_stocks SET control = 'DCC_SOUND'")
        .execute(&pool)
        .await
        .expect("factory-fitted");
    remove(&state).await;

    install(&state, OTHER_DECODER).await.expect("install");
    assert!(stock(&state).await.is_empty());
    remove(&state).await;
    assert!(stock(&state).await.is_empty());
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_remove_the_decoder_with_a_sold_or_removed_model(pool: SqlitePool) {
    let state = state(&pool).await;
    remove(&state).await;
    buy(&state, DECODER, 3).await;
    install(&state, DECODER).await.expect("install");

    sqlx::query(
        "INSERT INTO purchase_infos (id, collection_item_id, purchase_type, purchase_date) \
         VALUES ('trn:purchase-info:test', 'trn:collection-item:test', 'SOLD', '2026-04-01')",
    )
    .execute(&pool)
    .await
    .expect("sell");
    assert_eq!(stock(&state).await, [row("D-100", 2, 0, 2)]);

    sqlx::query("DELETE FROM purchase_infos")
        .execute(&pool)
        .await
        .expect("undo the sale");
    sqlx::query("UPDATE collection_items SET removed_date = '2026-04-01'")
        .execute(&pool)
        .await
        .expect("remove");
    assert_eq!(stock(&state).await, [row("D-100", 2, 0, 2)]);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_keep_decoders_in_use_covered_by_purchases(pool: SqlitePool) {
    let state = state(&pool).await;
    remove(&state).await;
    let id = buy(&state, DECODER, 3).await;
    install(&state, DECODER).await.expect("install");

    let refused = [
        update_decoder_purchase_inner(&state, id.clone(), purchase(OTHER_DECODER, 3)).await,
        delete_decoder_purchase_inner(&state, id.clone()).await,
    ];
    for result in refused {
        assert!(matches!(result, Err(CommandError::Conflict { .. })));
    }

    update_decoder_purchase_inner(&state, id.clone(), purchase(DECODER, 1))
        .await
        .expect("one unit is enough");
    assert_eq!(stock(&state).await, [row("D-100", 0, 1, 1)]);

    remove(&state).await;
    delete_decoder_purchase_inner(&state, id.clone())
        .await
        .expect("no longer in use");
    assert!(stock(&state).await.is_empty());
    let missing = delete_decoder_purchase_inner(&state, id).await;
    assert!(matches!(missing, Err(CommandError::NotFound { .. })));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_show_what_was_paid_in_the_history(pool: SqlitePool) {
    let state = state(&pool).await;
    buy(&state, DECODER, 3).await;

    let purchases = get_decoder_purchases_inner(&state).await.expect("history");
    assert_eq!(purchases.len(), 1);
    assert_eq!(purchases[0].decoder.manufacturer, "ACME");
    assert_eq!(purchases[0].seller_name.as_deref(), Some("Shop"));
    assert_eq!(purchases[0].unit_price.amount, 2_500);
    assert_eq!(purchases[0].total.amount, 7_500);

    assert!(
        add_decoder_purchase_inner(&state, purchase(DECODER, 0))
            .await
            .is_err()
    );
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_refuse_a_purchase_in_the_future(pool: SqlitePool) {
    let state = state(&pool).await;
    let id = buy(&state, DECODER, 1).await;
    let future = DecoderPurchaseArgs {
        purchase_date: NaiveDate::from_ymd_opt(2099, 12, 31).expect("valid date"),
        ..purchase(DECODER, 5)
    };

    let added = add_decoder_purchase_inner(&state, future.clone()).await;
    let updated = update_decoder_purchase_inner(&state, id, future).await;

    assert!(matches!(added, Err(CommandError::ValidationError { .. })));
    assert!(matches!(updated, Err(CommandError::ValidationError { .. })));
    assert_eq!(stock(&state).await, [row("D-100", 1, 0, 1)]);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_change_decoder_and_address_together_or_not_at_all(pool: SqlitePool) {
    let state = state(&pool).await;
    sqlx::query("UPDATE rolling_stocks SET dcc_interface = NULL")
        .execute(&pool)
        .await
        .expect("forget the socket");
    let vehicle = async || {
        let view = get_digital_rolling_stocks_inner(&state, Language::English)
            .await
            .expect("views")
            .remove(0);
        (
            view.decoder.expect("a decoder").product_code,
            *view.dcc_address.expect("an address"),
        )
    };
    let before = vehicle().await;

    let refused = update(&state, OTHER_DECODER, 77).await;
    assert!(matches!(refused, Err(CommandError::Conflict { .. })));
    assert_eq!(vehicle().await, before);

    buy(&state, OTHER_DECODER, 1).await;
    update(&state, OTHER_DECODER, 77).await.expect("update");
    assert_eq!(vehicle().await, ("D-200".to_string(), 77));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_save_the_address_of_a_factory_fitted_vehicle_without_its_decoder(
    pool: SqlitePool,
) {
    let state = state(&pool).await;
    sqlx::query("UPDATE rolling_stocks SET control = 'DCC_SOUND'")
        .execute(&pool)
        .await
        .expect("factory-fitted");
    remove(&state).await;
    let vehicles = async || {
        get_digital_rolling_stocks_inner(&state, Language::English)
            .await
            .expect("views")
            .into_iter()
            .map(|view| {
                let decoder = view.decoder.map(|decoder| decoder.product_code);
                (decoder, *view.dcc_address.expect("an address"))
            })
            .collect::<Vec<_>>()
    };

    install(&state, None).await.expect("only the address");
    assert_eq!(vehicles().await, [(None, 3)]);
    let installable = get_installable_rolling_stocks_inner(&state, Language::English)
        .await
        .expect("installable");
    assert!(installable[0].has_decoder);

    update(&state, None, 77).await.expect("another address");
    assert_eq!(vehicles().await, [(None, 77)]);
    // Once the user finds out which one it is, and if it was wrong
    update(&state, DECODER, 77).await.expect("the decoder");
    assert_eq!(vehicles().await, [(Some("D-100".to_string()), 77)]);
    update(&state, None, 77).await.expect("unknown again");
    assert_eq!(vehicles().await, [(None, 77)]);
    assert!(stock(&state).await.is_empty());

    remove(&state).await;
    assert!(vehicles().await.is_empty());
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_set_change_and_clear_the_address_of_a_decoder(pool: SqlitePool) {
    let state = state(&pool).await;
    remove(&state).await;
    buy(&state, DECODER, 1).await;
    let vehicle = async || {
        let view = get_digital_rolling_stocks_inner(&state, Language::English)
            .await
            .expect("views")
            .remove(0);
        (
            view.decoder.expect("a decoder").product_code,
            view.dcc_address.map(|address| *address),
            view.decoder_from_stock,
        )
    };
    let with_address = |address| ("D-100".to_string(), address, true);

    install(&state, DECODER).await.expect("set");
    assert_eq!(vehicle().await, with_address(Some(3)));
    update(&state, DECODER, 77).await.expect("change");
    assert_eq!(vehicle().await, with_address(Some(77)));

    update(&state, DECODER, None).await.expect("clear");
    assert_eq!(vehicle().await, with_address(None));
    let stored: Option<i64> =
        sqlx::query_scalar("SELECT dcc_address FROM owned_rolling_stocks WHERE id = ?1")
            .bind(VEHICLE)
            .fetch_one(&pool)
            .await
            .expect("the vehicle");
    assert_eq!(stored, None);
    // The decoder is still in the vehicle
    assert_eq!(stock(&state).await, [row("D-100", 0, 1, 1)]);

    install(&state, DECODER).await.expect("set again");
    assert_eq!(vehicle().await, with_address(Some(3)));
    assert_eq!(stock(&state).await, [row("D-100", 0, 1, 1)]);

    update(&state, DECODER, None).await.expect("clear again");
    remove(&state).await;
    assert_eq!(stock(&state).await, [row("D-100", 1, 0, 1)]);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_ask_for_the_decoder_of_a_vehicle_that_came_without_one(pool: SqlitePool) {
    let state = state(&pool).await;
    let changed = change(&state, None).await;
    assert!(matches!(changed, Err(CommandError::ValidationError { .. })));

    remove(&state).await;
    let installed = install(&state, None).await;
    assert!(matches!(
        installed,
        Err(CommandError::ValidationError { .. })
    ));
}

fn new_decoder(manufacturer: &str, product_code: &str) -> NewDecoderArgs {
    NewDecoderArgs {
        manufacturer_id: manufacturer.try_into().expect("valid id"),
        product_code: product_code.to_string(),
        decoder_type: DecoderType::Sound,
        protocol: DigitalProtocol::Mfx,
        decoder_interface: DccInterface::Plux22,
    }
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_buy_and_install_a_decoder_that_the_user_added(pool: SqlitePool) {
    let state = state(&pool).await;
    remove(&state).await;

    let id = create_decoder_inner(&state, new_decoder("trn:manufacturer:acme", " MS 450 "))
        .await
        .expect("create");
    assert_eq!(id.as_ref(), "trn:decoder:acme:ms-450");
    let decoders = get_decoders_inner(&state).await.expect("decoders");
    let added = decoders.iter().find(|other| other.id == id).expect("added");
    assert_eq!(added.product_code, "MS 450");
    assert_eq!(added.decoder_type, DecoderType::Sound);
    assert_eq!(added.protocol, DigitalProtocol::Mfx);
    assert_eq!(added.decoder_interface, DccInterface::Plux22);

    buy(&state, id.as_ref(), 2).await;
    install(&state, id.as_ref()).await.expect("install");
    assert_eq!(stock(&state).await, [row("MS 450", 1, 1, 2)]);
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_refuse_a_decoder_that_is_already_there(pool: SqlitePool) {
    let state = state(&pool).await;
    // As after a merge, its id still has the other manufacturer
    sqlx::query(
        "INSERT INTO decoders (id, manufacturer_id, product_code, decoder_type, protocol, decoder_interface) \
         VALUES ('trn:decoder:old:x-1', 'trn:manufacturer:acme', 'X-1', 'PLAIN', 'DCC', 'WIRES')",
    )
    .execute(&pool)
    .await
    .expect("merged decoder");

    for code in ["D-100", "d 100", "x-1"] {
        let result = create_decoder_inner(&state, new_decoder("trn:manufacturer:acme", code)).await;
        assert!(
            matches!(
                result,
                Err(CommandError::Conflict {
                    reason: RefusalReason::DuplicateCode,
                    ..
                })
            ),
            "{code} gave {result:?}"
        );
    }
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_dcc_management.sql")
)]
async fn it_should_refuse_a_decoder_without_a_code_or_a_known_manufacturer(pool: SqlitePool) {
    let state = state(&pool).await;
    for (manufacturer, code) in [
        ("trn:manufacturer:acme", ""),
        ("trn:manufacturer:acme", " - "),
        ("trn:manufacturer:nobody", "MS 450"),
    ] {
        assert!(
            create_decoder_inner(&state, new_decoder(manufacturer, code))
                .await
                .is_err()
        );
    }
}
