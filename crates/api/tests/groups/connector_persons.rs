//! The API's tests of connectors each person authorizes (ADR-263): one test
//! binary for these files, each a module of it, its tests starting on a
//! database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../connector_person_authorization.rs"]
mod connector_person_authorization;
#[path = "../connector_person_authorization_races.rs"]
mod connector_person_authorization_races;
#[path = "../connector_person_authorization_rights.rs"]
mod connector_person_authorization_rights;
#[path = "../connector_person_authorization_tested.rs"]
mod connector_person_authorization_tested;
#[path = "../connector_person_identity.rs"]
mod connector_person_identity;
#[path = "../connector_person_identity_clients.rs"]
mod connector_person_identity_clients;
#[path = "../connector_person_identity_races.rs"]
mod connector_person_identity_races;
#[path = "../connector_person_renewal_delays.rs"]
mod connector_person_renewal_delays;
#[path = "../connector_person_renewal_races.rs"]
mod connector_person_renewal_races;
#[path = "../connector_person_renewal_rights.rs"]
mod connector_person_renewal_rights;
#[path = "../connector_person_renewals.rs"]
mod connector_person_renewals;
#[path = "../connector_person_sessions.rs"]
mod connector_person_sessions;
