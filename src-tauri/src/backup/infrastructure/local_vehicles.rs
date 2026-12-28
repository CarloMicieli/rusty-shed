//! Points what refers to the owned vehicles of an archive at the ones that are already here.
//!
//! A collection item recognised by its model and added date has another id here, and so have its
//! vehicles. They are not inserted again: the places in the formations, the DCC roster and the
//! maintenance cards must refer to the local ones, or tell the user why they can't.

use crate::backup::domain::{
    CollectionItemRecord, DataContainerDto, DigitalRollingStockRecord, ImportIssueReason,
    ImportRecordType, MaintenanceCardRecord,
};
use crate::backup::infrastructure::schema_mapper::schema_purchase_type_to_db;
use sqlx::SqliteConnection;
use std::collections::{HashMap, HashSet};

/// A record that is not imported because of the vehicle it belongs to, which is already here
/// or should be.
#[derive(Debug)]
pub struct SkippedRecord {
    pub record_type: ImportRecordType,
    pub id: String,
    /// The item of the vehicle, by the id it has here
    pub item_id: String,
    pub reason: ImportIssueReason,
    pub detail: Option<String>,
}

#[derive(Debug, Default)]
pub struct LocalVehicles {
    /// The records taken out of the archive
    pub skipped: Vec<SkippedRecord>,
    /// Ids in the archive of the vehicles without a counterpart in their item, which is here
    pub unmatched_ids: HashSet<String>,
}

/// A vehicle of the archive whose item is here under another id.
struct KnownVehicle {
    /// The local id of the item
    item_id: String,
    /// Its counterpart, unless the item here has none
    local_id: Option<String>,
}

/// Rewrites the references to the items and vehicles that are here under another id.
///
/// The models, the rolling stocks and the decoders must already have their local ids.
pub async fn use_local_vehicles(
    conn: &mut SqliteConnection,
    data: &mut DataContainerDto,
) -> Result<LocalVehicles, sqlx::Error> {
    let items = match_items(conn, &data.collection_items).await?;
    for item in &mut data.collection_items {
        if let Some(local_id) = items.get(&item.id) {
            item.id.clone_from(local_id);
        }
    }

    let mut skipped = Vec::new();
    let vehicles = match_vehicles(conn, data, &items, &mut skipped).await?;
    localize_roster(conn, data, &vehicles, &mut skipped).await?;
    localize_cards(conn, data, &items, &vehicles, &mut skipped).await?;
    for element in data
        .train_formations
        .iter_mut()
        .flat_map(|formation| &mut formation.elements)
    {
        if let Some(id) = &mut element.owned_rolling_stock_id
            && let Some(local_id) = vehicles.get(id).and_then(|known| known.local_id.as_ref())
        {
            id.clone_from(local_id);
        }
    }

    let unmatched_ids = vehicles
        .into_iter()
        .filter(|(_, known)| known.local_id.is_none())
        .map(|(id, _)| id)
        .collect();
    Ok(LocalVehicles {
        skipped,
        unmatched_ids,
    })
}

/// The local ids of the items of the archive that have another id here.
///
/// They are recognised by model and added date. Several copies of a model can be added on the
/// same day, so an item here stands for one item of the archive only, and the copies still at
/// home are told from those sold, removed or yet to arrive when there is a choice.
async fn match_items(
    conn: &mut SqliteConnection,
    items: &[CollectionItemRecord],
) -> Result<HashMap<String, String>, sqlx::Error> {
    let mut local: Vec<(String, String, String, bool)> = sqlx::query_as(
        "SELECT ci.id, ci.railway_model_id, ci.added_date, \
                ci.removed_date IS NULL AND NOT EXISTS ( \
                    SELECT 1 FROM purchase_infos pi WHERE pi.collection_item_id = ci.id \
                    AND pi.purchase_type IN ('PREORDER', 'SOLD')) \
         FROM collection_items ci ORDER BY ci.rowid",
    )
    .fetch_all(conn)
    .await?;
    let local_ids: HashSet<String> = local.iter().map(|(id, ..)| id.clone()).collect();
    let archive_ids: HashSet<&str> = items.iter().map(|item| item.id.as_str()).collect();
    local.retain(|(id, ..)| !archive_ids.contains(id.as_str()));

    let mut matched = HashMap::new();
    for same_state_only in [true, false] {
        for item in items {
            if local_ids.contains(&item.id) || matched.contains_key(&item.id) {
                continue;
            }
            let position = local.iter().position(|(_, model, date, at_home)| {
                *model == item.railway_model_id
                    && *date == item.added_date
                    && (!same_state_only || *at_home == is_at_home(item))
            });
            if let Some(position) = position {
                matched.insert(item.id.clone(), local.remove(position).0);
            }
        }
    }
    Ok(matched)
}

