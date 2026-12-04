//! Runs executed on behalf of the signed-in user, with their trace and the
//! sub-agents each handed tasks to (ADR-098), and their answer to « Cette
//! réponse vous a-t-elle fait gagner du temps ? » on a request that came to
//! its end (ADR-245): theirs alone, changed as often as they like.

use axum::extract::State;
use axum::routing::{get, put};
use axum::{Json, Router};
use mimorya_core::DomainError;
use mimorya_core::time_saved::TimeSavedAnswer;
use mimorya_db::repositories::approval_views::list_approval_views_for_run;
use mimorya_db::repositories::request_outcomes::answer;
use mimorya_db::repositories::run_events::list_run_events;
use mimorya_db::repositories::runs::{get_run, list_runs};
use mimorya_db::repositories::sub_runs::list_sub_runs;
use mimorya_db::repositories::tool_invocations::list_tool_invocations;

use crate::app::AppState;
use crate::contract::{
    Approval, RequestFeedback, RunDetail, RunList, RunListItem, RunView, TimeSavedInput,
    ToolInvocation,
};
use crate::http::{ApiResult, Body, PathId};
use crate::plugins::Auth;
use crate::services::listing::{most_recent, read_limit};
use crate::services::runs::{can_decide, can_withdraw};

/// The requests listed in the history, the latest first (ADR-238).
const RUN_PAGE: u32 = 50;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/runs", get(list))
        .route("/runs/{id}", get(detail))
        .route("/runs/{id}/time-saved", put(time_saved))
}

/// The person's answer on a request of theirs that came to its end; any
/// other is unknown to them.
async fn time_saved(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<TimeSavedInput>,
) -> ApiResult<Json<RequestFeedback>> {
    let minutes = TimeSavedAnswer::checked(body.minutes)?.minutes();
    let mut tx = state.db.begin(identity.tenant_id).await?;
    if !answer(&mut tx, identity.user_id, id, minutes).await? {
        return Err(DomainError::not_found("Demande introuvable").into());
    }
    tx.commit().await?;
    Ok(Json(RequestFeedback {
        run_id: id,
        minutes: Some(minutes),
    }))
}

async fn list(State(state): State<AppState>, Auth(identity): Auth) -> ApiResult<Json<RunList>> {
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let rows = list_runs(&mut tx, identity.user_id, read_limit(RUN_PAGE)).await?;
    tx.commit().await?;
    let (rows, cut_at) = most_recent(rows, RUN_PAGE);
    let runs = rows
        .iter()
        .map(RunListItem::from_row)
        .collect::<anyhow::Result<_>>()?;
    Ok(Json(RunList { runs, cut_at }))
}

async fn detail(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<RunDetail>> {
    let viewer = state.access.context(identity).await?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let run = get_run(&mut tx, id)
        .await?
        .filter(|r| r.on_behalf_of_user_id == identity.user_id)
        .ok_or_else(|| DomainError::not_found("Demande introuvable"))?;
    let tools = list_tool_invocations(&mut tx, id).await?;
    let approvals = list_approval_views_for_run(&mut tx, id).await?;
    let events = list_run_events(&mut tx, id, 0).await?;
    let sub_runs = list_sub_runs(&mut tx, id).await?;
    tx.commit().await?;

    Ok(Json(RunDetail {
        run: RunView::from_row(&run)?,
        tools: tools
            .iter()
            .map(ToolInvocation::from_row)
            .collect::<anyhow::Result<_>>()?,
        approvals: approvals
            .iter()
            .map(|v| {
                // The run's own requests: never theirs to decide as a
                // manager, nor as anyone's stand-in.
                let decides = can_decide(&viewer, &[], &v.approval, v.requested_for_unit_id);
                Approval::from_view(v, decides, can_withdraw(&viewer, &v.approval))
            })
            .collect::<anyhow::Result<_>>()?,
        events: events.iter().map(Into::into).collect(),
        sub_runs: sub_runs
            .iter()
            .map(RunListItem::from_row)
            .collect::<anyhow::Result<_>>()?,
    }))
}
