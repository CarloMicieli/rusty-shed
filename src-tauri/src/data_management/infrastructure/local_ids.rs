//! Points the records of an archive at the ids in use in this installation.
//!
//! Manufacturers, railway companies and formation categories are unique by name, and railway models are recognised
//! by manufacturer and product code: a record already present may have another id here. Such
//! a record is not inserted, so whatever refers to it must refer to the local one instead.

use crate::data_management::domain::{DataContainerDto, RailwayModelRecord};
use sqlx::SqliteConnection;
use std::collections::{HashMap, HashSet};

/// Local ids by the id in the archive, only for the records that have another id here.
type RenamedIds = HashMap<String, String>;

/// The content of an archive, with every reference valid in this installation.
#[derive(Debug)]
pub struct LocalizedData {
    pub data: DataContainerDto,
    /// Local ids of the railway models that have another id in the archive
    pub renamed_model_ids: HashSet<String>,
}

/// Rewrites the references to records that are present here under another id.
///
/// Must run before anything is inserted. The manufacturers, railway companies,
/// prototypes and formation categories of the archive keep their own ids: they are recognised as duplicates by their content.
pub async fn use_local_ids(
    conn: &mut SqliteConnection,
    data: &DataContainerDto,
) -> Result<LocalizedData, sqlx::Error> {
    let mut data = data.clone();

    let mut manufacturers = RenamedIds::new();
    for manufacturer in &data.manufacturers {
        let local_id = find_local_id(
            conn,
            "SELECT id FROM manufacturers WHERE id = ?1 OR LOWER(name) = LOWER(?2) \
             ORDER BY id = ?1 DESC LIMIT 1",
            &[&manufacturer.id, &manufacturer.name],
        )
        .await?;
        note_renamed(&mut manufacturers, &manufacturer.id, local_id);
    }

    let mut companies = RenamedIds::new();
    for company in &data.railway_companies {
        let local_id = find_local_id(
            conn,
            "SELECT id FROM railway_companies WHERE id = ?1 OR LOWER(name) = LOWER(?2) \
             ORDER BY id = ?1 DESC LIMIT 1",
            &[&company.id, &company.name],
        )
        .await?;
        note_renamed(&mut companies, &company.id, local_id);
    }

    let mut models = RenamedIds::new();
    let mut rolling_stocks = RenamedIds::new();
    for model in &mut data.railway_models {
        rename(&mut model.manufacturer_id, &manufacturers);
        for rolling_stock in &mut model.rolling_stocks {
            rename(&mut rolling_stock.railway_company_id, &companies);
        }
        let local_id = find_local_id(
            conn,
            "SELECT id FROM railway_models \
             WHERE id = ?1 OR (manufacturer_id = ?2 AND product_code = ?3) \
             ORDER BY id = ?1 DESC LIMIT 1",
            &[&model.id, &model.manufacturer_id, &model.product_code],
        )
        .await?;
        note_renamed(&mut models, &model.id, local_id);
        if models.contains_key(&model.id) {
            rename(&mut model.id, &models);
            match_rolling_stocks(conn, model, &mut rolling_stocks).await?;
        }
    }

    let mut tracks = RenamedIds::new();
    for product in &mut data.track_products {
        if rename(&mut product.manufacturer_id, &manufacturers) {
            let local_id = find_local_id(
                conn,
                "SELECT track_id FROM track_products \
                 WHERE track_id = ?1 OR (manufacturer_id = ?2 AND product_code = ?3) \
                 ORDER BY track_id = ?1 DESC LIMIT 1",
                &[
                    &product.track_id,
                    &product.manufacturer_id,
                    &product.product_code,
                ],
            )
            .await?;
            note_renamed(&mut tracks, &product.track_id, local_id);
            rename(&mut product.track_id, &tracks);
        }
    }

    let mut decoders = RenamedIds::new();
    for decoder in &mut data.decoders {
        if rename(&mut decoder.manufacturer_id, &manufacturers) {
            let local_id = find_local_id(
                conn,
                "SELECT id FROM decoders \
                 WHERE id = ?1 OR (manufacturer_id = ?2 AND product_code = ?3) \
                 ORDER BY id = ?1 DESC LIMIT 1",
                &[&decoder.id, &decoder.manufacturer_id, &decoder.product_code],
            )
            .await?;
            note_renamed(&mut decoders, &decoder.id, local_id);
            rename(&mut decoder.id, &decoders);
        }
    }

    // Scenery products are matched to the local ones when their inventories are saved
    for product in &mut data.scenery_products {
        rename(&mut product.manufacturer_id, &manufacturers);
    }

    let mut prototypes = RenamedIds::new();
    for prototype in &mut data.prototypes {
        rename(&mut prototype.railway_company_id, &companies);
        let local_id = find_local_id(
            conn,
            "SELECT id FROM prototypes WHERE id = ?1 \
             OR (railway_company_id = ?2 AND series_code = ?3 AND specification_type = ?4) \
             ORDER BY id = ?1 DESC LIMIT 1",
            &[
                &prototype.id,
                &prototype.railway_company_id,
                &prototype.series_code,
                &prototype.specification_type,
            ],
        )
        .await?;
        note_renamed(&mut prototypes, &prototype.id, local_id);
    }

    let mut categories = RenamedIds::new();
    for category in &data.formation_categories {
        let local_id = find_local_id(
            conn,
            "SELECT id FROM formation_categories WHERE id = ?1 OR name = ?2 \
             ORDER BY id = ?1 DESC LIMIT 1",
            &[&category.id, &category.name],
        )
        .await?;
        note_renamed(&mut categories, &category.id, local_id);
    }

    for formation in &mut data.train_formations {
        rename_optional(&mut formation.category_id, &categories);
    }
    for item in &mut data.collection_items {
        rename(&mut item.railway_model_id, &models);
    }
    for item in data.wishlists.iter_mut().flat_map(|w| &mut w.items) {
        rename(&mut item.railway_model_id, &models);
    }
    for owned in &mut data.owned_rolling_stocks {
        rename_optional(&mut owned.rolling_stock_id, &rolling_stocks);
        rename_optional(&mut owned.installed_decoder_id, &decoders);
    }
    for item in &mut data.digital_rolling_stocks {
        rename_optional(&mut item.decoder_id, &decoders);
    }
    for inventory in &mut data.track_inventories {
        for item in &mut inventory.items {
            rename(&mut item.track_id, &tracks);
        }
        for purchase in &mut inventory.purchases {
            rename(&mut purchase.track_id, &tracks);
        }
    }
    for element in data
        .train_formations
        .iter_mut()
        .flat_map(|f| &mut f.elements)
    {
        rename(&mut element.prototype_id, &prototypes);
    }

    Ok(LocalizedData {
        data,
        renamed_model_ids: models.into_values().collect(),
    })
}

