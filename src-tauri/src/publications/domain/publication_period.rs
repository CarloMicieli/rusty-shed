use crate::core::domain::domain_error::DomainError;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The years a publication can have come out in.
pub(super) const PUBLICATION_YEARS: RangeInclusive<i32> = 1800..=9999;

/// The period an issue of a magazine covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PublicationPeriod {
    Month {
        year: i32,
        month: u8,
    },
    /// Two or more months of the same year; both ends are included.
    MonthRange {
        year: i32,
        start: u8,
        end: u8,
    },
    Quarter {
        year: i32,
        quarter: u8,
    },
    Year {
        year: i32,
    },
}

impl PublicationPeriod {
    /// Rebuilds a period from its kind and the months it covers.
    pub fn from_parts(kind: &str, year: i32, start: u8, end: u8) -> Result<Self, DomainError> {
        let period = match kind {
            "MONTH" => Self::Month { year, month: start },
            "MONTH_RANGE" => Self::MonthRange { year, start, end },
            "QUARTER" => Self::Quarter {
                year,
                quarter: start.div_ceil(3),
            },
            "YEAR" => Self::Year { year },
            _ => {
                return Err(DomainError::validation_general(format!(
                    "Unknown publication period '{kind}'"
                )));
            }
        };
        period.validated()
    }

    pub fn validated(self) -> Result<Self, DomainError> {
        let months = 1..=12;
        let valid = PUBLICATION_YEARS.contains(&self.year())
            && match self {
                Self::Month { month, .. } => months.contains(&month),
                Self::MonthRange { start, end, .. } => {
                    months.contains(&start) && months.contains(&end) && start < end
                }
                Self::Quarter { quarter, .. } => (1..=4).contains(&quarter),
                Self::Year { .. } => true,
            };
        if valid {
            Ok(self)
        } else {
            Err(DomainError::validation_general(
                "The publication period is not valid",
            ))
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Month { .. } => "MONTH",
            Self::MonthRange { .. } => "MONTH_RANGE",
            Self::Quarter { .. } => "QUARTER",
            Self::Year { .. } => "YEAR",
        }
    }

    pub fn year(&self) -> i32 {
        match *self {
            Self::Month { year, .. }
            | Self::MonthRange { year, .. }
            | Self::Quarter { year, .. }
            | Self::Year { year } => year,
        }
    }

    /// The first and the last month covered.
    pub fn months(&self) -> (u8, u8) {
        match *self {
            Self::Month { month, .. } => (month, month),
            Self::MonthRange { start, end, .. } => (start, end),
            Self::Quarter { quarter, .. } => (quarter * 3 - 2, quarter * 3),
            Self::Year { .. } => (1, 12),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PublicationPeriod::*;
    use super::*;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case(Month { year: 2025, month: 1 }, (1, 1))]
    #[case(MonthRange { year: 2025, start: 7, end: 8 }, (7, 8))]
    #[case(Quarter { year: 2025, quarter: 1 }, (1, 3))]
    #[case(Quarter { year: 2025, quarter: 4 }, (10, 12))]
    #[case(Year { year: 2025 }, (1, 12))]
    fn it_should_be_rebuilt_from_its_months(
        #[case] period: PublicationPeriod,
        #[case] months: (u8, u8),
    ) {
        assert_eq!(period.months(), months);
        let rebuilt =
            PublicationPeriod::from_parts(period.kind(), period.year(), months.0, months.1);
        assert_eq!(rebuilt.unwrap(), period);
    }

    #[rstest]
    #[case(Month { year: 2025, month: 0 })]
    #[case(Month { year: 2025, month: 13 })]
    #[case(Month { year: 25, month: 1 })]
    #[case(MonthRange { year: 2025, start: 8, end: 7 })]
    #[case(MonthRange { year: 2025, start: 7, end: 7 })]
    #[case(MonthRange { year: 2025, start: 12, end: 13 })]
    #[case(Quarter { year: 2025, quarter: 0 })]
    #[case(Quarter { year: 2025, quarter: 5 })]
    fn it_should_reject_impossible_periods(#[case] period: PublicationPeriod) {
        assert!(period.validated().is_err());
    }

    #[test]
    fn it_should_reject_unknown_kinds() {
        assert!(PublicationPeriod::from_parts("WEEK", 2025, 1, 1).is_err());
    }
}
