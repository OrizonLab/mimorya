//! What an administrator sets for the estimates (ADR-245): the time one
//! use of a skill saves, from a minute to a working day; the company's
//! average loaded hourly cost, in whole euros, that turns the hours saved
//! into euros. Without it, only hours are shown.

use crate::DomainError;

pub const MIN_SKILL_MINUTES: i32 = 1;
/// A working day: one use of a skill is never estimated to save more.
pub const MAX_SKILL_MINUTES: i32 = 480;
/// The key of the company's hourly cost among its settings.
pub const HOURLY_COST_KEY: &str = "hourlyCostEuros";
pub const MIN_HOURLY_COST_EUROS: i32 = 1;
pub const MAX_HOURLY_COST_EUROS: i32 = 1000;

/// `minutes` for one use of a skill, or why not, in French.
pub fn checked_skill_minutes(minutes: i32) -> Result<i32, DomainError> {
    if (MIN_SKILL_MINUTES..=MAX_SKILL_MINUTES).contains(&minutes) {
        return Ok(minutes);
    }
    Err(DomainError::validation(format!(
        "Le temps gagné par utilisation compte de {MIN_SKILL_MINUTES} à {MAX_SKILL_MINUTES} \
         minutes"
    )))
}

/// `euros` as the company's average loaded hourly cost, or why not, in
/// French.
pub fn checked_hourly_cost(euros: i32) -> Result<i32, DomainError> {
    if (MIN_HOURLY_COST_EUROS..=MAX_HOURLY_COST_EUROS).contains(&euros) {
        return Ok(euros);
    }
    Err(DomainError::validation(format!(
        "Le coût horaire moyen compte de {MIN_HOURLY_COST_EUROS} à {MAX_HOURLY_COST_EUROS} euros"
    )))
}

/// The hourly cost a company's settings hold, if one within its bounds.
pub fn stored_hourly_cost(stored: Option<i64>) -> Option<i32> {
    stored
        .and_then(|euros| i32::try_from(euros).ok())
        .filter(|euros| (MIN_HOURLY_COST_EUROS..=MAX_HOURLY_COST_EUROS).contains(euros))
}
