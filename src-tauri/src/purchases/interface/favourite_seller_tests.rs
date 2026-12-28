//! Recording a purchase, in any of the ways there are, makes a frequent seller a favourite.

use super::command_handlers::record_purchase_inner;
use crate::accessories::interface::railway_tracks::command_handlers::{
    add_railway_track_purchase_inner, update_railway_track_purchase_inner,
};
use crate::accessories::interface::scenery_kits::command_handlers::{
    add_scenery_kit_purchase_inner, update_scenery_kit_purchase_inner,
};
use crate::collecting::interface::command_handlers::{
    add_collection_item_inner, add_railway_model_to_collection_inner, update_collection_item_inner,
};
use crate::dcc_management::interface::command_handlers::{
    add_decoder_purchase_inner, update_decoder_purchase_inner,
};
use crate::maintenance::interface::spare_parts_handlers::{
    add_spare_purchase_inner, update_spare_purchase_inner,
};
use crate::publications::interface::command_handlers::set_publication_purchase_inner;
use crate::sellers::domain::seller_id::SellerId;
use crate::sellers::interface::command_handlers::set_seller_favourite_inner;
use crate::state::AppState;
use crate::wishlists::interface::command_handlers::purchase_wishlist_item_inner;
use pretty_assertions::assert_eq;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sqlx::SqlitePool;

const SHOP: &str = "trn:seller:shop";
const OTHER: &str = "trn:seller:other";
const TRACKS: &str = "trn:track-inventory:00000000-0000-0000-0000-000000000001";
const TRACK: &str = "trn:track:acme:60100";
const SCENERY: &str = "trn:scenery:acme:110113";
const LAYOUT: &str = "trn:scenery-inventory:layout";
const DECODER: &str = "trn:decoder:acme:d-100";
const COUPLERS: &str = "trn:spare-product:couplers";
const BOOK: &str = "trn:publication:freight-cars";

/// Written as the frontend sends them
fn args<T: DeserializeOwned>(value: Value) -> T {
    serde_json::from_value(value).expect("the arguments should be read")
}

fn euros(amount: i64) -> Value {
    json!({ "amount": amount, "currency": "EUR" })
}

/// Records as many track purchases at once, from the given seller.
async fn record_tracks(state: &AppState, seller: Option<&str>, count: usize) {
    let track = json!({
        "type": "TRACK", "inventoryId": TRACKS, "trackId": TRACK, "quantity": 1,
        "price": euros(100),
    });
    record(state, seller, vec![track; count]).await;
}

async fn record(state: &AppState, seller: Option<&str>, items: Vec<Value>) {
    let purchase = json!({
        "sellerId": seller, "purchaseDate": "2025-06-01", "lang": "en", "items": items,
    });
    record_purchase_inner(state, args(purchase))
        .await
        .expect("the purchase should be recorded");
}

/// Two purchases of nine are from the shop: with another one it has 30% of them.
async fn prepare(pool: &SqlitePool) -> AppState {
    let state = AppState::for_test(pool.clone());
    sqlx::query("INSERT INTO sellers (id, name, type) VALUES (?, 'Other', 'SHOP')")
        .bind(OTHER)
        .execute(pool)
        .await
        .expect("seller");
    record_tracks(&state, Some(SHOP), 2).await;
    record_tracks(&state, None, 7).await;
    assert_eq!(favourite(pool).await, None);
    state
}

async fn favourite(pool: &SqlitePool) -> Option<bool> {
    favourite_of(pool, SHOP).await
}

async fn favourite_of(pool: &SqlitePool, seller: &str) -> Option<bool> {
    sqlx::query_scalar("SELECT is_favourite FROM sellers WHERE id = ?")
        .bind(seller)
        .fetch_one(pool)
        .await
        .expect("a seller")
}

fn model(seller: Option<&str>) -> Value {
    json!({
        "railwayModel": {
            "manufacturerId": "trn:manufacturer:acme", "productCode": "1",
            "description": { "en": "Model" }, "category": "LOCOMOTIVES", "scale": "H0",
            "epoch": "IV", "powerMethod": "DC", "rollingStocks": [], "details": {},
            "deliveryDate": null, "availabilityStatus": null,
        },
        "priceAmount": 9000, "priceCurrency": "EUR", "sellerId": seller,
        "addedDate": "2025-03-01", "purchaseDate": "2025-03-01",
        "purchaseCondition": null, "modelCondition": null, "boxCondition": null, "notes": null,
        "purchaseType": null, "depositAmount": null, "depositCurrency": null,
        "preorderTotalAmount": null, "preorderTotalCurrency": null, "expectedDate": null,
    })
}

fn track_purchase(seller: Option<&str>) -> Value {
    json!({
        "id": TRACKS, "trackId": TRACK, "quantity": 1, "unitPrice": euros(100),
        "sellerId": seller, "purchaseDate": "2025-06-01",
    })
}

