use crate::core::domain::domain_error::DomainError;
use crate::maintenance::domain::MaintenanceCard;
use crate::maintenance::domain::MaintenanceEventId;
use crate::maintenance::domain::MaintenanceType;

/// What was done in a service, whatever card it goes on.
pub struct ServiceInput {
    pub date_performed: chrono::NaiveDate,
    pub maintenance_type: Option<MaintenanceType>,
    pub notes: Option<String>,
    pub next_maintenance_date: Option<chrono::NaiveDate>,
}

/// Records a service on a card, which is still to be saved.
pub(super) fn record_service(
    card: &mut MaintenanceCard,
    event_id: &MaintenanceEventId,
    service: ServiceInput,
) -> Result<(), DomainError> {
    let id = event_id
        .as_uuid()
        .ok_or_else(|| DomainError::validation("invalid maintenance event id"))?;
    card.record_maintenance(
        id,
        service.date_performed,
        service.maintenance_type,
        service.notes,
    );
    if let Some(next_maintenance_date) = service.next_maintenance_date {
        card.schedule_next_maintenance(next_maintenance_date);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maintenance::domain::maintenance_card_event::MaintenanceCardEvent;
    use chrono::NaiveDate;
    use pretty_assertions::assert_eq;
    use uuid::Uuid;

    #[test]
    fn it_should_record_the_service_and_the_next_one() {
        let event_uuid = Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap();
        let next_date = NaiveDate::from_ymd_opt(2025, 7, 1);
        let mut card = MaintenanceCard::from_id(Uuid::new_v4());

        record_service(
            &mut card,
            &MaintenanceEventId::from_uuid(&event_uuid),
            ServiceInput {
                date_performed: NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
                maintenance_type: None,
                notes: None,
                next_maintenance_date: next_date,
            },
        )
        .expect("the service should be recorded");

        // With an id of its own: the nil one would be refused the second time
        assert!(matches!(
            card.pending_events.first(),
            Some(MaintenanceCardEvent::MaintenanceRecorded { id, .. }) if *id == event_uuid
        ));
        assert_eq!(card.next_maintenance_date, next_date);
    }
}
