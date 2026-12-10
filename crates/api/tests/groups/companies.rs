//! The API's tests of companies as the operator runs them, and processes
//! (ADR-263): one test binary for these files, each a module of it, its tests
//! starting on a database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../company_deletion.rs"]
mod company_deletion;
#[path = "../company_deletion_race.rs"]
mod company_deletion_race;
#[path = "../company_deletion_refusals.rs"]
mod company_deletion_refusals;
#[path = "../company_model_runs.rs"]
mod company_model_runs;
#[path = "../company_release.rs"]
mod company_release;
#[path = "../company_release_links.rs"]
mod company_release_links;
#[path = "../company_release_race.rs"]
mod company_release_race;
#[path = "../company_suspension.rs"]
mod company_suspension;
#[path = "../company_suspension_race.rs"]
mod company_suspension_race;
#[path = "../installation_check.rs"]
mod installation_check;
#[path = "../installation_check_guards.rs"]
mod installation_check_guards;
#[path = "../operator_invitations.rs"]
mod operator_invitations;
#[path = "../operator_model_prices.rs"]
mod operator_model_prices;
#[path = "../operator_register.rs"]
mod operator_register;
#[path = "../provisioning.rs"]
mod provisioning;
#[path = "../several_workers.rs"]
mod several_workers;
#[path = "../shared_caches.rs"]
mod shared_caches;
#[path = "../shared_rate_limits.rs"]
mod shared_rate_limits;
