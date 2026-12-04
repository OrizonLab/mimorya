//! The « Bilan » (ADR-246): what the platform brought the company, by unit,
//! to who holds `value:read` company-wide (`GET /value-report`), and to
//! each person their own (`GET /account/value-report`), over a period
//! compared with the one before it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ReportPeriodView {
    /// From the 1st of the month to now.
    #[default]
    CurrentMonth,
    PreviousMonth,
    /// The month under way and the two before it.
    Quarter,
    /// The month under way and the eleven before it.
    TwelveMonths,
}

/// The query of `GET /value-report` and `GET /account/value-report`.
#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct ReportQuery {
    /// Absent: the month under way.
    #[serde(default)]
    pub period: ReportPeriodView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum SeriesGranularityView {
    Day,
    /// From Monday, the first one from the period's first day.
    Week,
    Month,
}

/// What a period counts.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValueFigures {
    /// Requests that came to their end.
    pub requests: i64,
    /// The time they are estimated to have saved, in minutes.
    pub minutes_saved: i64,
    /// Those minutes at the company's hourly cost, in whole euros; none
    /// without an hourly cost, and never in one's own.
    pub value_euros: Option<i64>,
    /// What the model cost, the amount the company pays (ADR-212), in
    /// millionths of a dollar.
    pub cost_micros: i64,
    /// That cost for each hour saved; none while no time is estimated.
    pub cost_per_hour_micros: Option<i64>,
    /// Requests whose estimate is the person's answer.
    pub estimated_by_answer: i64,
    /// Requests whose estimate is the time of the skill they loaded.
    pub estimated_by_skill: i64,
    /// Requests that ended without an action refused: the person could say
    /// whether they saved time.
    pub answerable: i64,
    /// Those the person answered on.
    pub answered: i64,
    pub actions_approved: i64,
    pub actions_refused: i64,
}

/// One point of the evolution.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValuePoint {
    /// Its first day, `YYYY-MM-DD`.
    pub start: String,
    pub requests: i64,
    pub minutes_saved: i64,
    pub cost_micros: i64,
}

/// A unit's figures, or those of the units shown with the others.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValueUnit {
    /// None for « Autres ».
    pub id: Option<Uuid>,
    /// None for « Autres »: the units of fewer people, the people without
    /// a unit and the units since removed. Its path in the organisation
    /// chart when another unit of the company, shown or not, has the same
    /// name.
    pub name: Option<String>,
    /// The people a request was handled for there over the period.
    pub people: i64,
    pub requests: i64,
    pub minutes_saved: i64,
}

/// A skill and the requests it gave their time to.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValueSkill {
    pub name: String,
    pub requests: i64,
    pub minutes_saved: i64,
}

/// `GET /value-report` and `GET /account/value-report`.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ValueReport {
    pub period: ReportPeriodView,
    /// The days it covers, `YYYY-MM-DD`, in the platform's time zone.
    pub first_day: String,
    pub last_day: String,
    /// Those of the period it is compared with.
    pub previous_first_day: String,
    pub previous_last_day: String,
    /// The company's hourly cost, in whole euros; never in one's own.
    pub hourly_cost_euros: Option<i32>,
    pub current: ValueFigures,
    pub previous: ValueFigures,
    pub granularity: SeriesGranularityView,
    pub series: Vec<ValuePoint>,
    /// The company's units, by name, « Autres » last; none in one's own.
    pub units: Option<Vec<ValueUnit>>,
    /// The people a unit needs over the period to be shown apart.
    pub min_unit_people: i64,
    /// The skills the requests used most, ten at most; in the company's,
    /// only those five people or more had a request handled with over the
    /// period.
    pub skills: Vec<ValueSkill>,
}
