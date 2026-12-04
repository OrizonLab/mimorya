//! The signed-in user's own account: changing their password, choosing the
//! e-mails they receive (ADR-094, the monthly report of the « Bilan »:
//! ADR-247), downloading their own data (ADR-187).

use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use mimorya_core::DomainError;
use mimorya_core::brand::file_prefix;
use mimorya_db::repositories::notification_settings::NotificationSettingsRow;

use crate::app::AppState;
use crate::contract::{
    Done, InterfaceChange, NotificationChoices, NotificationSettings, PasswordUpdate,
};
use crate::http::{ApiError, ApiResult, Body};
use crate::plugins::{Auth, AuthPendingPasswordChange, RequestContext};
use crate::services::account::{self, PasswordChange};
use crate::services::interface_settings::change_own_interface;
use crate::services::notification_settings::{
    own_notification_settings, set_own_notification_settings,
};
use crate::services::personal_export::export_own_data;
use crate::services::value_report::VALUE_PERMISSION;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/account/password", post(change_password))
        .route(
            "/account/notifications",
            get(notifications).put(choose_notifications),
        )
        .route("/account/interface", put(choose_interface))
        .route("/account/export", get(export))
}

/// The person's own data, as a JSON file named after the product and the
/// day it was made.
async fn export(
    State(state): State<AppState>,
    context: RequestContext,
    Auth(identity): Auth,
) -> ApiResult<Response> {
    let access = state.access.context(identity).await?;
    let file = export_own_data(&state.db, &state.exports, &access, &context).await?;
    let prefix = file_prefix(&state.config.brand.names.product);
    let disposition = HeaderValue::from_str(&format!(
        "attachment; filename=\"{prefix}-mes-donnees-{}.json\"",
        file.day
    ))
    .map_err(|error| anyhow::anyhow!("content disposition: {error}"))?;
    let headers = [
        (CONTENT_TYPE, HeaderValue::from_static("application/json")),
        (CONTENT_LENGTH, HeaderValue::from(file.size())),
        (CONTENT_DISPOSITION, disposition),
    ];
    Ok((headers, file.into_body()).into_response())
}

async fn change_password(
    State(state): State<AppState>,
    // The route that lets an account replace its temporary password.
    AuthPendingPasswordChange(identity): AuthPendingPasswordChange,
    Body(body): Body<PasswordUpdate>,
) -> ApiResult<Json<Done>> {
    if body.new_password == body.current_password {
        return Err(DomainError::validation("Le nouveau mot de passe doit être différent").into());
    }
    let access = state.access.context(identity).await?;
    // Guessing the current password counts against the account like a login.
    let account_key = access.profile.email.to_lowercase();
    if !state.limits.failed_logins.allow(&account_key).await? {
        return Err(ApiError::RateLimited);
    }
    let outcome = account::change_password(
        &state.db,
        &access,
        identity.session_id,
        body.current_password,
        body.new_password,
    )
    .await;
    // Only a wrong current password counts against the account; a change
    // refused because of a reset or a revocation made meanwhile does not.
    if !matches!(outcome, Ok(PasswordChange::WrongCurrentPassword)) {
        state.limits.failed_logins.release(&account_key).await;
    }
    match outcome? {
        PasswordChange::Changed => Ok(Json(Done::OK)),
        PasswordChange::WrongCurrentPassword => {
            Err(DomainError::forbidden("Mot de passe actuel incorrect").into())
        }
    }
}

/// The person's choice, and whether the monthly report of the « Bilan » is
/// theirs to ask for: who holds `value:read` on the whole company (ADR-247).
async fn notifications(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<NotificationChoices>> {
    let access = state.access.context(identity).await?;
    let chosen = own_notification_settings(&state.db, &access).await?;
    Ok(Json(NotificationChoices {
        approvals: chosen.approvals,
        own_runs: chosen.own_runs,
        mission_ends: chosen.mission_ends,
        monthly_report: chosen.monthly_report,
        monthly_report_offered: access.holds(VALUE_PERMISSION),
    }))
}

/// How the person opens the administration (ADR-231) and whether its
/// « Mise en route » is hidden (ADR-237): read with `/auth/me`.
async fn choose_interface(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<InterfaceChange>,
) -> ApiResult<Json<Done>> {
    let (advanced, hidden) = (body.advanced_administration, body.getting_started_hidden);
    if advanced.is_none() && hidden.is_none() {
        return Err(DomainError::validation(
            "Rien à changer : indiquez la vue de l’administration ou la mise en route",
        )
        .into());
    }
    let access = state.access.context(identity).await?;
    change_own_interface(&state.db, &access, advanced, hidden).await?;
    Ok(Json(Done::OK))
}

async fn choose_notifications(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<NotificationSettings>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    let chosen = NotificationSettingsRow {
        approvals: body.approvals,
        own_runs: body.own_runs,
        mission_ends: body.mission_ends,
        monthly_report: body.monthly_report,
    };
    set_own_notification_settings(&state.db, &access, chosen).await?;
    Ok(Json(Done::OK))
}
