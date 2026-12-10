//! The API's tests of the identity providers (ADR-263): one test binary for
//! these files, each a module of it, its tests starting on a database of their
//! own (`support/fixtures.rs`).

#[path = "../support/mod.rs"]
mod support;

#[path = "../sso_accounts.rs"]
mod sso_accounts;
#[path = "../sso_companies.rs"]
mod sso_companies;
#[path = "../sso_domain_proofs.rs"]
mod sso_domain_proofs;
#[path = "../sso_invitation_races.rs"]
mod sso_invitation_races;
#[path = "../sso_invitations.rs"]
mod sso_invitations;
#[path = "../sso_limits.rs"]
mod sso_limits;
#[path = "../sso_provider_cache.rs"]
mod sso_provider_cache;
#[path = "../sso_refusals.rs"]
mod sso_refusals;
#[path = "../sso_required.rs"]
mod sso_required;
#[path = "../sso_saml.rs"]
mod sso_saml;
#[path = "../sso_saml_declaration.rs"]
mod sso_saml_declaration;
#[path = "../sso_sign_in.rs"]
mod sso_sign_in;
