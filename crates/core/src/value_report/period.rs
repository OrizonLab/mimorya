//! The periods the « Bilan » shows (ADR-246), each compared with the one
//! before it: the month under way, the previous month, the last three
//! months and the last twelve, the month under way included in those. A
//! period that runs to now is compared with as long a stretch before it:
//! the 1st to the 4th of December with the 1st to the 4th of November, not
//! the whole of November. Months are those of the platform's time zone.

use chrono::TimeZone;
use chrono::{DateTime, Datelike, Months, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Utc};

use super::series::Granularity;
use crate::time_zone::PLATFORM_TIME_ZONE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReportPeriod {
    CurrentMonth,
    PreviousMonth,
    Quarter,
    TwelveMonths,
}

impl ReportPeriod {
    pub const ALL: [ReportPeriod; 4] = [
        ReportPeriod::CurrentMonth,
        ReportPeriod::PreviousMonth,
        ReportPeriod::Quarter,
        ReportPeriod::TwelveMonths,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::CurrentMonth => "current_month",
            Self::PreviousMonth => "previous_month",
            Self::Quarter => "quarter",
            Self::TwelveMonths => "twelve_months",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::CurrentMonth => "Mois en cours",
            Self::PreviousMonth => "Mois précédent",
            Self::Quarter => "Trois derniers mois",
            Self::TwelveMonths => "Douze derniers mois",
        }
    }

    /// The months it covers.
    fn months(self) -> u32 {
        match self {
            Self::CurrentMonth | Self::PreviousMonth => 1,
            Self::Quarter => 3,
            Self::TwelveMonths => 12,
        }
    }

    /// How its evolution is told: by day over a month, by week over three,
    /// by month over twelve.
    pub fn granularity(self) -> Granularity {
        match self {
            Self::CurrentMonth | Self::PreviousMonth => Granularity::Day,
            Self::Quarter => Granularity::Week,
            Self::TwelveMonths => Granularity::Month,
        }
    }
}

/// A stretch of time, from `start` included to `end` excluded, and the
/// days it covers in the platform's time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub first_day: NaiveDate,
    pub last_day: NaiveDate,
}

/// A period and the one it is compared with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spans {
    pub current: Span,
    pub previous: Span,
}

/// The stretch `period` covers at `now`, and the one before it.
pub fn spans(period: ReportPeriod, now: DateTime<Utc>) -> Spans {
    let local_now = now.with_timezone(&PLATFORM_TIME_ZONE).naive_local();
    let today = local_now.date();
    let this_month = today.with_day(1).unwrap_or(today).and_time(NaiveTime::MIN);
    let months = Months::new(period.months());
    if period == ReportPeriod::PreviousMonth {
        let start = back(this_month, months);
        return Spans {
            current: span(start, this_month),
            previous: span(back(start, months), start),
        };
    }
    // The month under way and those before it, to now; compared with as
    // long a stretch, as many months earlier.
    let start = back(this_month, Months::new(period.months() - 1));
    let previous_start = back(start, months);
    let previous_end = back(local_now, months).min(start);
    Spans {
        current: Span {
            start: utc(start),
            end: now,
            first_day: start.date(),
            last_day: today,
        },
        previous: span(previous_start, previous_end),
    }
}

fn span(start: NaiveDateTime, end: NaiveDateTime) -> Span {
    Span {
        start: utc(start),
        end: utc(end),
        first_day: start.date(),
        last_day: (end - TimeDelta::seconds(1)).date().max(start.date()),
    }
}

/// `moment`, as many `months` earlier, on the last day of its month when
/// that month is shorter.
fn back(moment: NaiveDateTime, months: Months) -> NaiveDateTime {
    moment.checked_sub_months(months).unwrap_or(moment)
}

/// The instant a local time of the platform names: the earlier of two when
/// its clocks go back, the one an hour later when they skip it.
fn utc(local: NaiveDateTime) -> DateTime<Utc> {
    let named = |at: NaiveDateTime| PLATFORM_TIME_ZONE.from_local_datetime(&at).earliest();
    named(local)
        .or_else(|| named(local + TimeDelta::hours(1)))
        .map_or_else(|| local.and_utc(), |at| at.with_timezone(&Utc))
}
