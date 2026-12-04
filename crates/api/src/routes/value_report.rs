//! The « Bilan » (ADR-246): the company's, by unit, to who holds
//! `value:read` company-wide; one's own, to each person, theirs alone. No
//! route takes a person: one's own is the session's.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use chrono::Utc;

use crate::app::AppState;
use crate::contract::{ReportQuery, ValueReport};
use crate::http::{ApiResult, Query};
use crate::plugins::Auth;
use crate::services::value_report::{company_report, own_report};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/value-report", get(company))
        .route("/account/value-report", get(own))
}

async fn company(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Query(query): Query<ReportQuery>,
) -> ApiResult<Json<ValueReport>> {
    let access = state.access.context(identity).await?;
    let report = company_report(&state.db, &access, query.period, Utc::now()).await?;
    Ok(Json(report))
}

async fn own(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Query(query): Query<ReportQuery>,
) -> ApiResult<Json<ValueReport>> {
    let (tenant_id, user_id) = (identity.tenant_id, identity.user_id);
    let report = own_report(&state.db, tenant_id, user_id, query.period, Utc::now()).await?;
    Ok(Json(report))
}
