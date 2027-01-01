//! Exercises the scenery commands against a real database.

use super::command_args::*;
use super::command_handlers::*;
use super::query_handlers::*;
use crate::accessories::domain::scenery_kits::{
    SceneryCategory, SceneryId, SceneryInventoryId, SceneryPurchaseId, SceneryScale,
    SceneryTranslation,
};
use crate::catalog::domain::railway_model::DeliveryDate;
use crate::catalog::domain::scale::Scale;
use crate::core::domain::Language;
use crate::core::domain::currency::Currency;
use crate::core::domain::monetary_amount::MonetaryAmount;
use crate::core::infrastructure::error::CommandError;
use crate::state::AppState;
use pretty_assertions::assert_eq;
use pretty_assertions::assert_ne;
use sqlx::SqlitePool;

const FALLER: &str = "trn:manufacturer:faller";
const MAERKLIN: &str = "trn:manufacturer:maerklin";
const SHOP: &str = "trn:seller:shop";

async fn setup(pool: &SqlitePool) -> (AppState, SceneryInventoryId) {
    for sql in [
        "INSERT INTO manufacturers (id, name, status) VALUES \
         ('trn:manufacturer:faller', 'Faller', 'ACTIVE'), \
         ('trn:manufacturer:maerklin', 'Märklin', 'ACTIVE')",
        "INSERT INTO sellers (id, name, type) VALUES ('trn:seller:shop', 'Shop', 'SHOP')",
    ] {
        sqlx::query(sql).execute(pool).await.expect("seed");
    }
    let state = AppState::for_test(pool.clone());
    let args = NewSceneryInventoryArgs {
        name: "Village".to_string(),
        description: None,
    };
    let id = create_scenery_kit_inventory_inner(&state, args)
        .await
        .expect("create inventory");
    (state, id)
}

fn text(lang: Language, description: &str, details: Option<&str>) -> SceneryTranslation {
    SceneryTranslation {
        lang,
        description: description.to_string(),
        details: details.map(str::to_string),
    }
}

fn product(code: &str, translations: Vec<SceneryTranslation>) -> SceneryProductArgs {
    SceneryProductArgs {
        manufacturer_id: FALLER.try_into().unwrap(),
        product_code: code.to_string(),
        category: None,
        scale: SceneryScale::Scale(Scale::H0),
        length_mm: None,
        width_mm: None,
        height_mm: None,
        delivery_date: None,
        translations,
    }
}

async fn station(state: &AppState) -> SceneryId {
    let args = product("110100", vec![text(Language::English, "Station", None)]);
    create_scenery_kit_product_inner(state, args).await.unwrap()
}

fn purchase(
    inventory_id: &SceneryInventoryId,
    scenery_id: &SceneryId,
    quantity: i64,
) -> SceneryPurchaseArgs {
    SceneryPurchaseArgs {
        inventory_id: Some(inventory_id.clone()),
        new_inventory_name: None,
        scenery_id: scenery_id.clone(),
        quantity,
        price: MonetaryAmount::new(quantity * 1000, Currency::EUR),
        seller_id: None,
        purchase_date: "2025-01-10".parse().unwrap(),
    }
}

/// The stock of each product code.
async fn stock(state: &AppState, id: &SceneryInventoryId) -> Vec<(String, i64)> {
    get_scenery_kit_inventory_inner(state, id.clone(), Language::English)
        .await
        .unwrap()
        .items
        .into_iter()
        .map(|item| (item.product.product_code, item.quantity))
        .collect()
}

