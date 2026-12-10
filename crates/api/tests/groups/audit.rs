//! The API's tests of the audit log, retention and the processing register
//! (ADR-263): one test binary for these files, each a module of it, its tests
//! starting on a database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../audit_chain.rs"]
mod audit_chain;
#[path = "../audit_chain_guards.rs"]
mod audit_chain_guards;
#[path = "../audit_chain_verifications.rs"]
mod audit_chain_verifications;
#[path = "../audit_export_pages.rs"]
mod audit_export_pages;
#[path = "../audit_exports.rs"]
mod audit_exports;
#[path = "../audit_retention.rs"]
mod audit_retention;
#[path = "../audit_retention_export.rs"]
mod audit_retention_export;
#[path = "../audit_retention_route.rs"]
mod audit_retention_route;
#[path = "../audit_retention_trust.rs"]
mod audit_retention_trust;
#[path = "../processing_register.rs"]
mod processing_register;
#[path = "../processing_register_access.rs"]
mod processing_register_access;
#[path = "../processing_register_contact.rs"]
mod processing_register_contact;
#[path = "../processing_register_gateways.rs"]
mod processing_register_gateways;
#[path = "../processing_register_isolation.rs"]
mod processing_register_isolation;
#[path = "../retention.rs"]
mod retention;
#[path = "../retention_conversation_links.rs"]
mod retention_conversation_links;
#[path = "../retention_conversations.rs"]
mod retention_conversations;
#[path = "../retention_durations.rs"]
mod retention_durations;
#[path = "../retention_durations_purge.rs"]
mod retention_durations_purge;
#[path = "../retention_memories.rs"]
mod retention_memories;
#[path = "../retention_messages.rs"]
mod retention_messages;
#[path = "../retention_usage.rs"]
mod retention_usage;
