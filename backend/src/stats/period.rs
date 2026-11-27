//! Period covered by a statistics request.

use axum::http::StatusCode;
use chrono::{Days, NaiveDate};
use sqlx::PgPool;

use crate::errors::database_error;

const DEFAULT_DAYS: u64 = 30;
/// A leap year: the daily series stays small.
const MAX_DAYS: i64 = 366;

/// Both days are included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Period {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

impl Period {
    /// `422` if `from` is after `to`, or the period longer than a year.
    pub async fn resolve(
        pool: &PgPool,
        from: Option<NaiveDate>,
        to: Option<NaiveDate>,
    ) -> Result<Self, StatusCode> {
        let to = match to {
            Some(day) => day,
            None => sqlx::query_scalar("SELECT (now() AT TIME ZONE 'Africa/Tunis')::date")
                .fetch_one(pool)
                .await
                .map_err(database_error)?,
        };
        Self::new(from, to).ok_or(StatusCode::UNPROCESSABLE_ENTITY)
    }

    fn new(from: Option<NaiveDate>, to: NaiveDate) -> Option<Self> {
        let from = match from {
            Some(day) => day,
            None => to.checked_sub_days(Days::new(DEFAULT_DAYS - 1))?,
        };
        let days = (to - from).num_days() + 1;
        (1..=MAX_DAYS).contains(&days).then_some(Self { from, to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    fn defaults_to_thirty_days() {
        let period = Period::new(None, day("2026-03-01")).unwrap();
        assert_eq!(period.from, day("2026-01-31"));
    }

    #[test]
    fn refuses_reversed_or_too_long_periods() {
        let to = day("2026-12-31");
        assert!(Period::new(Some(to), to).is_some());
        assert!(Period::new(Some(day("2027-01-01")), to).is_none());
        assert!(Period::new(Some(day("2025-12-31")), to).is_some());
        assert!(Period::new(Some(day("2025-12-30")), to).is_none());
    }
}
