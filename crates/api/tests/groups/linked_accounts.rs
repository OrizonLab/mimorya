//! The API's tests of Microsoft 365 and Google Workspace (ADR-263): one test
//! binary for these files, each a module of it, its tests starting on a
//! database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../google_workspace_connector.rs"]
mod google_workspace_connector;
#[path = "../google_workspace_links.rs"]
mod google_workspace_links;
#[path = "../google_workspace_refused_returns.rs"]
mod google_workspace_refused_returns;
#[path = "../google_workspace_revocation_races.rs"]
mod google_workspace_revocation_races;
#[path = "../google_workspace_revocations.rs"]
mod google_workspace_revocations;
#[path = "../google_workspace_tools.rs"]
mod google_workspace_tools;
#[path = "../google_workspace_writes.rs"]
mod google_workspace_writes;
#[path = "../microsoft365_connector.rs"]
mod microsoft365_connector;
#[path = "../microsoft365_reach.rs"]
mod microsoft365_reach;
#[path = "../microsoft365_renewals.rs"]
mod microsoft365_renewals;
#[path = "../microsoft365_tools.rs"]
mod microsoft365_tools;
#[path = "../microsoft365_writes.rs"]
mod microsoft365_writes;
