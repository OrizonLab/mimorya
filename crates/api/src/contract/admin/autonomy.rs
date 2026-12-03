//! The level a company's requests start at (issue #304, ADR-240), read and
//! set by those who manage its access policies.

use mimorya_core::autonomy::AutonomyLevel as CoreLevel;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

/// What the agent may do on its own in a request: what the autonomy
/// policy decides once the rights allow a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum AutonomyLevel {
    ReadOnly,
    Propose,
    ExecuteWithApproval,
    /// Never offered: nothing yet declares a tool autonomous.
    AutonomousLimited,
}

impl From<CoreLevel> for AutonomyLevel {
    fn from(level: CoreLevel) -> Self {
        match level {
            CoreLevel::ReadOnly => Self::ReadOnly,
            CoreLevel::Propose => Self::Propose,
            CoreLevel::ExecuteWithApproval => Self::ExecuteWithApproval,
            CoreLevel::AutonomousLimited => Self::AutonomousLimited,
        }
    }
}

impl From<AutonomyLevel> for CoreLevel {
    fn from(level: AutonomyLevel) -> Self {
        match level {
            AutonomyLevel::ReadOnly => Self::ReadOnly,
            AutonomyLevel::Propose => Self::Propose,
            AutonomyLevel::ExecuteWithApproval => Self::ExecuteWithApproval,
            AutonomyLevel::AutonomousLimited => Self::AutonomousLimited,
        }
    }
}

/// `GET /admin/autonomy`.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AutonomyView {
    /// The level the company's requests start at.
    pub level: AutonomyLevel,
    /// The levels an administrator may choose, from the most restricted.
    pub offered: Vec<AutonomyLevel>,
}

/// Body of `PUT /admin/autonomy`: one of the offered levels.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AutonomyUpdate {
    pub level: AutonomyLevel,
}
