//! Points the records of an archive at the ids in use in this installation.
//!
//! Manufacturers, railway companies and formation categories are unique by name, prototypes and
//! liveries by company and code, and railway
//! models are recognised by manufacturer, product code and content: a record already present
//! may have another id here. Such a record is not inserted, so whatever refers to it must
//! refer to the local one instead. The same goes for a model repeated within the archive, and for
//! the collection items and their vehicles, which have their own module.

use crate::backup::domain::{DataContainerDto, ImportWarning, RailwayModelRecord};
use crate::backup::infrastructure::local_vehicles::{LocalVehicles, use_local_vehicles};
use sqlx::SqliteConnection;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Local ids by the id in the archive, only for the records that have another id here.
type RenamedIds = HashMap<String, String>;

/// The content of an archive, with every reference valid in this installation.
#[derive(Debug)]
pub struct LocalizedData {
    pub data: DataContainerDto,
    /// Local ids of the railway models that have another id in the archive
    pub renamed_model_ids: HashSet<String>,
    /// Ids in the archive of the models that repeat one before them, no longer in `data`
    pub repeated_model_ids: Vec<String>,
    /// Models repeated in the archive, or sharing a product code
    pub warnings: Vec<ImportWarning>,
    /// Names of the manufacturers of the archive, by the id in use here
    pub manufacturer_names: HashMap<String, String>,
    /// What is left out because of the vehicles that are already here
    pub vehicles: LocalVehicles,
}

/// The manufacturer and product code of a model.
type ProductCode = (String, String);

/// What tells the rolling stocks of a model apart: prototype and road number.
type StockKey = (String, Option<String>);

/// The models to tell the user about.
#[derive(Default)]
struct ModelWarnings {
    repeated: BTreeSet<String>,
    shared: BTreeMap<ProductCode, BTreeSet<String>>,
}

impl ModelWarnings {
    fn repeated(&mut self, names: &HashMap<String, String>, model: &RailwayModelRecord) {
        let code = (model.manufacturer_id.clone(), model.product_code.clone());
        self.repeated
            .insert(format!("{}: {}", code_label(names, &code), describe(model)));
    }

    fn shared(&mut self, code: &ProductCode, model: &RailwayModelRecord, other: String) {
        let descriptions = self.shared.entry(code.clone()).or_default();
        descriptions.insert(describe(model));
        descriptions.insert(other);
    }

    fn into_warnings(self, names: &HashMap<String, String>) -> Vec<ImportWarning> {
        let repeated = self
            .repeated
            .iter()
            .map(|model| ImportWarning::repeated_model(model));
        let shared = self.shared.iter().map(|(code, descriptions)| {
            let descriptions = descriptions.iter().cloned().collect::<Vec<_>>().join(" / ");
            let models = format!("{}: {descriptions}", code_label(names, code));
            ImportWarning::shared_product_code(&models)
        });
        repeated.chain(shared).collect()
    }
}

fn code_label(names: &HashMap<String, String>, (manufacturer, code): &ProductCode) -> String {
    format!("{} {code}", names.get(manufacturer).unwrap_or(manufacturer))
}

fn describe(model: &RailwayModelRecord) -> String {
    model.description.any().unwrap_or(&model.id).to_string()
}

fn manufacturer_names(data: &DataContainerDto, renamed: &RenamedIds) -> HashMap<String, String> {
    data.manufacturers
        .iter()
        .map(|manufacturer| {
            let id = renamed.get(&manufacturer.id).unwrap_or(&manufacturer.id);
            (id.clone(), manufacturer.name.clone())
        })
        .collect()
}

fn stock_keys(model: &RailwayModelRecord) -> Vec<StockKey> {
    model
        .rolling_stocks
        .iter()
        .map(|stock| (stock.prototype_id.clone(), stock.road_number.clone()))
        .collect()
}

