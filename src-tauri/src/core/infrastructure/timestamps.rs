//! Reading of the timestamps stored in the database.

use chrono::{DateTime, NaiveDateTime, ParseError, Utc};

/// Reads a timestamp in either format found in the database: RFC 3339, as the application writes
/// it, or the one of `CURRENT_TIMESTAMP`, which SQLite fills in when a row comes without it.
pub fn parse_db_timestamp(value: &str) -> Result<DateTime<Utc>, ParseError> {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
        .map(|timestamp| timestamp.and_utc())
        .or_else(|_| DateTime::parse_from_rfc3339(value).map(|timestamp| timestamp.to_utc()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use pretty_assertions::assert_eq;

    #[test]
    fn it_should_read_both_timestamp_formats() {
        let expected = Utc.with_ymd_and_hms(2026, 12, 25, 14, 38, 37).unwrap();

        for value in [
            "2026-12-25 14:38:37",
            "2026-12-25T14:38:37Z",
            "2026-12-25T15:38:37+01:00",
        ] {
            assert_eq!(parse_db_timestamp(value), Ok(expected), "{value}");
        }
    }

    #[test]
    fn it_should_refuse_what_is_not_a_timestamp() {
        for value in ["", "2026-12-25", "yesterday"] {
            assert!(parse_db_timestamp(value).is_err(), "{value}");
        }
    }
}
