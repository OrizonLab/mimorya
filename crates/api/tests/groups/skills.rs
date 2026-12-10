//! The API's tests of skills (ADR-263): one test binary for these files, each a
//! module of it, its tests starting on a database of their own
//! (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../skill_access.rs"]
mod skill_access;
#[path = "../skill_catalog.rs"]
mod skill_catalog;
#[path = "../skill_catalog_packs.rs"]
mod skill_catalog_packs;
#[path = "../skill_catalog_updates.rs"]
mod skill_catalog_updates;
#[path = "../skill_eval_cases.rs"]
mod skill_eval_cases;
#[path = "../skill_evaluation_passes.rs"]
mod skill_evaluation_passes;
#[path = "../skill_evaluation_rules.rs"]
mod skill_evaluation_rules;
#[path = "../skill_evaluation_tools.rs"]
mod skill_evaluation_tools;
#[path = "../skill_evaluations.rs"]
mod skill_evaluations;
#[path = "../skill_proposal_bounds.rs"]
mod skill_proposal_bounds;
#[path = "../skill_proposal_escalation.rs"]
mod skill_proposal_escalation;
#[path = "../skill_proposal_notice_recipients.rs"]
mod skill_proposal_notice_recipients;
#[path = "../skill_proposal_notices.rs"]
mod skill_proposal_notices;
#[path = "../skill_proposals.rs"]
mod skill_proposals;
#[path = "../skill_quality_criteria.rs"]
mod skill_quality_criteria;
#[path = "../skill_runs.rs"]
mod skill_runs;
