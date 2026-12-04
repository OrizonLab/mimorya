//! How the « Bilan » tells its evolution (ADR-246): the days of a period
//! gathered by day, by week from Monday, or by month, each point starting
//! on its first day within the period.

use chrono::{Datelike, Days, NaiveDate};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Granularity {
    Day,
    Week,
    Month,
}

impl Granularity {
    pub fn key(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// The first day of the point `day` falls in, within a period that
    /// starts on `first_day`.
    pub fn point(self, day: NaiveDate, first_day: NaiveDate) -> NaiveDate {
        let start = match self {
            Self::Day => day,
            Self::Week => day - Days::new(u64::from(day.weekday().num_days_from_monday())),
            Self::Month => day.with_day(1).unwrap_or(day),
        };
        start.max(first_day)
    }

    /// The first day of each point from `first_day` to `last_day`, in order.
    pub fn points(self, first_day: NaiveDate, last_day: NaiveDate) -> Vec<NaiveDate> {
        let mut points: Vec<NaiveDate> = Vec::new();
        let mut day = first_day;
        while day <= last_day {
            let point = self.point(day, first_day);
            if points.last() != Some(&point) {
                points.push(point);
            }
            let Some(next) = day.succ_opt() else { break };
            day = next;
        }
        points
    }
}
