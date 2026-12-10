//! The API's tests of the Telegram gateway (ADR-263): one test binary for these
//! files, each a module of it, its tests starting on a database of their own
//! (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../telegram_gateway_admin.rs"]
mod telegram_gateway_admin;
#[path = "../telegram_gateway_app_view.rs"]
mod telegram_gateway_app_view;
#[path = "../telegram_gateway_approver_notice_outcomes.rs"]
mod telegram_gateway_approver_notice_outcomes;
#[path = "../telegram_gateway_approver_notices.rs"]
mod telegram_gateway_approver_notices;
#[path = "../telegram_gateway_consent.rs"]
mod telegram_gateway_consent;
#[path = "../telegram_gateway_conversations.rs"]
mod telegram_gateway_conversations;
#[path = "../telegram_gateway_kept_messages.rs"]
mod telegram_gateway_kept_messages;
#[path = "../telegram_gateway_links.rs"]
mod telegram_gateway_links;
#[path = "../telegram_gateway_replies.rs"]
mod telegram_gateway_replies;
#[path = "../telegram_gateway_time_saved.rs"]
mod telegram_gateway_time_saved;
#[path = "../telegram_gateway_updates.rs"]
mod telegram_gateway_updates;
#[path = "../telegram_gateway_validations.rs"]
mod telegram_gateway_validations;