fn scenery_purchase(seller: Option<&str>) -> Value {
    json!({
        "inventoryId": LAYOUT, "sceneryId": SCENERY, "quantity": 1, "price": euros(100),
        "sellerId": seller, "purchaseDate": "2025-06-01",
    })
}

fn decoder_purchase(seller: &str) -> Value {
    json!({
        "decoderId": DECODER, "quantity": 1, "unitPrice": euros(100), "sellerId": seller,
        "purchaseDate": "2025-06-01",
    })
}

fn spare_purchase(seller: &str) -> Value {
    json!({
        "sellerId": seller, "quantity": 1, "unitPrice": euros(100), "purchaseDate": "2025-06-01",
    })
}

/// The id of the only railway model.
async fn model_id(pool: &SqlitePool) -> String {
    sqlx::query_scalar("SELECT id FROM railway_models")
        .fetch_one(pool)
        .await
        .expect("a model")
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_count_every_product_of_a_mixed_purchase(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    record_tracks(&state, Some(SHOP), 9).await;
    assert_eq!(favourite(&pool).await, None);

    let items = vec![
        json!({ "type": "DECODER", "decoderId": DECODER, "quantity": 1, "unitPrice": euros(1) }),
        json!({ "type": "PUBLICATION", "publicationId": BOOK, "price": euros(1) }),
    ];
    record(&state, Some(SHOP), items).await;

    assert_eq!(favourite(&pool).await, Some(true));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_favour_a_seller_with_25_purchases_whatever_its_share(pool: SqlitePool) {
    let state = AppState::for_test(pool.clone());
    record_tracks(&state, None, 200).await;
    record_tracks(&state, Some(SHOP), 24).await;
    assert_eq!(favourite(&pool).await, None);

    record_tracks(&state, Some(SHOP), 1).await;

    assert_eq!(favourite(&pool).await, Some(true));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_never_add_a_removed_favourite_again(pool: SqlitePool) {
    let state = prepare(&pool).await;
    let id = SellerId(SHOP.to_string());
    record_tracks(&state, Some(SHOP), 1).await;
    assert_eq!(favourite(&pool).await, Some(true));

    set_seller_favourite_inner(&state, id.clone(), false)
        .await
        .expect("removed");
    record_tracks(&state, Some(SHOP), 30).await;
    assert_eq!(favourite(&pool).await, Some(false));

    set_seller_favourite_inner(&state, id, true)
        .await
        .expect("added");
    assert_eq!(favourite(&pool).await, Some(true));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures("../../../fixtures/test_purchases.sql")
)]
async fn it_should_keep_a_favourite_that_loses_its_share(pool: SqlitePool) {
    let state = prepare(&pool).await;
    record_tracks(&state, Some(SHOP), 1).await;

    record_tracks(&state, None, 50).await;
    record_tracks(&state, Some(SHOP), 1).await;

    assert_eq!(favourite(&pool).await, Some(true));
}

macro_rules! recording_test {
    ($name:ident, |$state:ident, $pool:ident| $record:block) => {
        #[sqlx::test(
            migrations = "./migrations",
            fixtures("../../../fixtures/test_purchases.sql")
        )]
        async fn $name($pool: SqlitePool) {
            let $state = prepare(&$pool).await;
            $record;
            assert_eq!(favourite(&$pool).await, Some(true));
            assert_eq!(favourite_of(&$pool, OTHER).await, None);
        }
    };
}

recording_test!(it_should_favour_when_a_track_is_bought, |state, pool| {
    add_railway_track_purchase_inner(&state, args(track_purchase(Some(SHOP))))
        .await
        .expect("a purchase");
});

recording_test!(
    it_should_favour_when_a_track_purchase_changes_seller,
    |state, pool| {
        let id = add_railway_track_purchase_inner(&state, args(track_purchase(None)))
            .await
            .expect("a purchase");
        assert_eq!(favourite(&pool).await, None);
        let update = json!({
            "inventoryId": TRACKS, "purchaseId": id, "trackId": TRACK, "quantity": 1,
            "price": euros(100), "sellerId": SHOP, "purchaseDate": "2025-06-01",
        });
        update_railway_track_purchase_inner(&state, args(update))
            .await
            .expect("an update");
    }
);

recording_test!(it_should_favour_when_scenery_is_bought, |state, pool| {
    add_scenery_kit_purchase_inner(&state, args(scenery_purchase(Some(SHOP))))
        .await
        .expect("a purchase");
});

recording_test!(
    it_should_favour_when_a_scenery_purchase_changes_seller,
    |state, pool| {
        let id = add_scenery_kit_purchase_inner(&state, args(scenery_purchase(None)))
            .await
            .expect("a purchase");
        assert_eq!(favourite(&pool).await, None);
        update_scenery_kit_purchase_inner(&state, id, args(scenery_purchase(Some(SHOP))))
            .await
            .expect("an update");
    }
);

