//! The API's tests of connectors' OAuth authorization by the company (ADR-263):
//! one test binary for these files, each a module of it, its tests starting on
//! a database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../connector_oauth_authorization.rs"]
mod connector_oauth_authorization;
#[path = "../connector_oauth_authorization_returns.rs"]
mod connector_oauth_authorization_returns;
#[path = "../connector_oauth_authorization_rights.rs"]
mod connector_oauth_authorization_rights;
#[path = "../connector_oauth_declaration.rs"]
mod connector_oauth_declaration;
#[path = "../connector_oauth_holder.rs"]
mod connector_oauth_holder;
#[path = "../connector_oauth_person_revocations.rs"]
mod connector_oauth_person_revocations;
#[path = "../connector_oauth_registration.rs"]
mod connector_oauth_registration;
#[path = "../connector_oauth_renewals.rs"]
mod connector_oauth_renewals;
#[path = "../connector_oauth_return_guards.rs"]
mod connector_oauth_return_guards;
#[path = "../connector_oauth_revocation_races.rs"]
mod connector_oauth_revocation_races;
#[path = "../connector_oauth_revocations.rs"]
mod connector_oauth_revocations;
#[path = "../connector_oauth_sessions.rs"]
mod connector_oauth_sessions;
#[path = "../connector_oauth_versions.rs"]
mod connector_oauth_versions;