/// Pairs the rolling stocks of a model already present with the local ones, each used once,
/// so that they are not inserted a second time.
async fn match_rolling_stocks(
    conn: &mut SqliteConnection,
    model: &mut RailwayModelRecord,
    renamed: &mut RenamedIds,
) -> Result<(), sqlx::Error> {
    let mut local: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, railway_company_id, series_code, road_number FROM rolling_stocks \
         WHERE railway_model_id = ? ORDER BY rowid",
    )
    .bind(&model.id)
    .fetch_all(conn)
    .await?;

    for rolling_stock in &mut model.rolling_stocks {
        let position = local.iter().position(|(_, company, series, road)| {
            *company == rolling_stock.railway_company_id
                && *series == rolling_stock.series_code
                && *road == rolling_stock.road_number
        });
        if let Some(position) = position {
            let (local_id, ..) = local.remove(position);
            if let Some(archive_id) = rolling_stock.id.replace(local_id.clone()) {
                note_renamed(renamed, &archive_id, Some(local_id));
            }
        }
    }
    Ok(())
}

async fn find_local_id(
    conn: &mut SqliteConnection,
    query: &'static str,
    values: &[&str],
) -> Result<Option<String>, sqlx::Error> {
    let mut query = sqlx::query_scalar(query);
    for value in values {
        query = query.bind(value.to_string());
    }
    query.fetch_optional(conn).await
}

fn note_renamed(renamed: &mut RenamedIds, archive_id: &str, local_id: Option<String>) {
    if let Some(local_id) = local_id.filter(|id| id != archive_id) {
        renamed.insert(archive_id.to_string(), local_id);
    }
}

/// Replaces an id with the local one; tells whether it was another.
fn rename(id: &mut String, renamed: &RenamedIds) -> bool {
    match renamed.get(id) {
        Some(local_id) => {
            id.clone_from(local_id);
            true
        }
        None => false,
    }
}

fn rename_optional(id: &mut Option<String>, renamed: &RenamedIds) {
    if let Some(id) = id {
        rename(id, renamed);
    }
}
