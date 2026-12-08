//! The longest reason the platform can give an action awaiting a validation
//! is shown whole in a messaging service (ADR-252): every reason of the
//! autonomy policy, then a suspect content read (D6), by the run or before it
//! (ADR-257), then every signal of the guard (D5), in the order a call meets
//! them, or the guard unread.

use mimorya_core::autonomy::{
    AutonomyLevel, AutonomyPolicy, ExecutionDecision, ToolRisk, ToolRiskProfile, decide_execution,
};
use mimorya_core::gateways::{MAX_REASON_CHARS, shown_reason};

use super::{UNREAD_REASON, signalled_reason};
use crate::decision::every_signal;
use crate::runtime::EarlierSuspect;
use crate::runtime::content_screen::{Suspicion, suspect_reason};

/// Every reason the autonomy policy puts an action to validation for.
fn policy_reasons() -> Vec<String> {
    let levels = [
        AutonomyLevel::ReadOnly,
        AutonomyLevel::Propose,
        AutonomyLevel::ExecuteWithApproval,
        AutonomyLevel::AutonomousLimited,
    ];
    let mut reasons = Vec::new();
    for level in levels {
        for risk in ToolRisk::ALL {
            for requires_approval in [false, true] {
                let profile = ToolRiskProfile {
                    name: "outil",
                    risk,
                    requires_approval,
                };
                let decision = decide_execution(&AutonomyPolicy::new(level), profile);
                if let ExecutionDecision::RequireApproval { reason } = decision {
                    reasons.push(reason);
                }
            }
        }
    }
    reasons
}

#[test]
fn the_longest_reason_the_platform_writes_is_shown_whole() {
    let policy = policy_reasons();
    assert!(policy.len() >= 4, "{policy:?}");
    let signals = every_signal();
    let mut first: Vec<Option<&str>> = vec![None];
    first.extend(policy.iter().map(|reason| Some(reason.as_str())));
    let mut longest = UNREAD_REASON.to_owned();
    for reason in first {
        for suspicion in [
            None,
            Some(Suspicion::Read),
            Some(Suspicion::Earlier(EarlierSuspect::Conversation)),
            Some(Suspicion::Earlier(EarlierSuspect::Mission)),
        ] {
            let read = suspicion.map(|suspicion| suspect_reason(reason, suspicion));
            let before = read.as_deref().or(reason);
            let reason = signalled_reason(before, &signals);
            if reason.chars().count() > longest.chars().count() {
                longest = reason;
            }
        }
    }
    assert!(
        longest.chars().count() <= MAX_REASON_CHARS,
        "{} characters: {longest}",
        longest.chars().count()
    );
    assert_eq!(shown_reason(&longest), Some(longest.clone()));
}
