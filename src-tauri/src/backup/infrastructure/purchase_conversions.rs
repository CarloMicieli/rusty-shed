//! Moves the values of the purchases in the currency of the user between the database and the
//! archive, whatever the kind of the purchase.

use crate::backup::domain::{BackupError, DataContainerDto, MoneyRecord, PurchaseConversionRecord};
use crate::core::domain::domain_error::DomainError;
use crate::core::domain::{Currency, MonetaryAmount};
use crate::purchases::domain::{PriceConversion, PurchaseKind, PurchaseValuesRepository};
use crate::purchases::infrastructure::SqlitePurchaseValuesRepository;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::SqliteConnection;
use std::collections::{HashMap, HashSet};

/// A purchase by the id it has in the archive: for the models, that of the collection item.
type PurchaseKey = (PurchaseKind, String);

/// The purchases that are already here.
pub async fn known_purchases(
    connection: &mut SqliteConnection,
) -> Result<HashSet<PurchaseKey>, sqlx::Error> {
    let keys: Vec<PurchaseKey> = sqlx::query_as(
        "SELECT kind, COALESCE(collection_item_id, purchase_id) FROM purchase_values",
    )
    .fetch_all(connection)
    .await?;
    Ok(keys.into_iter().collect())
}

/// Adds the conversions to the purchases of the archive.
pub async fn export_conversions(
    data: &mut Value,
    connection: &mut SqliteConnection,
) -> Result<(), sqlx::Error> {
    let rows: Vec<(PurchaseKind, String, i64, String, String, String, String)> = sqlx::query_as(
        "SELECT kind, COALESCE(collection_item_id, purchase_id), collection_value, \
                collection_currency, exchange_rate, exchange_rate_date, exchange_rate_provider \
         FROM purchase_values WHERE exchange_rate IS NOT NULL",
    )
    .fetch_all(connection)
    .await?;
    let conversions: HashMap<PurchaseKey, Value> = rows
        .into_iter()
        .map(|(kind, id, amount, currency, rate, rate_date, provider)| {
            let conversion = json!({
                "value": { "amount": amount, "currency": currency },
                "rate": rate,
                "rateDate": rate_date,
                "provider": provider,
            });
            ((kind, id), conversion)
        })
        .collect();

    // The purchase of these is inside the record, which gives it its id
    for (section, kind) in [
        ("collectionItems", PurchaseKind::RailwayModel),
        ("publications", PurchaseKind::Publication),
    ] {
        for record in records(data.get_mut(section)) {
            let id = record["id"].as_str().unwrap_or_default().to_string();
            if let Some(purchase) = record.get_mut("purchase").filter(|p| p.is_object()) {
                attach(purchase, kind, id, &conversions);
            }
        }
    }
    for (section, kind) in [
        ("trackInventories", PurchaseKind::Track),
        ("sceneryInventories", PurchaseKind::Scenery),
        ("spareProducts", PurchaseKind::SparePart),
    ] {
        for owner in records(data.get_mut(section)) {
            for purchase in records(owner.get_mut("purchases")) {
                let id = purchase["id"].as_str().unwrap_or_default().to_string();
                attach(purchase, kind, id, &conversions);
            }
        }
    }
    for purchase in records(data.get_mut("decoderPurchases")) {
        let id = purchase["id"].as_str().unwrap_or_default().to_string();
        attach(purchase, PurchaseKind::Decoder, id, &conversions);
    }
    Ok(())
}

fn records(section: Option<&mut Value>) -> impl Iterator<Item = &mut Value> {
    section.and_then(Value::as_array_mut).into_iter().flatten()
}

fn attach(
    purchase: &mut Value,
    kind: PurchaseKind,
    id: String,
    conversions: &HashMap<PurchaseKey, Value>,
) {
    if let Some(conversion) = conversions.get(&(kind, id)) {
        purchase["conversion"] = conversion.clone();
    }
}

/// Saves the conversions of the purchases that the import has added.
///
/// One that cannot be read is left out: the settings can convert the purchase again.
pub async fn import_conversions(
    connection: &mut SqliteConnection,
    data: &DataContainerDto,
    known: &HashSet<PurchaseKey>,
) -> Result<(), BackupError> {
    let mut repo = SqlitePurchaseValuesRepository::new(connection);
    for (kind, id, record) in archived(data) {
        if known.contains(&(kind, id.to_string())) {
            continue;
        }
        match conversion(record) {
            Ok(conversion) => repo
                .set_conversion(kind, id, Some(&conversion))
                .await
                .map_err(|e| BackupError::DatabaseError(e.to_string()))?,
            Err(error) => tracing::warn!(%error, id, "the conversion is not valid"),
        }
    }
    Ok(())
}

fn archived(
    data: &DataContainerDto,
) -> impl Iterator<Item = (PurchaseKind, &str, &PurchaseConversionRecord)> {
    let models = data.collection_items.iter().filter_map(|item| {
        let conversion = item.purchase.as_ref()?.conversion.as_ref()?;
        Some((PurchaseKind::RailwayModel, item.id.as_str(), conversion))
    });
    let publications = data.publications.iter().filter_map(|publication| {
        let conversion = publication.purchase.as_ref()?.conversion.as_ref()?;
        Some((
            PurchaseKind::Publication,
            publication.id.as_str(),
            conversion,
        ))
    });
    let tracks = data
        .track_inventories
        .iter()
        .flat_map(|inventory| &inventory.purchases)
        .filter_map(|p| Some((PurchaseKind::Track, p.id.as_str(), p.conversion.as_ref()?)));
    let sceneries = data
        .scenery_inventories
        .iter()
        .flat_map(|inventory| &inventory.purchases)
        .filter_map(|p| Some((PurchaseKind::Scenery, p.id.as_str(), p.conversion.as_ref()?)));
    let spare_parts = data
        .spare_products
        .iter()
        .flat_map(|product| &product.purchases)
        .filter_map(|p| {
            Some((
                PurchaseKind::SparePart,
                p.id.as_str(),
                p.conversion.as_ref()?,
            ))
        });
    let decoders = data
        .decoder_purchases
        .iter()
        .filter_map(|p| Some((PurchaseKind::Decoder, p.id.as_str(), p.conversion.as_ref()?)));
    models
        .chain(publications)
        .chain(tracks)
        .chain(sceneries)
        .chain(spare_parts)
        .chain(decoders)
}

fn conversion(record: &PurchaseConversionRecord) -> Result<PriceConversion, DomainError> {
    let invalid = |reason: String| DomainError::validation_general(reason);
    let MoneyRecord { amount, currency } = &record.value;
    let amount = i64::try_from(*amount).map_err(|e| invalid(e.to_string()))?;
    let currency = Currency::from_code(currency).map_err(|e| invalid(e.to_string()))?;
    let rate = Decimal::from_str_exact(&record.rate).map_err(|e| invalid(e.to_string()))?;
    if amount <= 0 || rate <= Decimal::ZERO {
        return Err(invalid("It must be positive".to_string()));
    }
    Ok(PriceConversion {
        amount: MonetaryAmount::new(amount, currency),
        rate,
        date: record
            .rate_date
            .parse()
            .map_err(|_| invalid("Not a date".to_string()))?,
        provider: record.provider.clone(),
    })
}