/// Whether a model is the same product as another one with its manufacturer and product code.
///
/// A mistyped code gives two different products the same one, and taking them for one would
/// lose a model: the category and the rolling stocks must match too. A model without rolling
/// stocks says nothing about them.
fn is_same_product(model: &RailwayModelRecord, category: &str, stocks: &[StockKey]) -> bool {
    let mut mine = stock_keys(model);
    let mut others = stocks.to_vec();
    mine.sort();
    others.sort();
    model.category == category && (mine.is_empty() || others.is_empty() || mine == others)
}

/// Points the rolling stocks of a repeated model at those of the model that stays.
fn pair_rolling_stocks(
    repeated: &RailwayModelRecord,
    kept: &RailwayModelRecord,
    renamed: &mut RenamedIds,
) {
    let mut available: Vec<_> = stock_keys(kept)
        .into_iter()
        .zip(&kept.rolling_stocks)
        .collect();
    for (key, stock) in stock_keys(repeated).iter().zip(&repeated.rolling_stocks) {
        if let Some(position) = available.iter().position(|(other, _)| other == key) {
            let (_, other) = available.remove(position);
            if let Some(id) = &stock.id {
                note_renamed(renamed, id, other.id.clone());
            }
        }
    }
}

/// What is here for the manufacturer and product code of a model of the archive.
enum LocalModel {
    /// The same model, with this id
    Present(String),
    /// Only different products, one of them with this description
    OtherProduct(String),
    Missing,
}

async fn find_local_model(
    conn: &mut SqliteConnection,
    model: &RailwayModelRecord,
) -> Result<LocalModel, sqlx::Error> {
    let candidates: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT m.id, m.category, COALESCE((SELECT t.description \
             FROM railway_model_translations t \
             WHERE t.railway_model_id = m.id AND TRIM(COALESCE(t.description, '')) <> '' \
             ORDER BY t.language_code LIMIT 1), m.id) \
         FROM railway_models m \
         WHERE m.id = ?1 OR (m.manufacturer_id = ?2 AND m.product_code = ?3) \
         ORDER BY m.id = ?1 DESC, m.rowid",
    )
    .bind(&model.id)
    .bind(&model.manufacturer_id)
    .bind(&model.product_code)
    .fetch_all(&mut *conn)
    .await?;

    let mut other = LocalModel::Missing;
    for (id, category, description) in candidates {
        if id == model.id {
            return Ok(LocalModel::Present(id));
        }
        let stocks: Vec<StockKey> = sqlx::query_as(
            "SELECT prototype_id, road_number FROM rolling_stocks WHERE railway_model_id = ?",
        )
        .bind(&id)
        .fetch_all(&mut *conn)
        .await?;
        if is_same_product(model, &category, &stocks) {
            return Ok(LocalModel::Present(id));
        }
        other = LocalModel::OtherProduct(description);
    }
    Ok(other)
}

