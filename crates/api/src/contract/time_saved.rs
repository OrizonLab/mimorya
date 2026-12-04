//! What a person answers after a request came to its end (ADR-245): did
//! it save them time, and about how much.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

/// A request of the conversation that came to its end, which the person it
/// served may say saved them time, and their answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RequestFeedback {
    pub run_id: Uuid,
    /// The minutes answered (0 for « Non », then 5, 15, 30 and 60 for
    /// « 1 h ou plus »); none before they answer.
    pub minutes: Option<i32>,
}

/// Body of `PUT /runs/{id}/time-saved`: 0, 5, 15, 30 or 60.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TimeSavedInput {
    pub minutes: i32,
}
