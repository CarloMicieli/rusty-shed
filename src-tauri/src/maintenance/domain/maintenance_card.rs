use crate::collecting::domain::OwnedRollingStockId;
use crate::core::domain::identifiers::Identifier;
use crate::core::domain::metadata::Metadata;
use crate::maintenance::domain::MaintenanceCardId;
use crate::maintenance::domain::maintenance_card_event::MaintenanceCardEvent;
use crate::maintenance::domain::maintenance_event::MaintenanceEvent;
use crate::maintenance::domain::maintenance_type::MaintenanceType;
use chrono::NaiveDate;
use uuid::Uuid;

/// Represents the primary maintenance record for a specific piece of rolling stock.
///
/// The `MaintenanceCard` acts as an **Aggregate Root** in the domain. It ensures
/// consistency by encapsulating the history of maintenance events and providing
/// methods to update the state of the equipment safely.
///
/// # Invariants
/// * Maintenance events are recorded chronologically.
#[derive(Debug, Clone)]
pub struct MaintenanceCard {
    /// Unique identifier for the maintenance card.
    pub id: MaintenanceCardId,

    /// The owned rolling stock this maintenance card is associated with.
    pub owned_rolling_stock_id: OwnedRollingStockId,

    /// The date the last maintenance was performed, if any.
    pub last_maintenance_date: Option<NaiveDate>,

    /// The scheduled next maintenance date, if any.
    pub next_maintenance_date: Option<NaiveDate>,

    /// Pending domain events produced by operations on this aggregate.
    pub pending_events: Vec<MaintenanceCardEvent>,

    /// Historical events that have been persisted for this maintenance card.
    pub events: Vec<MaintenanceEvent>,

    /// Resource metadata (versioning + timestamps).
    pub metadata: Metadata,
}

impl MaintenanceCard {
    /// Construct a minimal `MaintenanceCard` when only the UUID is known.
    pub fn from_id(id: Uuid) -> Self {
        MaintenanceCard {
            id: MaintenanceCardId::from_uuid(&id),
            owned_rolling_stock_id: OwnedRollingStockId::from(id),
            last_maintenance_date: None,
            next_maintenance_date: None,
            pending_events: Vec::new(),
            events: Vec::new(),
            metadata: Metadata::default(),
        }
    }

    /// Construct a new `MaintenanceCard` for an owned rolling stock.
    /// Emits a `Created` domain event in `pending_events` so repositories can persist the creation.
    pub fn create(id: MaintenanceCardId, owned: OwnedRollingStockId) -> Self {
        let u = {
            // extract uuid from maintenance card id TRN
            let s = id.to_string();
            let uuid_str = s
                .trim_start_matches(MaintenanceCardId::PREFIX)
                .trim_start_matches(':');
            uuid::Uuid::parse_str(uuid_str).unwrap_or_default()
        };

        let mut card = MaintenanceCard {
            id,
            owned_rolling_stock_id: owned,
            last_maintenance_date: None,
            next_maintenance_date: None,
            pending_events: Vec::new(),
            events: Vec::new(),
            metadata: Metadata::default(),
        };

        // emit Created event with today's date
        let created_evt = MaintenanceCardEvent::Created {
            id: Uuid::new_v4(),
            maintenance_card_id: u,
            created_at: chrono::Local::now().date_naive(),
        };

        card.pending_events.push(created_evt);

        card
    }

    /// Record a maintenance activity: update state and emit an event.
    ///
    /// A service performed on or after the scheduled date fulfils it, so that date is cleared.
    /// A later scheduled date still stands.
    ///
    /// # Arguments
    /// - `id`: Unique identifier for the maintenance event.
    /// - `date_performed`: Date when the maintenance was performed.
    /// - `maintenance_type`: Optional type/category of maintenance performed.
    /// - `notes`: Optional notes or comments about the maintenance.
    pub fn record_maintenance(
        &mut self,
        id: Uuid,
        date_performed: NaiveDate,
        maintenance_type: Option<MaintenanceType>,
        notes: Option<String>,
    ) {
        // Services can be logged out of order: an older one must not replace a newer date
        self.last_maintenance_date = self.last_maintenance_date.max(Some(date_performed));
        self.next_maintenance_date = self
            .next_maintenance_date
            .filter(|scheduled| *scheduled > date_performed);

        let evt = MaintenanceCardEvent::MaintenanceRecorded {
            id,
            maintenance_card_id: {
                let s = self.id.to_string();
                let uuid_str = s
                    .trim_start_matches(MaintenanceCardId::PREFIX)
                    .trim_start_matches(':');
                Uuid::parse_str(uuid_str).unwrap_or_default()
            },
            date_performed,
            maintenance_type,
            notes,
        };

        self.pending_events.push(evt);
    }

    /// Update the scheduled next maintenance date for this card.
    pub fn schedule_next_maintenance(&mut self, next_maintenance_date: NaiveDate) {
        self.next_maintenance_date = Some(next_maintenance_date);
    }

    /// Take pending events and clear the list.
    pub fn take_events(&mut self) -> Vec<MaintenanceCardEvent> {
        std::mem::take(&mut self.pending_events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    fn date(value: &str) -> NaiveDate {
        value.parse().expect("valid date")
    }

    #[rstest]
    #[case::overdue("2026-01-10", None)]
    #[case::on_the_day("2026-01-01", None)]
    #[case::before_the_date("2025-06-01", Some("2026-01-01"))]
    fn it_should_clear_only_the_date_a_service_fulfils(
        #[case] performed: &str,
        #[case] expected: Option<&str>,
    ) {
        let mut card = MaintenanceCard::from_id(Uuid::new_v4());
        card.schedule_next_maintenance(date("2026-01-01"));

        card.record_maintenance(Uuid::new_v4(), date(performed), None, None);

        assert_eq!(card.next_maintenance_date, expected.map(date));
    }

    #[test]
    fn it_should_keep_the_latest_date_when_recording_an_older_service() {
        let mut card = MaintenanceCard::from_id(Uuid::new_v4());

        card.record_maintenance(Uuid::new_v4(), date("2026-01-01"), None, None);
        card.record_maintenance(Uuid::new_v4(), date("2025-01-01"), None, None);
        assert_eq!(card.last_maintenance_date, Some(date("2026-01-01")));

        card.record_maintenance(Uuid::new_v4(), date("2026-02-01"), None, None);
        assert_eq!(card.last_maintenance_date, Some(date("2026-02-01")));
    }
}
