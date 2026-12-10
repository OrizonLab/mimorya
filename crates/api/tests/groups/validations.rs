//! The API's tests of validations, their routing and the access policies
//! (ADR-263): one test binary for these files, each a module of it, its tests
//! starting on a database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../approval_delegation.rs"]
mod approval_delegation;
#[path = "../approval_delegation_decisions.rs"]
mod approval_delegation_decisions;
#[path = "../approval_expiry.rs"]
mod approval_expiry;
#[path = "../approval_notice_catch_up.rs"]
mod approval_notice_catch_up;
#[path = "../approval_reminders.rs"]
mod approval_reminders;
#[path = "../approvals.rs"]
mod approvals;
#[path = "../delegate_notices.rs"]
mod delegate_notices;
#[path = "../manager_approvals.rs"]
mod manager_approvals;
#[path = "../manager_notices.rs"]
mod manager_notices;
#[path = "../policy_effects.rs"]
mod policy_effects;
#[path = "../policy_proposal_bypasses.rs"]
mod policy_proposal_bypasses;
#[path = "../policy_proposal_notice_recipients.rs"]
mod policy_proposal_notice_recipients;
#[path = "../policy_proposal_notices.rs"]
mod policy_proposal_notices;
#[path = "../policy_proposal_refusals.rs"]
mod policy_proposal_refusals;
#[path = "../policy_proposals.rs"]
mod policy_proposals;
