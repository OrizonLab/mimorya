//! The API's tests of SCIM provisioning (ADR-263): one test binary for these
//! files, each a module of it, its tests starting on a database of their own
//! (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../scim_changes.rs"]
mod scim_changes;
#[path = "../scim_disabling.rs"]
mod scim_disabling;
#[path = "../scim_group_members.rs"]
mod scim_group_members;
#[path = "../scim_group_refusals.rs"]
mod scim_group_refusals;
#[path = "../scim_group_role_refusals.rs"]
mod scim_group_role_refusals;
#[path = "../scim_group_role_tokens.rs"]
mod scim_group_role_tokens;
#[path = "../scim_group_roles.rs"]
mod scim_group_roles;
#[path = "../scim_group_token_makers.rs"]
mod scim_group_token_makers;
#[path = "../scim_groups.rs"]
mod scim_groups;
#[path = "../scim_isolation.rs"]
mod scim_isolation;
#[path = "../scim_refusals.rs"]
mod scim_refusals;
#[path = "../scim_tokens.rs"]
mod scim_tokens;
#[path = "../scim_users.rs"]
mod scim_users;
