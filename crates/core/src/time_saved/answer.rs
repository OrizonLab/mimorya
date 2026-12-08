//! What a person answers after a request came to its end: one of five
//! choices, the time it saved them in minutes. « 1 h ou plus » counts an
//! hour: an estimate never counts more than the person said.

use crate::DomainError;

/// The question, asked under the answer to a request that came to its end
/// without an action refused: in the application, and in the conversation
/// services where the request was made (ADR-251).
pub const TIME_SAVED_QUESTION: &str = "Cette réponse vous a-t-elle fait gagner du temps ?";

/// A person's answer: did this answer save them time, and about how much.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeSavedAnswer {
    No,
    FiveMinutes,
    FifteenMinutes,
    ThirtyMinutes,
    HourOrMore,
}

impl TimeSavedAnswer {
    /// Every choice, in the order offered.
    pub const ALL: [Self; 5] = [
        Self::No,
        Self::FiveMinutes,
        Self::FifteenMinutes,
        Self::ThirtyMinutes,
        Self::HourOrMore,
    ];

    /// The minutes it counts.
    pub fn minutes(self) -> i32 {
        match self {
            Self::No => 0,
            Self::FiveMinutes => 5,
            Self::FifteenMinutes => 15,
            Self::ThirtyMinutes => 30,
            Self::HourOrMore => 60,
        }
    }

    /// What the person reads.
    pub fn label(self) -> &'static str {
        match self {
            Self::No => "Non",
            Self::FiveMinutes => "~5 min",
            Self::FifteenMinutes => "~15 min",
            Self::ThirtyMinutes => "~30 min",
            Self::HourOrMore => "1 h ou plus",
        }
    }

    /// The answer that counts `minutes`, if one does.
    pub fn of_minutes(minutes: i32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|answer| answer.minutes() == minutes)
    }

    /// The answer that counts `minutes`, or why not, in French.
    pub fn checked(minutes: i32) -> Result<Self, DomainError> {
        Self::of_minutes(minutes)
            .ok_or_else(|| DomainError::validation("Réponse inconnue : 0, 5, 15, 30 ou 60 minutes"))
    }
}
