//! The time a request is estimated to have saved (ADR-245): the person's
//! answer when they gave one, « Non » included; otherwise the time of the
//! skill it loaded, as that skill was estimated when the request ended;
//! otherwise none. A request that failed, was stopped or had an action
//! refused saved nothing it can be credited with.

/// What the platform recorded of a request when it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestOutcome {
    /// It came to its end (neither failed nor stopped).
    pub completed: bool,
    /// Actions of it a person refused to validate.
    pub actions_refused: i32,
    /// The person's answer, in minutes.
    pub feedback_minutes: Option<i32>,
    /// The time the skill it loaded was estimated to save then.
    pub skill_minutes: Option<i32>,
}

/// Where an estimate comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstimateSource {
    /// The person's own answer.
    Answer,
    /// The time of the skill the request loaded.
    Skill,
    /// Neither: the request counts no time.
    Nothing,
    /// Failed, stopped or with an action refused: not counted.
    NotCounted,
}

/// The time a request is estimated to have saved, and where it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Estimate {
    pub minutes: i32,
    pub source: EstimateSource,
}

impl RequestOutcome {
    /// Whether it counts among the requests handled: it came to its end.
    pub fn handled(&self) -> bool {
        self.completed
    }

    /// Its estimate.
    pub fn estimate(&self) -> Estimate {
        if !self.completed || self.actions_refused > 0 {
            return Estimate {
                minutes: 0,
                source: EstimateSource::NotCounted,
            };
        }
        match (self.feedback_minutes, self.skill_minutes) {
            (Some(minutes), _) => Estimate {
                minutes: minutes.max(0),
                source: EstimateSource::Answer,
            },
            (None, Some(minutes)) => Estimate {
                minutes: minutes.max(0),
                source: EstimateSource::Skill,
            },
            (None, None) => Estimate {
                minutes: 0,
                source: EstimateSource::Nothing,
            },
        }
    }
}
