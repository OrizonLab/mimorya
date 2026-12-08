//! The company's guard of the actions (ADR-213, D5), a port the platform
//! provides: asked of each call with a side effect the policy enforcement
//! point lets run or puts to a person's validation, before either. It can
//! only add: an action allowed alone that it signals, or cannot read, goes
//! to a person's validation; an action already put to validation keeps it,
//! the signals told to whoever decides. A call denied, one that reads or
//! drafts only, a delegation and a call a person validated are never
//! asked. Without a guard set, nothing is asked.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;

use crate::decision::Counted;
use crate::tools::platform::DELEGATE_TASK;
use crate::tools::{RegisteredTool, ToolCallEvaluation};

/// A call about to run or to be put to validation, as the guard reads it.
#[derive(Debug, Clone, Copy)]
pub struct GuardedCall<'a> {
    pub tool: &'a str,
    pub title: &'a str,
    /// The action as its tool describes it, if it does.
    pub action: Option<&'a str>,
    pub input: &'a Value,
}

/// What the guard said of a call.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum GuardVerdict {
    /// Nothing to say: not set, observed only, or nothing signalled.
    #[default]
    Clear,
    /// What calls for a person: labels the platform writes, in French,
    /// never a word of the engine's, since the reason they make is shown
    /// outside the application too (ADR-252).
    Signals(Vec<&'static str>),
    /// No engine decided: the usage's prudent value is a validation.
    Unread,
}

/// The verdict, and what its decision cost (counted in the run).
#[derive(Debug, Default)]
pub struct GuardReview {
    pub verdict: GuardVerdict,
    pub counted: Vec<Counted>,
}

#[async_trait]
pub trait ActionGuard: Send + Sync {
    async fn review(&self, call: &GuardedCall<'_>) -> GuardReview;
}

/// No guard: every action goes as the policy decided.
pub struct NoActionGuard;

#[async_trait]
impl ActionGuard for NoActionGuard {
    async fn review(&self, _call: &GuardedCall<'_>) -> GuardReview {
        GuardReview::default()
    }
}

pub fn no_action_guard() -> Arc<dyn ActionGuard> {
    Arc::new(NoActionGuard)
}

/// The tool whose call `evaluation` lets run or puts to validation, if the
/// guard is asked of it: one with a side effect, not a delegation.
pub(super) fn guarded(evaluation: &ToolCallEvaluation) -> Option<&RegisteredTool> {
    let tool = match evaluation {
        ToolCallEvaluation::Allow { tool, .. }
        | ToolCallEvaluation::RequireApproval { tool, .. } => tool,
        ToolCallEvaluation::Deny { .. } => return None,
    };
    // A delegation reads only (its sub-agent may not act): said again here,
    // as a defence should its risk ever change.
    (tool.info.risk.has_side_effect() && tool.info.name != DELEGATE_TASK).then_some(tool)
}

/// `evaluation` once the guard said `verdict`: a validation added to an
/// allowed call it signals or cannot read, its signals told with one
/// already asked; never anything removed.
pub(super) fn guarded_evaluation(
    evaluation: ToolCallEvaluation,
    verdict: &GuardVerdict,
) -> ToolCallEvaluation {
    match (evaluation, verdict) {
        (evaluation, GuardVerdict::Clear) => evaluation,
        (ToolCallEvaluation::Allow { tool, input }, GuardVerdict::Signals(signals)) => {
            ToolCallEvaluation::RequireApproval {
                tool,
                input,
                reason: signalled_reason(None, signals),
            }
        }
        (ToolCallEvaluation::Allow { tool, input }, GuardVerdict::Unread) => {
            ToolCallEvaluation::RequireApproval {
                tool,
                input,
                reason: UNREAD_REASON.into(),
            }
        }
        (
            ToolCallEvaluation::RequireApproval {
                tool,
                input,
                reason,
            },
            GuardVerdict::Signals(signals),
        ) => ToolCallEvaluation::RequireApproval {
            tool,
            input,
            reason: signalled_reason(Some(&reason), signals),
        },
        (evaluation, _) => evaluation,
    }
}

/// Why an action allowed alone awaits a validation once the guard could
/// not read it.
pub(super) const UNREAD_REASON: &str =
    "Validation demandée : le service de décision n’a pas pu se prononcer";

/// Why an action awaits a validation once the guard said `signals` of it:
/// after `reason`, if it already awaited one.
pub(super) fn signalled_reason(reason: Option<&str>, signals: &[&'static str]) -> String {
    let signals = signals.join(", ");
    match reason {
        None => format!("Validation demandée par le service de décision : {signals}"),
        Some(reason) => format!("{reason} · Signalé par le service de décision : {signals}"),
    }
}

#[cfg(test)]
#[path = "action_guard_tests.rs"]
mod tests;
