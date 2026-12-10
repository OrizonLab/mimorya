//! The API's tests of accounts, sign-in and one's own settings (ADR-263): one
//! test binary for these files, each a module of it, its tests starting on a
//! database of their own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../account_erasure.rs"]
mod account_erasure;
#[path = "../account_erasure_refusals.rs"]
mod account_erasure_refusals;
#[path = "../account_link_returns.rs"]
mod account_link_returns;
#[path = "../account_links.rs"]
mod account_links;
#[path = "../account_password.rs"]
mod account_password;
#[path = "../auth.rs"]
mod auth;
#[path = "../brand.rs"]
mod brand;
#[path = "../first_login.rs"]
mod first_login;
#[path = "../getting_started.rs"]
mod getting_started;
#[path = "../interface_settings.rs"]
mod interface_settings;
#[path = "../invitation_mail.rs"]
mod invitation_mail;
#[path = "../invitation_races.rs"]
mod invitation_races;
#[path = "../invitations.rs"]
mod invitations;
#[path = "../lists_cut.rs"]
mod lists_cut;
#[path = "../login_protection.rs"]
mod login_protection;
#[path = "../login_races.rs"]
mod login_races;
#[path = "../notification_settings.rs"]
mod notification_settings;
#[path = "../notification_stand_ins.rs"]
mod notification_stand_ins;
#[path = "../password_reset.rs"]
mod password_reset;
#[path = "../password_reset_links.rs"]
mod password_reset_links;
#[path = "../password_reset_races.rs"]
mod password_reset_races;
#[path = "../permission_catalog.rs"]
mod permission_catalog;
#[path = "../personal_export.rs"]
mod personal_export;
#[path = "../personal_export_isolation.rs"]
mod personal_export_isolation;
#[path = "../second_factor.rs"]
mod second_factor;
#[path = "../second_factor_guards.rs"]
mod second_factor_guards;
#[path = "../second_factor_policy.rs"]
mod second_factor_policy;
#[path = "../second_factor_races.rs"]
mod second_factor_races;
#[path = "../second_factor_requirement_guards.rs"]
mod second_factor_requirement_guards;
#[path = "../second_factor_reset.rs"]
mod second_factor_reset;
#[path = "../security_headers.rs"]
mod security_headers;
#[path = "../strict_bodies.rs"]
mod strict_bodies;
#[path = "../welcome_suggestions.rs"]
mod welcome_suggestions;
