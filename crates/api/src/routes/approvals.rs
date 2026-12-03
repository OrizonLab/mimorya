//! Approval requests made for the signed-in user or that they decide as a
//! manager (ADR-059), or as an absent manager's stand-in (ADR-071), and
//! their decisions.

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use mimorya_db::repositories::approval_delegations::standing_in_for;
use mimorya_db::repositories::approval_views::{get_approval_view, list_approval_views_for_user};
use mimorya_db::repositories::approvals::APPROVAL_STATUSES;
use serde::Deserialize;
use validator::Validate;

use crate::app::AppState;
use crate::contract::{Approval, ApprovalDecided, ApprovalList, ApprovalVerdict};
use crate::http::{ApiResult, Body, PathId, Query};
use crate::plugins::Auth;
use crate::services::listing::ShownPages;
use crate::services::runs::{DecisionInput, can_decide, can_withdraw, shown_to};

/// The requests listed, those awaiting a decision first, then the latest
/// (ADR-238).
const APPROVAL_PAGE: u32 = 100;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/approvals", get(list))
        .route("/approvals/{id}/decision", post(decide))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum StatusFilter {
    #[default]
    Pending,
    All,
}

#[derive(Deserialize, Validate)]
struct ListQuery {
    #[serde(default)]
    status: StatusFilter,
}

async fn list(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Query(query): Query<ListQuery>,
) -> ApiResult<Json<ApprovalList>> {
    let statuses: &[&str] = match query.status {
        StatusFilter::Pending => &["pending"],
        StatusFilter::All => &APPROVAL_STATUSES,
    };
    let viewer = state.access.context(identity).await?;
    // Pages read on one snapshot: none shifts between them.
    let mut tx = state.db.begin_snapshot(identity.tenant_id).await?;
    let absent = standing_in_for(&mut tx, identity.user_id, Utc::now()).await?;
    let mut pages = ShownPages::new(APPROVAL_PAGE);
    while let Some((offset, count)) = pages.next() {
        let user = identity.user_id;
        let views =
            list_approval_views_for_user(&mut tx, user, &absent, statuses, count, offset).await?;
        // Those the user may no longer see count neither in the cut nor in
        // what is listed.
        pages.take(views, |v| {
            shown_to(&viewer, &absent, &v.approval, v.requested_for_unit_id)
        });
    }
    tx.commit().await?;
    let (views, cut_at) = pages.listed();
    Ok(Json(ApprovalList {
        approvals: views
            .iter()
            .map(|v| {
                let decides = can_decide(&viewer, &absent, &v.approval, v.requested_for_unit_id);
                Approval::from_view(v, decides, can_withdraw(&viewer, &v.approval))
            })
            .collect::<anyhow::Result<_>>()?,
        cut_at,
    }))
}

async fn decide(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<ApprovalVerdict>,
) -> ApiResult<Json<ApprovalDecided>> {
    let result = state
        .runs
        .decide(
            identity,
            DecisionInput {
                approval_id: id,
                approved: body.approved,
                comment: body.comment.filter(|c| !c.is_empty()),
                gateway: None,
            },
        )
        .await?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let decided = get_approval_view(&mut tx, result.approval.id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("approval decided then gone"))?;
    tx.commit().await?;
    Ok(Json(ApprovalDecided {
        approval: Approval::from_view(&decided, false, false)?,
        resumed: result.resumed,
    }))
}
