//! The API's tests of the Slack gateway (ADR-263): one test binary for these
//! files, each a module of it, its tests starting on a database of their own
//! (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../slack_gateway_admin.rs"]
mod slack_gateway_admin;
#[path = "../slack_gateway_app_view.rs"]
mod slack_gateway_app_view;
#[path = "../slack_gateway_approver_notice_outcomes.rs"]
mod slack_gateway_approver_notice_outcomes;
#[path = "../slack_gateway_approver_notices.rs"]
mod slack_gateway_approver_notices;
#[path = "../slack_gateway_companies.rs"]
mod slack_gateway_companies;
#[path = "../slack_gateway_conversations.rs"]
mod slack_gateway_conversations;
#[path = "../slack_gateway_direct_conversations.rs"]
mod slack_gateway_direct_conversations;
#[path = "../slack_gateway_events.rs"]
mod slack_gateway_events;
#[path = "../slack_gateway_links.rs"]
mod slack_gateway_links;
#[path = "../slack_gateway_replies.rs"]
mod slack_gateway_replies;
#[path = "../slack_gateway_scope_checks.rs"]
mod slack_gateway_scope_checks;
#[path = "../slack_gateway_scopes.rs"]
mod slack_gateway_scopes;
#[path = "../slack_gateway_time_saved.rs"]
mod slack_gateway_time_saved;
#[path = "../slack_gateway_validation_checks.rs"]
mod slack_gateway_validation_checks;
#[path = "../slack_gateway_validations.rs"]
mod slack_gateway_validations;