fn is_at_home(item: &CollectionItemRecord) -> bool {
    let is_bought = item.purchase.as_ref().is_none_or(|purchase| {
        !matches!(
            schema_purchase_type_to_db(&purchase.r#type),
            Ok("SOLD" | "PREORDER")
        )
    });
    item.removed_date.is_none() && is_bought
}

/// Pairs the vehicles of the items that are here with the local ones by rolling stock, each
/// used once. Those without a counterpart are taken out of the archive: the local item doesn't
/// change.
async fn match_vehicles(
    conn: &mut SqliteConnection,
    data: &mut DataContainerDto,
    items: &HashMap<String, String>,
    skipped: &mut Vec<SkippedRecord>,
) -> Result<HashMap<String, KnownVehicle>, sqlx::Error> {
    let mut free: HashMap<&str, Vec<(String, Option<String>)>> = HashMap::new();
    for item_id in items.values() {
        free.insert(item_id, local_vehicles(conn, item_id).await?);
    }

    let mut vehicles = HashMap::new();
    for mut owned in std::mem::take(&mut data.owned_rolling_stocks) {
        let Some(item_id) = items.get(&owned.collection_item_id) else {
            data.owned_rolling_stocks.push(owned);
            continue;
        };
        let local_id = free.get_mut(item_id.as_str()).and_then(|candidates| {
            let position = candidates
                .iter()
                .position(|(_, stock)| *stock == owned.rolling_stock_id)?;
            Some(candidates.remove(position).0)
        });
        let known = KnownVehicle {
            item_id: item_id.clone(),
            local_id: local_id.clone(),
        };
        vehicles.insert(owned.id.clone(), known);
        match local_id {
            Some(local_id) => {
                owned.id = local_id;
                owned.collection_item_id.clone_from(item_id);
                data.owned_rolling_stocks.push(owned);
            }
            None => skipped.push(SkippedRecord {
                record_type: ImportRecordType::OwnedRollingStocks,
                id: owned.id,
                item_id: item_id.clone(),
                reason: ImportIssueReason::UnmatchedVehicle,
                detail: None,
            }),
        }
    }
    Ok(vehicles)
}

/// The vehicles of an item, each with its rolling stock.
async fn local_vehicles(
    conn: &mut SqliteConnection,
    item_id: &str,
) -> Result<Vec<(String, Option<String>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, rolling_stock_id FROM owned_rolling_stocks \
         WHERE collection_item_id = ? ORDER BY rowid",
    )
    .bind(item_id)
    .fetch_all(conn)
    .await
}

/// The address and the decoder of a vehicle that is here never change: the user is told of the
/// entries that have others.
async fn localize_roster(
    conn: &mut SqliteConnection,
    data: &mut DataContainerDto,
    vehicles: &HashMap<String, KnownVehicle>,
    skipped: &mut Vec<SkippedRecord>,
) -> Result<(), sqlx::Error> {
    for mut entry in std::mem::take(&mut data.digital_rolling_stocks) {
        let Some(known) = vehicles.get(&entry.owned_rolling_stock_id) else {
            data.digital_rolling_stocks.push(entry);
            continue;
        };
        let reason = match &known.local_id {
            None => ImportIssueReason::UnmatchedVehicle,
            Some(local_id) if !has_same_setup(conn, local_id, &entry).await? => {
                ImportIssueReason::VehicleKept
            }
            Some(local_id) => {
                entry.owned_rolling_stock_id.clone_from(local_id);
                data.digital_rolling_stocks.push(entry);
                continue;
            }
        };
        skipped.push(SkippedRecord {
            record_type: ImportRecordType::DigitalRollingStocks,
            id: entry.id,
            item_id: known.item_id.clone(),
            reason,
            detail: Some(format!("DCC {}", entry.dcc_address)),
        });
    }
    Ok(())
}

async fn has_same_setup(
    conn: &mut SqliteConnection,
    vehicle_id: &str,
    entry: &DigitalRollingStockRecord,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT dcc_address IS ?2 AND installed_decoder_id IS ?3 \
         FROM owned_rolling_stocks WHERE id = ?1",
    )
    .bind(vehicle_id)
    .bind(entry.dcc_address)
    .bind(&entry.decoder_id)
    .fetch_one(conn)
    .await
}

/// A card goes to the vehicle that is here, unless that one has its own.
async fn localize_cards(
    conn: &mut SqliteConnection,
    data: &mut DataContainerDto,
    items: &HashMap<String, String>,
    vehicles: &HashMap<String, KnownVehicle>,
    skipped: &mut Vec<SkippedRecord>,
) -> Result<(), sqlx::Error> {
    for mut card in std::mem::take(&mut data.maintenance_cards) {
        let mut is_matched = true;
        if let Some(item_id) = items.get(&card.collection_item_id) {
            let local_id = match &card.owned_rolling_stock_id {
                Some(id) => vehicles.get(id).and_then(|known| known.local_id.clone()),
                // An older archive tells only the item, which is enough when it has one vehicle
                None => match local_vehicles(conn, item_id).await?.as_slice() {
                    [(id, _)] => Some(id.clone()),
                    _ => None,
                },
            };
            is_matched = local_id.is_some();
            card.owned_rolling_stock_id = local_id;
            card.collection_item_id.clone_from(item_id);
        }
        let reason = if !is_matched {
            ImportIssueReason::UnmatchedVehicle
        } else if has_another_card(conn, &card).await? {
            ImportIssueReason::VehicleKept
        } else {
            data.maintenance_cards.push(card);
            continue;
        };
        skipped.push(SkippedRecord {
            record_type: ImportRecordType::MaintenanceCards,
            id: card.id,
            item_id: card.collection_item_id,
            reason,
            detail: card.last_maintenance_date,
        });
    }
    Ok(())
}

/// Whether the vehicle of a card that is not here yet already has one: it has one at most.
async fn has_another_card(
    conn: &mut SqliteConnection,
    card: &MaintenanceCardRecord,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM maintenance_cards WHERE owned_rolling_stock_id = ?2) \
         AND NOT EXISTS (SELECT 1 FROM maintenance_cards WHERE id = ?1)",
    )
    .bind(&card.id)
    .bind(&card.owned_rolling_stock_id)
    .fetch_one(conn)
    .await
}