recording_test!(it_should_favour_when_a_decoder_is_bought, |state, pool| {
    add_decoder_purchase_inner(&state, args(decoder_purchase(SHOP)))
        .await
        .expect("a purchase");
});

recording_test!(
    it_should_favour_when_a_decoder_purchase_changes_seller,
    |state, pool| {
        let id = add_decoder_purchase_inner(&state, args(decoder_purchase(OTHER)))
            .await
            .expect("a purchase");
        assert_eq!(favourite(&pool).await, None);
        update_decoder_purchase_inner(&state, id, args(decoder_purchase(SHOP)))
            .await
            .expect("an update");
    }
);

recording_test!(
    it_should_favour_when_a_spare_part_is_bought,
    |state, pool| {
        let purchase = json!({ "spareProductId": COUPLERS, "purchase": spare_purchase(SHOP) });
        add_spare_purchase_inner(&state, args(purchase))
            .await
            .expect("a purchase");
    }
);

recording_test!(
    it_should_favour_when_a_spare_part_purchase_changes_seller,
    |state, pool| {
        let purchase = json!({ "spareProductId": COUPLERS, "purchase": spare_purchase(OTHER) });
        let id = add_spare_purchase_inner(&state, args(purchase))
            .await
            .expect("a purchase");
        assert_eq!(favourite(&pool).await, None);
        let update = json!({
            "spareProductId": COUPLERS, "purchaseId": id, "purchase": spare_purchase(SHOP),
        });
        update_spare_purchase_inner(&state, args(update))
            .await
            .expect("an update");
    }
);

recording_test!(
    it_should_favour_when_the_purchase_of_a_publication_is_set,
    |state, pool| {
        sqlx::query("INSERT INTO user_publications (publication_id, status) VALUES (?, 'OWNED')")
            .bind(BOOK)
            .execute(&pool)
            .await
            .expect("an owned publication");
        let purchase = json!({
            "id": BOOK,
            "purchase": { "price": euros(100), "sellerId": SHOP, "purchaseDate": "2025-06-01" },
        });
        set_publication_purchase_inner(&state, args(purchase))
            .await
            .expect("a purchase");
    }
);

recording_test!(it_should_favour_when_a_new_model_is_added, |state, pool| {
    add_railway_model_to_collection_inner(&state, args(model(Some(SHOP))))
        .await
        .expect("a model");
});

recording_test!(
    it_should_favour_when_a_model_changes_seller,
    |state, pool| {
        add_railway_model_to_collection_inner(&state, args(model(None)))
            .await
            .expect("a model");
        assert_eq!(favourite(&pool).await, None);
        let id: String = sqlx::query_scalar("SELECT id FROM collection_items")
            .fetch_one(&pool)
            .await
            .expect("an item");
        let update = json!({
            "collectionItemId": id,
            "update": { "kind": "seller", "data": { "seller_id": SHOP } },
        });
        update_collection_item_inner(&state, args(update))
            .await
            .expect("an update");
    }
);

recording_test!(
    it_should_favour_when_a_known_model_is_added,
    |state, pool| {
        add_railway_model_to_collection_inner(&state, args(model(None)))
            .await
            .expect("a model");
        // Three of eleven, with the one above
        let item = json!({
            "railwayModelId": model_id(&pool).await, "priceAmount": 100, "priceCurrency": "EUR",
            "sellerId": SHOP, "addedDate": "2025-06-01", "purchaseDate": "2025-06-01",
            "purchaseCondition": null, "modelCondition": null, "boxCondition": null, "notes": null,
        });
        add_collection_item_inner(&state, args(item))
            .await
            .expect("an item");
    }
);

recording_test!(
    it_should_favour_when_a_wanted_model_is_bought,
    |state, pool| {
        add_railway_model_to_collection_inner(&state, args(model(None)))
            .await
            .expect("a model");
        for (sql, id) in [
            (
                "INSERT INTO wishlists (id, name) VALUES ('trn:wishlist:list', ?)",
                "List".to_string(),
            ),
            (
                "INSERT INTO wishlist_items (id, wishlist_id, railway_model_id, added_date) \
                 VALUES ('trn:wishlist-item:item', 'trn:wishlist:list', ?, '2025-01-01')",
                model_id(&pool).await,
            ),
        ] {
            sqlx::query(sql)
                .bind(id)
                .execute(&pool)
                .await
                .expect("a wanted model");
        }
        let purchase = json!({
            "wishlistId": "trn:wishlist:list", "wishlistItemId": "trn:wishlist-item:item",
            "priceAmount": 100, "priceCurrency": "EUR", "purchaseDate": "2025-06-01",
            "sellerId": SHOP, "purchaseCondition": null, "modelCondition": null,
            "boxCondition": null,
        });
        purchase_wishlist_item_inner(&state, args(purchase))
            .await
            .expect("a purchase");
    }
);
