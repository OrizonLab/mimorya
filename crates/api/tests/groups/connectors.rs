//! The API's tests of connectors, REST APIs and the standard mail (ADR-263):
//! one test binary for these files, each a module of it, its tests starting on
//! a database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../connector_admin_starts.rs"]
mod connector_admin_starts;
#[path = "../connector_catalog.rs"]
mod connector_catalog;
#[path = "../connector_catalog_conflicts.rs"]
mod connector_catalog_conflicts;
#[path = "../connector_catalog_operator.rs"]
mod connector_catalog_operator;
#[path = "../connector_catalog_rights.rs"]
mod connector_catalog_rights;
#[path = "../connector_catalog_tool_risks.rs"]
mod connector_catalog_tool_risks;
#[path = "../connector_descriptions.rs"]
mod connector_descriptions;
#[path = "../connector_failures.rs"]
mod connector_failures;
#[path = "../connector_notices.rs"]
mod connector_notices;
#[path = "../connector_runs.rs"]
mod connector_runs;
#[path = "../connector_start_patience.rs"]
mod connector_start_patience;
#[path = "../connector_start_waits.rs"]
mod connector_start_waits;
#[path = "../connector_status.rs"]
mod connector_status;
#[path = "../connector_trials.rs"]
mod connector_trials;
#[path = "../mail_account_races.rs"]
mod mail_account_races;
#[path = "../mail_account_removals.rs"]
mod mail_account_removals;
#[path = "../mail_accounts.rs"]
mod mail_accounts;
#[path = "../mail_agenda.rs"]
mod mail_agenda;
#[path = "../mail_agenda_creation.rs"]
mod mail_agenda_creation;
#[path = "../mail_reading.rs"]
mod mail_reading;
#[path = "../mail_sending.rs"]
mod mail_sending;
#[path = "../mail_server_connector.rs"]
mod mail_server_connector;
#[path = "../rest_connector_rules.rs"]
mod rest_connector_rules;
#[path = "../rest_connectors.rs"]
mod rest_connectors;
#[path = "../rest_openapi_import.rs"]
mod rest_openapi_import;
