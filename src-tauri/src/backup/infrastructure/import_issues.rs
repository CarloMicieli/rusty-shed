//! Collects the records an import had to leave out, so that none disappears silently.

use crate::backup::domain::{
    BackupError, DataContainerDto, ImportIssue, ImportIssueReason, ImportRecordType,
};
use sqlx::error::ErrorKind;
use std::collections::{HashMap, HashSet};

/// The records left out so far, with the names to tell them by.
#[derive(Debug, Default)]
pub struct IssueLog {
    issues: Vec<ImportIssue>,
    manufacturers: HashMap<String, String>,
    models: HashMap<String, String>,
    items: HashMap<String, String>,
    owned: HashMap<String, String>,
    known_elsewhere: HashSet<String>,
}

impl IssueLog {
    /// `known_items` are the items of the archive that are here under another id.
    pub fn new(
        data: &DataContainerDto,
        manufacturers: HashMap<String, String>,
        known_items: &HashSet<String>,
    ) -> Self {
        let mut log = Self {
            manufacturers,
            known_elsewhere: known_items.clone(),
            ..Self::default()
        };
        for model in &data.railway_models {
            let name = log.product(&model.manufacturer_id, &model.product_code);
            log.models.insert(model.id.clone(), name);
        }
        for item in &data.collection_items {
            let name = format!(
                "{} ({})",
                log.model(&item.railway_model_id),
                item.added_date
            );
            log.items.insert(item.id.clone(), name);
        }
        for owned in &data.owned_rolling_stocks {
            let name = log.item(&owned.collection_item_id);
            log.owned.insert(owned.id.clone(), name);
            if known_items.contains(&owned.collection_item_id) {
                log.known_elsewhere.insert(owned.id.clone());
            }
        }
        log
    }

    pub fn into_issues(self) -> Vec<ImportIssue> {
        self.issues
    }

    pub fn product(&self, manufacturer_id: &str, product_code: &str) -> String {
        format!(
            "{} {product_code}",
            name(&self.manufacturers, manufacturer_id)
        )
    }

    pub fn model(&self, id: &str) -> String {
        name(&self.models, id)
    }

    pub fn item(&self, id: &str) -> String {
        name(&self.items, id)
    }

    pub fn owned(&self, id: &str) -> String {
        name(&self.owned, id)
    }

    /// Whether an item, or one of its rolling stocks, is here under another id: what refers
    /// to it was already here too, and leaving it out loses nothing.
    pub fn is_known_elsewhere(&self, id: &str) -> bool {
        self.known_elsewhere.contains(id)
    }

    /// Reports a record that refers to one that is not here.
    pub fn missing(&mut self, record_type: ImportRecordType, record: &str, reference: &str) {
        let detail = Some(reference.to_string());
        self.add(
            record_type,
            record,
            ImportIssueReason::MissingReference,
            detail,
        );
    }

    pub fn add(
        &mut self,
        record_type: ImportRecordType,
        record: &str,
        reason: ImportIssueReason,
        detail: Option<String>,
    ) {
        tracing::warn!("Import issue on {record_type:?} '{record}': {reason:?} {detail:?}");
        self.issues.push(ImportIssue {
            record_type,
            record: record.to_string(),
            reason,
            detail,
        });
    }

    /// Tells whether a row was saved.
    ///
    /// A row the database refuses for its content becomes an issue and the import goes on:
    /// SQLite undoes only that statement. Any other failure stops the import.
    pub fn saved<T>(
        &mut self,
        record_type: ImportRecordType,
        record: &str,
        result: Result<T, sqlx::Error>,
    ) -> Result<bool, BackupError> {
        let error = match result {
            Ok(_) => return Ok(true),
            Err(error) => error,
        };
        match refusal(&error) {
            Some((reason, detail)) => {
                self.add(record_type, record, reason, detail);
                Ok(false)
            }
            None => Err(BackupError::DatabaseError(error.to_string())),
        }
    }

    /// The value, unless it is one the application does not know.
    pub fn known<T>(
        &mut self,
        record_type: ImportRecordType,
        record: &str,
        result: Result<T, BackupError>,
    ) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                let detail = Some(error.to_string());
                self.add(record_type, record, ImportIssueReason::InvalidValue, detail);
                None
            }
        }
    }

    /// How many records of a type were left out.
    pub fn left_out(&self, record_type: ImportRecordType) -> u32 {
        self.issues
            .iter()
            .filter(|issue| {
                issue.record_type == record_type
                    && !matches!(
                        issue.reason,
                        ImportIssueReason::LinkRemoved | ImportIssueReason::RepeatedVehicle
                    )
            })
            .count() as u32
    }
}

fn name(names: &HashMap<String, String>, id: &str) -> String {
    names.get(id).map_or(id, String::as_str).to_string()
}

/// Why SQLite refused a row, or `None` when the failure is not about its content.
fn refusal(error: &sqlx::Error) -> Option<(ImportIssueReason, Option<String>)> {
    /// The primary result code of every constraint violation
    const SQLITE_CONSTRAINT: i32 = 19;

    let error = error.as_database_error()?;
    let code: i32 = error.code()?.parse().ok()?;
    if code & 0xff != SQLITE_CONSTRAINT {
        return None;
    }
    let reason = match error.kind() {
        ErrorKind::UniqueViolation => ImportIssueReason::AlreadyExists,
        ErrorKind::ForeignKeyViolation => ImportIssueReason::MissingReference,
        ErrorKind::NotNullViolation => ImportIssueReason::MissingValue,
        ErrorKind::CheckViolation => ImportIssueReason::InvalidValue,
        _ => ImportIssueReason::Rejected,
    };
    // "CHECK constraint failed: scale IN (...)": what follows tells the column
    let detail = error
        .message()
        .split_once("constraint failed: ")
        .map(|(_, detail)| detail.trim().to_string());
    Some((reason, detail))
}
