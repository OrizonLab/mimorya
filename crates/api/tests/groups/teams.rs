//! The API's tests of the Teams gateway (ADR-263): one test binary for these
//! files, each a module of it, its tests starting on a database of their own
//! (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../teams_gateway_activities.rs"]
mod teams_gateway_activities;
#[path = "../teams_gateway_admin.rs"]
mod teams_gateway_admin;
#[path = "../teams_gateway_app_view.rs"]
mod teams_gateway_app_view;
#[path = "../teams_gateway_approver_notice_outcomes.rs"]
mod teams_gateway_approver_notice_outcomes;
#[path = "../teams_gateway_approver_notices.rs"]
mod teams_gateway_approver_notices;
#[path = "../teams_gateway_conversation_rules.rs"]
mod teams_gateway_conversation_rules;
#[path = "../teams_gateway_conversations.rs"]
mod teams_gateway_conversations;
#[path = "../teams_gateway_links.rs"]
mod teams_gateway_links;
#[path = "../teams_gateway_replies.rs"]
mod teams_gateway_replies;
#[path = "../teams_gateway_time_saved.rs"]
mod teams_gateway_time_saved;
#[path = "../teams_gateway_validation_checks.rs"]
mod teams_gateway_validation_checks;
#[path = "../teams_gateway_validations.rs"]
mod teams_gateway_validations;