async fn search(state: &AppState, query: &str, lang: Language) -> Vec<String> {
    search_scenery_kit_products_inner(state, query.to_string(), lang)
        .await
        .unwrap_or_else(|e| panic!("{query}: {e}"))
        .iter()
        .map(|id| id.as_ref().rsplit(':').next().unwrap().to_string())
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_keep_every_attribute_of_a_product(pool: SqlitePool) {
    let (state, _) = setup(&pool).await;
    let paint = SceneryProductArgs {
        scale: SceneryScale::NEUTRAL,
        delivery_date: Some(DeliveryDate::parse("2024/05").unwrap()),
        height_mm: Some(80),
        ..product(
            "P1",
            vec![
                text(Language::English, "Paint", Some("Dries fast")),
                text(Language::German, "Farbe", None),
            ],
        )
    };
    let id = create_scenery_kit_product_inner(&state, paint)
        .await
        .unwrap();

    let stored = get_scenery_kit_product_inner(&state, id.clone())
        .await
        .unwrap();
    assert_eq!(stored.scale, SceneryScale::NEUTRAL);
    assert_eq!(stored.height_mm, Some(80));
    assert_eq!(stored.length_mm, None);
    assert_eq!(stored.translations.len(), 2);

    for date in ["2023", "2024/05", "2024/Q3"] {
        let changed = SceneryProductArgs {
            delivery_date: Some(DeliveryDate::parse(date).unwrap()),
            ..product("P2", vec![text(Language::Italian, "Vernice", None)])
        };
        update_scenery_kit_product_inner(&state, id.clone(), changed)
            .await
            .unwrap();
        let stored = get_scenery_kit_product_inner(&state, id.clone())
            .await
            .unwrap();
        assert_eq!(stored.delivery_date.unwrap().to_string(), date);
        assert_eq!(stored.id, id);
        assert_eq!(stored.product_code, "P2");
        assert_eq!(stored.scale, SceneryScale::Scale(Scale::H0));
        assert_eq!(stored.height_mm, None);
        assert_eq!(
            stored.translations,
            [text(Language::Italian, "Vernice", None)]
        );
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_change_and_remove_the_category_of_a_product(pool: SqlitePool) {
    let (state, inventory) = setup(&pool).await;
    let bus = |category| SceneryProductArgs {
        category,
        ..product("B1", vec![text(Language::English, "Bus", None)])
    };
    let id = create_scenery_kit_product_inner(&state, bus(Some(SceneryCategory::Buses)))
        .await
        .unwrap();
    add_scenery_kit_purchase_inner(&state, purchase(&inventory, &id, 1))
        .await
        .unwrap();

    let category = async || {
        let product = get_scenery_kit_product_inner(&state, id.clone())
            .await
            .unwrap();
        let view = get_scenery_kit_inventory_inner(&state, inventory.clone(), Language::English)
            .await
            .unwrap();
        assert_eq!(view.items[0].product.category, product.category);
        assert_eq!(view.purchases[0].product.category, product.category);
        product.category
    };
    assert_eq!(category().await, Some(SceneryCategory::Buses));

    for changed in [Some(SceneryCategory::Trucks), None] {
        update_scenery_kit_product_inner(&state, id.clone(), bus(changed))
            .await
            .unwrap();
        assert_eq!(category().await, changed);
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_reject_a_code_the_manufacturer_already_has(pool: SqlitePool) {
    let (state, _) = setup(&pool).await;
    let first = station(&state).await;
    let texts = || vec![text(Language::English, "House", None)];

    let same = create_scenery_kit_product_inner(&state, product("110100", texts())).await;
    assert!(matches!(same, Err(CommandError::Conflict { .. })));

    let other_brand = SceneryProductArgs {
        manufacturer_id: MAERKLIN.try_into().unwrap(),
        ..product("110100", texts())
    };
    create_scenery_kit_product_inner(&state, other_brand)
        .await
        .expect("codes are unique for each manufacturer only");

    // The first product gives up its code, but not its identifier
    update_scenery_kit_product_inner(&state, first.clone(), product("110101", texts()))
        .await
        .unwrap();
    let second = create_scenery_kit_product_inner(&state, product("110100", texts()))
        .await
        .unwrap();
    assert_ne!(first, second);
    let clash = update_scenery_kit_product_inner(&state, second, product("110101", texts())).await;
    assert!(matches!(clash, Err(CommandError::Conflict { .. })));
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_keep_the_stock_in_line_with_the_purchases(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    let kit = station(&state).await;
    let tree = create_scenery_kit_product_inner(
        &state,
        product("T1", vec![text(Language::English, "Tree", None)]),
    )
    .await
    .unwrap();

    let mut purchases: Vec<SceneryPurchaseId> = Vec::new();
    for quantity in [1, 2, 1] {
        let args = SceneryPurchaseArgs {
            seller_id: (quantity == 2).then(|| SHOP.try_into().unwrap()),
            ..purchase(&id, &kit, quantity)
        };
        purchases.push(add_scenery_kit_purchase_inner(&state, args).await.unwrap());
    }
    assert_eq!(stock(&state, &id).await, [("110100".to_string(), 4)]);
    let view = get_scenery_kit_inventory_inner(&state, id.clone(), Language::English)
        .await
        .unwrap();
    let history: Vec<_> = view
        .purchases
        .iter()
        .map(|p| (p.quantity, p.price.amount, p.seller_name.as_deref()))
        .collect();
    assert_eq!(
        history,
        [(1, 1000, None), (2, 2000, Some("Shop")), (1, 1000, None)]
    );
    let summary = &get_scenery_kit_inventories_inner(&state).await.unwrap()[0];
    assert_eq!((summary.total_items, summary.total_quantity), (1, 4));

    // More units, then fewer, then another product
    for (scenery_id, quantity, expected) in [
        (&kit, 5, vec![("110100".to_string(), 7)]),
        (&kit, 1, vec![("110100".to_string(), 3)]),
        (
            &tree,
            4,
            vec![("110100".to_string(), 2), ("T1".to_string(), 4)],
        ),
    ] {
        update_scenery_kit_purchase_inner(
            &state,
            purchases[1].clone(),
            purchase(&id, scenery_id, quantity),
        )
        .await
        .unwrap();
        assert_eq!(stock(&state, &id).await, expected);
    }

    // Some units were used up in the meantime: the stock stops at zero
    set_scenery_kit_item_quantity_inner(
        &state,
        SetSceneryItemQuantityArgs {
            inventory_id: id.clone(),
            scenery_id: tree.clone(),
            quantity: 1,
        },
    )
    .await
    .unwrap();
    delete_scenery_kit_purchase_inner(
        &state,
        DeleteSceneryPurchaseArgs {
            inventory_id: id.clone(),
            purchase_id: purchases[1].clone(),
        },
    )
    .await
    .unwrap();
    assert_eq!(stock(&state, &id).await, [("110100".to_string(), 2)]);
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_change_nothing_when_a_purchase_fails(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    let kit = station(&state).await;
    let bought = add_scenery_kit_purchase_inner(&state, purchase(&id, &kit, 2))
        .await
        .unwrap();

    let unknown: SceneryId = "trn:scenery:faller:unknown".try_into().unwrap();
    assert!(
        add_scenery_kit_purchase_inner(&state, purchase(&id, &unknown, 1))
            .await
            .is_err()
    );
    assert!(
        update_scenery_kit_purchase_inner(&state, bought, purchase(&id, &unknown, 1))
            .await
            .is_err()
    );
    let invalid = add_scenery_kit_purchase_inner(&state, purchase(&id, &kit, 0)).await;
    assert!(matches!(invalid, Err(CommandError::ValidationError { .. })));

    let view = get_scenery_kit_inventory_inner(&state, id.clone(), Language::English)
        .await
        .unwrap();
    assert_eq!(view.purchases.len(), 1);
    assert_eq!(stock(&state, &id).await, [("110100".to_string(), 2)]);
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_manage_inventories(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    let kit = station(&state).await;
    add_scenery_kit_purchase_inner(&state, purchase(&id, &kit, 1))
        .await
        .unwrap();
    rename_scenery_kit_inventory_inner(
        &state,
        RenameSceneryInventoryArgs {
            id: id.clone(),
            new_name: "Town".to_string(),
        },
    )
    .await
    .unwrap();
    assert_eq!(
        get_scenery_kit_inventories_inner(&state).await.unwrap()[0].name,
        "Town"
    );

    delete_scenery_kit_inventory_inner(&state, id.clone())
        .await
        .unwrap();
    assert!(
        get_scenery_kit_inventories_inner(&state)
            .await
            .unwrap()
            .is_empty()
    );
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM scenery_purchases")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    let again = delete_scenery_kit_inventory_inner(&state, id).await;
    assert!(matches!(again, Err(CommandError::NotFound { .. })));
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_show_texts_in_the_best_language(pool: SqlitePool) {
    let (state, _) = setup(&pool).await;
    create_scenery_kit_product_inner(
        &state,
        product(
            "A",
            vec![
                text(Language::English, "Station", Some("With lights")),
                text(Language::Italian, "Stazione", None),
            ],
        ),
    )
    .await
    .unwrap();
    create_scenery_kit_product_inner(
        &state,
        product("B", vec![text(Language::German, "Rathaus", None)]),
    )
    .await
    .unwrap();

    for (lang, station) in [
        (Language::Italian, "Stazione"),
        (Language::French, "Station"),
    ] {
        let views = get_scenery_kit_products_inner(&state, lang).await.unwrap();
        assert_eq!(views[0].description, station);
        assert_eq!(views[0].details.as_deref(), Some("With lights"));
        assert_eq!(views[1].description, "Rathaus");
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_search_what_the_user_sees(pool: SqlitePool) {
    let (state, _) = setup(&pool).await;
    let station = create_scenery_kit_product_inner(
        &state,
        product(
            "110-100",
            vec![
                text(
                    Language::English,
                    "Railway station",
                    Some("Weathered bricks"),
                ),
                text(Language::Italian, "Stazione ferroviaria", None),
            ],
        ),
    )
    .await
    .unwrap();
    let paint = SceneryProductArgs {
        manufacturer_id: MAERKLIN.try_into().unwrap(),
        ..product("50%", vec![text(Language::German, "Grüne Farbe", None)])
    };
    create_scenery_kit_product_inner(&state, paint)
        .await
        .unwrap();

    for (query, lang, expected) in [
        ("stat", Language::English, vec!["110-100"]),
        ("STATION railway", Language::English, vec!["110-100"]),
        ("stazione", Language::Italian, vec!["110-100"]),
        // English is what French and German users get to see
        ("station", Language::French, vec!["110-100"]),
        ("stazione", Language::French, vec![]),
        ("railway", Language::Italian, vec![]),
        // The details have no Italian text, so the English one is shown
        ("bricks", Language::Italian, vec!["110-100"]),
        // Each word may match somewhere else
        ("faller stazione 110", Language::Italian, vec!["110-100"]),
        ("faller farbe", Language::German, vec![]),
        ("marklin", Language::English, vec!["50"]),
        ("MÄRKLIN grune", Language::English, vec!["50"]),
        ("%", Language::English, vec!["50"]),
        ("_", Language::English, vec![]),
        ("\"", Language::English, vec![]),
        ("OR", Language::English, vec![]),
        ("details:bricks", Language::English, vec![]),
        ("", Language::English, vec!["110-100", "50"]),
    ] {
        assert_eq!(search(&state, query, lang).await, expected, "{query}");
    }

    // The index follows the translations
    let changed = product(
        "110-100",
        vec![
            text(Language::English, "Signal box", None),
            text(Language::French, "Poste d'aiguillage", None),
        ],
    );
    update_scenery_kit_product_inner(&state, station, changed)
        .await
        .unwrap();
    assert_eq!(
        search(&state, "aiguillage", Language::French).await,
        ["110-100"]
    );
    assert_eq!(
        search(&state, "signal", Language::Italian).await,
        ["110-100"]
    );
    for old in ["stazione", "bricks", "station"] {
        assert!(search(&state, old, Language::Italian).await.is_empty());
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_refuse_a_purchase_in_the_future(pool: SqlitePool) {
    let (state, inventory) = setup(&pool).await;
    let scenery = station(&state).await;
    let id = add_scenery_kit_purchase_inner(&state, purchase(&inventory, &scenery, 1))
        .await
        .unwrap();
    let future = || SceneryPurchaseArgs {
        purchase_date: "2099-12-31".parse().unwrap(),
        ..purchase(&inventory, &scenery, 5)
    };

    let added = add_scenery_kit_purchase_inner(&state, future()).await;
    let updated = update_scenery_kit_purchase_inner(&state, id, future()).await;

    assert!(matches!(added, Err(CommandError::ValidationError { .. })));
    assert!(matches!(updated, Err(CommandError::ValidationError { .. })));
    assert_eq!(stock(&state, &inventory).await, [("110100".to_string(), 1)]);
}

async fn inventory_names(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM scenery_inventories ORDER BY name")
        .fetch_all(pool)
        .await
        .expect("inventories")
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_create_the_first_inventory_only_when_something_is_saved(pool: SqlitePool) {
    let (state, first) = setup(&pool).await;
    delete_scenery_kit_inventory_inner(&state, first.clone())
        .await
        .unwrap();
    let kit = station(&state).await;
    let bought = |scenery_id: &SceneryId, name: Option<&str>| SceneryPurchaseArgs {
        inventory_id: None,
        new_inventory_name: name.map(str::to_string),
        ..purchase(&first, scenery_id, 2)
    };
    let counted = |quantity, name: &str| AddSceneryItemArgs {
        inventory_id: None,
        new_inventory_name: Some(name.to_string()),
        scenery_id: kit.clone(),
        quantity,
    };

    // Nothing is left behind by what could not be saved
    let unknown = SceneryId::try_from("trn:scenery:faller:unknown").unwrap();
    add_scenery_kit_purchase_inner(&state, bought(&unknown, Some("My scenery")))
        .await
        .expect_err("unknown product");
    add_scenery_kit_purchase_inner(&state, bought(&kit, None))
        .await
        .expect_err("no inventory and no name");
    add_scenery_kit_item_inner(&state, counted(0, "My scenery"))
        .await
        .expect_err("nothing to add");
    assert!(inventory_names(&pool).await.is_empty());

    add_scenery_kit_purchase_inner(&state, bought(&kit, Some("My scenery")))
        .await
        .unwrap();
    add_scenery_kit_item_inner(&state, counted(3, "Another name"))
        .await
        .unwrap();
    assert_eq!(inventory_names(&pool).await, ["My scenery"]);

    let inventories = get_scenery_kit_inventories_inner(&state).await.unwrap();
    assert_eq!(
        stock(&state, &inventories[0].id).await,
        [("110100".to_string(), 5)]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn it_should_add_stock_to_the_chosen_inventory_without_a_purchase(pool: SqlitePool) {
    let (state, id) = setup(&pool).await;
    let other = NewSceneryInventoryArgs {
        name: "Other".to_string(),
        description: None,
    };
    let other = create_scenery_kit_inventory_inner(&state, other)
        .await
        .unwrap();
    let kit = station(&state).await;
    for quantity in [2, 3] {
        let args = AddSceneryItemArgs {
            inventory_id: Some(id.clone()),
            new_inventory_name: None,
            scenery_id: kit.clone(),
            quantity,
        };
        add_scenery_kit_item_inner(&state, args).await.unwrap();
    }

    assert_eq!(stock(&state, &id).await, [("110100".to_string(), 5)]);
    assert!(stock(&state, &other).await.is_empty());
    let purchases: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM scenery_purchases")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(purchases, 0);
}
