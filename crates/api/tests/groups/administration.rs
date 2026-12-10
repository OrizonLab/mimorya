//! The API's tests of the administration's settings (ADR-263): one test binary
//! for these files, each a module of it, its tests starting on a database of
//! their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../admin_absence_refusals.rs"]
mod admin_absence_refusals;
#[path = "../admin_absences.rs"]
mod admin_absences;
#[path = "../admin_absent_resources.rs"]
mod admin_absent_resources;
#[path = "../admin_assignments.rs"]
mod admin_assignments;
#[path = "../admin_attributes.rs"]
mod admin_attributes;
#[path = "../admin_autonomy.rs"]
mod admin_autonomy;
#[path = "../admin_concurrency.rs"]
mod admin_concurrency;
#[path = "../admin_connectors.rs"]
mod admin_connectors;
#[path = "../admin_directory.rs"]
mod admin_directory;
#[path = "../admin_embedding.rs"]
mod admin_embedding;
#[path = "../admin_identity_providers.rs"]
mod admin_identity_providers;
#[path = "../admin_llm.rs"]
mod admin_llm;
#[path = "../admin_memory_settings.rs"]
mod admin_memory_settings;
#[path = "../admin_organization.rs"]
mod admin_organization;
#[path = "../admin_policies.rs"]
mod admin_policies;
#[path = "../admin_policy_storage.rs"]
mod admin_policy_storage;
#[path = "../admin_refusals.rs"]
mod admin_refusals;
#[path = "../admin_reset_links.rs"]
mod admin_reset_links;
#[path = "../admin_roles.rs"]
mod admin_roles;
#[path = "../admin_skills.rs"]
mod admin_skills;
#[path = "../admin_unknown_references.rs"]
mod admin_unknown_references;
#[path = "../admin_users.rs"]
mod admin_users;