/// Rewrites the references to records that are present here under another id.
///
/// Must run before anything is inserted. The manufacturers, railway companies, prototypes,
/// liveries and formation categories of the archive keep their own ids: they are recognised
/// as duplicates by their content.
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

    let mut prototypes = RenamedIds::new();
    for prototype in &mut data.prototypes {
        rename(&mut prototype.railway_company_id, &companies);
        let local_id = find_local_id(
            conn,
            "SELECT id FROM prototypes WHERE id = ?1 \
             OR (railway_company_id = ?2 AND series_code = ?3 AND specification_type = ?4 \
                 AND COALESCE(variant_code, '') = ?5) \
             ORDER BY id = ?1 DESC LIMIT 1",
            &[
                &prototype.id,
                &prototype.railway_company_id,
                &prototype.series_code,
                &prototype.specification_type,
                prototype.variant_code.as_deref().unwrap_or_default(),
            ],
        )
        .await?;
        note_renamed(&mut prototypes, &prototype.id, local_id);
    }

    let mut liveries = RenamedIds::new();
    for livery in &mut data.liveries {
        rename(&mut livery.railway_company_id, &companies);
        let local_id = find_local_id(
            conn,
            "SELECT id FROM liveries WHERE id = ?1 OR (railway_company_id = ?2 AND code = ?3) \
             ORDER BY id = ?1 DESC LIMIT 1",
            &[&livery.id, &livery.railway_company_id, &livery.code],
        )
        .await?;
        note_renamed(&mut liveries, &livery.id, local_id);
    }

    let names = manufacturer_names(&data, &manufacturers);
    let mut models = RenamedIds::new();
    let mut rolling_stocks = RenamedIds::new();
    let mut repeated_model_ids = Vec::new();
    let mut warnings = ModelWarnings::default();
    let mut kept: Vec<RailwayModelRecord> = Vec::with_capacity(data.railway_models.len());
    let mut kept_by_code: HashMap<ProductCode, Vec<usize>> = HashMap::new();
    for mut model in std::mem::take(&mut data.railway_models) {
        rename(&mut model.manufacturer_id, &manufacturers);
        for rolling_stock in &mut model.rolling_stocks {
            rename(&mut rolling_stock.prototype_id, &prototypes);
            rename_optional(&mut rolling_stock.livery_id, &liveries);
        }
        let code = (model.manufacturer_id.clone(), model.product_code.clone());
        let same_code = kept_by_code.entry(code.clone()).or_default();

        if let Some(index) = same_code.iter().copied().find(|&index| {
            is_same_product(&model, &kept[index].category, &stock_keys(&kept[index]))
        }) {
            let first = &kept[index];
            warnings.repeated(&names, first);
            note_renamed(&mut models, &model.id, Some(first.id.clone()));
            pair_rolling_stocks(&model, first, &mut rolling_stocks);
            repeated_model_ids.push(model.id);
            continue;
        }

        let archive_id = model.id.clone();
        match find_local_model(conn, &model).await? {
            LocalModel::Present(local_id) => {
                note_renamed(&mut models, &archive_id, Some(local_id));
                rename(&mut model.id, &models);
                match_rolling_stocks(conn, &mut model, &mut rolling_stocks).await?;
            }
            LocalModel::OtherProduct(description) => {
                warnings.shared(&code, &model, description);
            }
            LocalModel::Missing => {}
        }
        for &index in same_code.iter() {
            warnings.shared(&code, &model, describe(&kept[index]));
        }
        same_code.push(kept.len());
        kept.push(model);
    }
    data.railway_models = kept;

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

    // So are spare products
    for product in &mut data.spare_products {
        rename(&mut product.manufacturer_id, &manufacturers);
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
    for purchase in &mut data.decoder_purchases {
        rename(&mut purchase.decoder_id, &decoders);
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
        rename_optional(&mut element.livery_id, &liveries);
    }

    let vehicles = use_local_vehicles(conn, &mut data).await?;

    Ok(LocalizedData {
        data,
        renamed_model_ids: models.into_values().collect(),
        repeated_model_ids,
        warnings: warnings.into_warnings(&names),
        manufacturer_names: names,
        vehicles,
    })
}

/// Pairs the rolling stocks of a model already present with the local ones, each used once,
/// so that they are not inserted a second time.
///
/// The model may have the same id here, as it comes from the product code, and still have
/// rolling stocks with other ids.
async fn match_rolling_stocks(
    conn: &mut SqliteConnection,
    model: &mut RailwayModelRecord,
    renamed: &mut RenamedIds,
) -> Result<(), sqlx::Error> {
    let mut local: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, prototype_id, road_number FROM rolling_stocks \
         WHERE railway_model_id = ? ORDER BY rowid",
    )
    .bind(&model.id)
    .fetch_all(conn)
    .await?;

    let local_ids: HashSet<String> = local.iter().map(|(id, ..)| id.clone()).collect();
    let is_known = |id: &Option<String>| id.as_ref().is_some_and(|id| local_ids.contains(id));
    local.retain(|(id, ..)| {
        let mut archived = model.rolling_stocks.iter();
        !archived.any(|stock| stock.id.as_ref() == Some(id))
    });

    for rolling_stock in &mut model.rolling_stocks {
        if is_known(&rolling_stock.id) {
            continue;
        }
        let position = local.iter().position(|(_, prototype, road)| {
            *prototype == rolling_stock.prototype_id && *road == rolling_stock.road_number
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
