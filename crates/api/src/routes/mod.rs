//! HTTP routes, one module per resource. Every route resolves the caller with
//! `Auth`, builds the authorization context server-side and checks the
//! permission or the ownership of the resource before answering. Exceptions:
//! login, invitation and password reset links, health and the brand need no
//! identity,
//! nor a delivery to an inbound hook, proved by its token (ADR-109), nor an
//! event Slack sends a gateway, proved by its signature (ADR-125), nor the
//! audit log a company's SIEM reads, proved by its token (ADR-181);
//! logout takes `MaybeAuth`; `/auth/me`
//! and `/account/password` take `AuthPendingPasswordChange`, so that an
//! account holding a temporary password can replace it.

mod account;
mod account_connector_authorizations;
mod account_gateways;
mod account_links;
mod account_mail;
mod admin;
mod approval_delegation;
mod approvals;
mod attachments;
mod audit_export;
mod auth;
mod brand;
mod conversations;
mod documents;
mod gateways;
mod health;
mod hooks;
mod inbound_hooks;
mod invitations;
mod memory;
mod missions;
mod password_reset;
mod run_events;
mod runs;
mod saml;
mod scheduled_tasks;
mod scim;
mod scim_groups;
mod second_factor;
mod second_factor_sign_in;
mod sso;
mod value_report;
mod welcome;

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, Uri};
use axum::response::{IntoResponse, Response};
use mimorya_core::DomainError;

use crate::app::AppState;
use crate::http::ApiError;

pub use gateways::{SLACK_EVENTS_PREFIX, TEAMS_ACTIVITIES_PREFIX, TELEGRAM_UPDATES_PREFIX};
pub use hooks::DELIVERY_PREFIX as HOOK_DELIVERY_PREFIX;
pub use saml::ACS_ROUTE as SAML_ACS_ROUTE;
pub use scim::PREFIX as SCIM_PREFIX;

pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(health::routes())
        .merge(brand::routes())
        .merge(auth::routes())
        .merge(sso::routes())
        .merge(saml::routes())
        .merge(invitations::routes())
        .merge(password_reset::routes())
        .merge(second_factor::routes())
        .merge(second_factor_sign_in::routes())
        .merge(account::routes())
        .merge(account_links::routes())
        .merge(account_connector_authorizations::routes())
        .merge(account_mail::routes())
        .merge(account_gateways::routes())
        .merge(welcome::routes())
        .merge(value_report::routes())
        .merge(conversations::routes())
        .merge(runs::routes())
        .merge(run_events::routes())
        .merge(approvals::routes())
        .merge(approval_delegation::routes())
        .merge(memory::routes())
        .merge(documents::routes())
        .merge(attachments::routes())
        .merge(scheduled_tasks::routes())
        .merge(inbound_hooks::routes())
        .merge(hooks::routes())
        .merge(audit_export::routes())
        .merge(scim::routes())
        .merge(gateways::routes())
        .merge(missions::routes())
        .merge(admin::routes(state))
        .fallback(not_found)
}

/// A path no route serves; under the SCIM prefix, refused as SCIM refuses,
/// once the token is (ADR-183).
async fn not_found(State(state): State<AppState>, uri: Uri, headers: HeaderMap) -> Response {
    if uri.path().starts_with(SCIM_PREFIX) {
        return scim::no_such_path(&state, &headers).await;
    }
    ApiError::from(DomainError::not_found("Ressource introuvable")).into_response()
}
