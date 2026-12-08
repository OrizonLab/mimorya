//! The time the platform saves, as it is estimated (ADR-245): a person's
//! own answer to « Cette réponse vous a-t-elle fait gagner du temps ? »,
//! otherwise the time the skill a request loaded is estimated to save,
//! otherwise none; counted only for a request that came to its end without
//! an action refused. And the company's hourly cost that turns the hours
//! into euros. Never read from what was asked or answered.

mod answer;
mod estimate;
mod settings;

pub use answer::{TIME_SAVED_QUESTION, TimeSavedAnswer};
pub use estimate::{Estimate, EstimateSource, RequestOutcome};
pub use settings::{
    HOURLY_COST_KEY, MAX_HOURLY_COST_EUROS, MAX_SKILL_MINUTES, MIN_HOURLY_COST_EUROS,
    MIN_SKILL_MINUTES, checked_hourly_cost, checked_skill_minutes, stored_hourly_cost,
};

#[cfg(test)]
mod tests;
