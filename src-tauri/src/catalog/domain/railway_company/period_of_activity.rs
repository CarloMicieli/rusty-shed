use crate::catalog::domain::railway_company::RailwayStatus;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// It represents the period of activity for a railway company
#[derive(Debug, Eq, PartialEq, Clone, Serialize, Deserialize, Default, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PeriodOfActivity {
    /// the date when the railway started its operation
    pub operating_since: Option<NaiveDate>,
    /// the date when the railway ended its operation, if not active anymore
    pub operating_until: Option<NaiveDate>,
    /// the railway status
    pub status: RailwayStatus,
}

impl PeriodOfActivity {
    /// Creates a new railway period of activity
    pub fn new(
        operating_since: Option<NaiveDate>,
        operating_until: Option<NaiveDate>,
        status: RailwayStatus,
    ) -> Result<Self, PeriodOfActivityError> {
        PeriodOfActivity::validate_inputs(operating_since, operating_until, status)?;

        Ok(PeriodOfActivity {
            operating_since,
            operating_until,
            status,
        })
    }

    /// Creates a new active railway
    pub fn active_railway(operating_since: NaiveDate) -> Self {
        match PeriodOfActivity::new(Some(operating_since), None, RailwayStatus::Active) {
            Ok(period) => period,
            Err(_) => PeriodOfActivity {
                operating_since: Some(operating_since),
                operating_until: None,
                status: RailwayStatus::Active,
            },
        }
    }

    /// Creates a new inactive railway
    pub fn inactive_railway(operating_since: NaiveDate, operating_until: NaiveDate) -> Self {
        match PeriodOfActivity::new(
            Some(operating_since),
            Some(operating_until),
            RailwayStatus::Inactive,
        ) {
            Ok(period) => period,
            Err(_) => PeriodOfActivity {
                operating_since: Some(operating_since),
                operating_until: Some(operating_until),
                status: RailwayStatus::Inactive,
            },
        }
    }

    /// the moment since this railway has been active
    pub fn operating_since(&self) -> Option<&NaiveDate> {
        self.operating_since.as_ref()
    }

    /// the moment when the railway stopped to be active (if any)
    pub fn operating_until(&self) -> Option<&NaiveDate> {
        self.operating_until.as_ref()
    }

    /// the railway status
    pub fn status(&self) -> RailwayStatus {
        self.status
    }

    fn validate_inputs(
        operating_since: Option<NaiveDate>,
        operating_until: Option<NaiveDate>,
        status: RailwayStatus,
    ) -> Result<(), PeriodOfActivityError> {
        match (operating_since, operating_until) {
            (Some(since), Some(until)) => {
                if since < until {
                    Ok(())
                } else {
                    Err(PeriodOfActivityError::UntilDateBeforeSinceDate)
                }
            }
            (_, Some(_)) if status == RailwayStatus::Active => {
                Err(PeriodOfActivityError::UntilDateForActiveRailway)
            }
            _ => Ok(()),
        }
    }
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum PeriodOfActivityError {
    #[error("the operating since date must happen before the until date")]
    UntilDateBeforeSinceDate,
    #[error("active railways cannot have an operating until date")]
    UntilDateForActiveRailway,
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[test]
    fn it_should_create_new_active_periods_of_activity() {
        let start_date = NaiveDate::from_ymd_opt(1900, 12, 24).unwrap();
        let active = PeriodOfActivity::active_railway(start_date);
        assert_eq!(RailwayStatus::Active, active.status());
        assert_eq!(Some(&start_date), active.operating_since());
        assert_eq!(None, active.operating_until());
    }

    #[test]
    fn it_should_create_new_inactive_periods_of_activity() {
        let start_date = NaiveDate::from_ymd_opt(1900, 12, 24).unwrap();
        let end_date = NaiveDate::from_ymd_opt(2000, 12, 24).unwrap();
        let active = PeriodOfActivity::inactive_railway(start_date, end_date);
        assert_eq!(RailwayStatus::Inactive, active.status());
        assert_eq!(Some(&start_date), active.operating_since());
        assert_eq!(Some(&end_date), active.operating_until());
    }

    #[rstest]
    #[case(None, None, RailwayStatus::Active, Ok(PeriodOfActivity::default()))]
    #[case(
        Some(d1900_12_25()),
        None,
        RailwayStatus::Active,
        Ok(PeriodOfActivity::active_railway(d1900_12_25()))
    )]
    #[case(
        Some(d1900_12_24()),
        Some(d1900_12_25()),
        RailwayStatus::Inactive,
        Ok(PeriodOfActivity::inactive_railway(d1900_12_24(), d1900_12_25()))
    )]
    #[case(
        None,
        Some(d1900_12_25()),
        RailwayStatus::Active,
        Err(PeriodOfActivityError::UntilDateForActiveRailway)
    )]
    #[case(
        Some(d1900_12_25()),
        Some(d1900_12_24()),
        RailwayStatus::Inactive,
        Err(PeriodOfActivityError::UntilDateBeforeSinceDate)
    )]
    fn it_should_validate_the_inputs(
        #[case] since: Option<NaiveDate>,
        #[case] until: Option<NaiveDate>,
        #[case] railway_status: RailwayStatus,
        #[case] expected: Result<PeriodOfActivity, PeriodOfActivityError>,
    ) {
        let result = PeriodOfActivity::new(since, until, railway_status);
        assert_eq!(expected, result);
    }

    fn d1900_12_24() -> NaiveDate {
        NaiveDate::from_ymd_opt(1900, 12, 24).unwrap()
    }

    fn d1900_12_25() -> NaiveDate {
        NaiveDate::from_ymd_opt(1900, 12, 25).unwrap()
    }
}
