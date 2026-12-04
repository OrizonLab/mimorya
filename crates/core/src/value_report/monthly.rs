//! When the monthly report of the « Bilan » leaves (ADR-247): the report of
//! the month just ended, from eight in the morning, in the platform's time
//! zone, on the first working day of the next month, and until that month
//! ends, so that a platform stopped that morning sends it once it starts
//! again. Each company's report leaves once.

use chrono::{DateTime, Datelike, Months, NaiveDate, Timelike, Utc};

use crate::time_zone::PLATFORM_TIME_ZONE;
use crate::working_days::first_working_day;

/// The hour, in the platform's time zone, from which the report leaves.
pub const MONTHLY_REPORT_HOUR: u32 = 8;

const MONTH_NAMES: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// The first day of the month whose report is due at `now`, if any: the
/// month before the one `now` falls in, once its first working day has come
/// to `MONTHLY_REPORT_HOUR`.
pub fn monthly_report_due(now: DateTime<Utc>) -> Option<NaiveDate> {
    let local = now.with_timezone(&PLATFORM_TIME_ZONE);
    let today = local.date_naive();
    let first = first_working_day(today.year(), today.month())?;
    let due = today > first || (today == first && local.hour() >= MONTHLY_REPORT_HOUR);
    if !due {
        return None;
    }
    today.with_day(1)?.checked_sub_months(Months::new(1))
}

/// The month before the one `month` falls in, by its first day.
pub fn month_before(month: NaiveDate) -> Option<NaiveDate> {
    month.with_day(1)?.checked_sub_months(Months::new(1))
}

/// The month `day` falls in, as a person reads it: « novembre 2026 ».
pub fn month_name(day: NaiveDate) -> String {
    let name = MONTH_NAMES[day.month0() as usize % 12];
    format!("{name} {}", day.year())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    fn the_report_leaves_at_eight_on_the_first_working_day() {
        // Tuesday the 1st, in winter time: eight in Paris is seven in UTC.
        assert_eq!(monthly_report_due(at("2026-12-01T06:59:59Z")), None);
        assert_eq!(
            monthly_report_due(at("2026-12-01T07:00:00Z")),
            Some(day("2026-11-01"))
        );
        // In summer time, six in UTC.
        assert_eq!(monthly_report_due(at("2027-06-01T05:59:59Z")), None);
        assert_eq!(
            monthly_report_due(at("2027-06-01T06:00:00Z")),
            Some(day("2027-05-01"))
        );
    }

    #[test]
    fn a_public_holiday_and_a_weekend_put_it_off() {
        // New Year's Day on a Friday, then the weekend: Monday the 4th.
        for now in [
            "2027-01-01T10:00:00Z",
            "2027-01-02T10:00:00Z",
            "2027-01-03T10:00:00Z",
            "2027-01-04T06:59:59Z",
        ] {
            assert_eq!(monthly_report_due(at(now)), None, "{now}");
        }
        assert_eq!(
            monthly_report_due(at("2027-01-04T07:00:00Z")),
            Some(day("2026-12-01"))
        );
    }

    #[test]
    fn a_report_not_sent_that_morning_is_still_due_until_the_month_ends() {
        assert_eq!(
            monthly_report_due(at("2026-12-17T15:00:00Z")),
            Some(day("2026-11-01"))
        );
        // The last instant of December in Paris.
        assert_eq!(
            monthly_report_due(at("2026-12-31T22:59:59Z")),
            Some(day("2026-11-01"))
        );
        // Then January's report waits for its own day.
        assert_eq!(monthly_report_due(at("2026-12-31T23:00:00Z")), None);
    }

    #[test]
    fn months_are_named_in_french() {
        assert_eq!(month_name(day("2026-11-01")), "novembre 2026");
        assert_eq!(month_name(day("2027-02-14")), "février 2027");
        assert_eq!(month_before(day("2027-01-01")), Some(day("2026-12-01")));
        assert_eq!(month_before(day("2027-03-31")), Some(day("2027-02-01")));
    }
}
