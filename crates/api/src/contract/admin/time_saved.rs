//! What the administration sets for the time the platform saves (ADR-245):
//! the time one use of a skill saves, and the company's average loaded
//! hourly cost.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

/// Body of `PUT /admin/skills/{id}/time-saved`: from 1 to 480 minutes, or
/// none.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SkillTimeSaved {
    pub minutes_saved: Option<i32>,
}

/// `GET /admin/hourly-cost`: the company's average loaded hourly cost, in
/// whole euros, if one is set, and its bounds.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HourlyCostView {
    pub euros: Option<i32>,
    pub min: i32,
    pub max: i32,
}

/// Body of `PUT /admin/hourly-cost`: whole euros, or none to remove it.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HourlyCostUpdate {
    pub euros: Option<i32>,
}
