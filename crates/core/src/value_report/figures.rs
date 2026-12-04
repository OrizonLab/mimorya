//! What the « Bilan » counts (ADR-246), from what the platform recorded of
//! each request when it ended (ADR-245): the requests handled, the time
//! they are estimated to have saved and where each estimate comes from,
//! the answers given, the actions validated and refused, and what the
//! model cost the company, the amount it pays (ADR-212).

use crate::time_saved::{EstimateSource, RequestOutcome};

/// Requests the ledger recorded alike, counted together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutcomeTally {
    pub outcome: RequestOutcome,
    pub requests: i64,
    pub actions_approved: i64,
    pub actions_refused: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Figures {
    /// Requests that came to their end.
    pub requests: i64,
    /// The time they are estimated to have saved.
    pub minutes_saved: i64,
    /// Requests whose estimate is the person's answer.
    pub estimated_by_answer: i64,
    /// Requests whose estimate is the time of the skill they loaded.
    pub estimated_by_skill: i64,
    /// Requests the person could answer on: ended without an action refused.
    pub answerable: i64,
    /// Those the person answered on.
    pub answered: i64,
    pub actions_approved: i64,
    pub actions_refused: i64,
    /// What the model cost the company, in millionths of a dollar.
    pub cost_micros: i64,
}

impl Figures {
    /// Counts `tally` in.
    pub fn add(&mut self, tally: &OutcomeTally) {
        let count = tally.requests;
        let estimate = tally.outcome.estimate();
        if tally.outcome.handled() {
            self.requests += count;
        }
        self.minutes_saved += i64::from(estimate.minutes) * count;
        match estimate.source {
            EstimateSource::Answer => self.estimated_by_answer += count,
            EstimateSource::Skill => self.estimated_by_skill += count,
            EstimateSource::Nothing | EstimateSource::NotCounted => {}
        }
        if estimate.source != EstimateSource::NotCounted {
            self.answerable += count;
            if tally.outcome.feedback_minutes.is_some() {
                self.answered += count;
            }
        }
        self.actions_approved += tally.actions_approved;
        self.actions_refused += tally.actions_refused;
    }

    /// The hours saved at `hourly_cost` euros an hour, in whole euros;
    /// nothing without an hourly cost.
    pub fn value_euros(&self, hourly_cost: Option<i32>) -> Option<i64> {
        hourly_cost.map(|euros| (self.minutes_saved * i64::from(euros) + 30) / 60)
    }

    /// What the model cost for each hour saved, in millionths of a dollar;
    /// nothing while no time is estimated.
    pub fn cost_per_hour_micros(&self) -> Option<i64> {
        (self.minutes_saved > 0).then(|| self.cost_micros * 60 / self.minutes_saved)
    }
}
