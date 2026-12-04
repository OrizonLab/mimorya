//! The working days the monthly report (ADR-247) counts: Monday to Friday,
//! but for the public holidays of metropolitan France (Code du travail,
//! art. L3133-1): New Year's Day, Easter Monday, the 1st and 8th of May,
//! Ascension Day, Whit Monday, the 14th of July, the 15th of August, All
//! Saints' Day, Armistice Day and Christmas. The report of a month leaves
//! on the first working day of the next.

use chrono::{Datelike, Days, NaiveDate, Weekday};

/// The holidays on a fixed day, as (month, day).
const FIXED_HOLIDAYS: [(u32, u32); 8] = [
    (1, 1),
    (5, 1),
    (5, 8),
    (7, 14),
    (8, 15),
    (11, 1),
    (11, 11),
    (12, 25),
];

/// The holidays that follow Easter, as days after Easter Sunday: Easter
/// Monday, Ascension Day, Whit Monday.
const EASTER_HOLIDAYS: [u64; 3] = [1, 39, 50];

/// Easter Sunday of `year`, in the Gregorian calendar (the anonymous
/// algorithm, Meeus).
pub fn easter(year: i32) -> Option<NaiveDate> {
    let a = year.rem_euclid(19);
    let b = year.div_euclid(100);
    let c = year.rem_euclid(100);
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = u32::try_from((h + l - 7 * m + 114) / 31).ok()?;
    let day = u32::try_from((h + l - 7 * m + 114) % 31 + 1).ok()?;
    NaiveDate::from_ymd_opt(year, month, day)
}

/// Whether `day` is a public holiday.
pub fn is_public_holiday(day: NaiveDate) -> bool {
    if FIXED_HOLIDAYS.contains(&(day.month(), day.day())) {
        return true;
    }
    easter(day.year()).is_some_and(|easter| {
        EASTER_HOLIDAYS
            .iter()
            .any(|after| easter.checked_add_days(Days::new(*after)) == Some(day))
    })
}

/// Whether `day` is worked: a weekday, not a public holiday.
pub fn is_working_day(day: NaiveDate) -> bool {
    !matches!(day.weekday(), Weekday::Sat | Weekday::Sun) && !is_public_holiday(day)
}

/// The first working day of `month` of `year`.
pub fn first_working_day(year: i32, month: u32) -> Option<NaiveDate> {
    let mut day = NaiveDate::from_ymd_opt(year, month, 1)?;
    while !is_working_day(day) {
        day = day.succ_opt()?;
    }
    Some(day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    #[test]
    fn easter_falls_on_its_known_sundays() {
        for (year, sunday) in [
            (2020, "2020-04-12"),
            (2024, "2024-03-31"),
            (2025, "2025-04-20"),
            (2026, "2026-04-05"),
            (2027, "2027-03-28"),
            (2038, "2038-04-25"),
        ] {
            assert_eq!(easter(year), Some(day(sunday)), "{year}");
        }
    }

    #[test]
    fn a_month_s_report_waits_for_its_first_working_day() {
        for (year, month, first) in [
            // A Tuesday, nothing in the way.
            (2026, 12, "2026-12-01"),
            // New Year's Day on a Friday, then the weekend.
            (2027, 1, "2027-01-04"),
            // Easter Monday on the 1st.
            (2024, 4, "2024-04-02"),
            // The 1st of May on a Saturday.
            (2027, 5, "2027-05-03"),
            // Whit Monday on the 1st.
            (2020, 6, "2020-06-02"),
            // All Saints' Day on a Sunday.
            (2026, 11, "2026-11-02"),
            // A Sunday.
            (2026, 3, "2026-03-02"),
        ] {
            assert_eq!(
                first_working_day(year, month),
                Some(day(first)),
                "{year}-{month}"
            );
        }
    }
}
