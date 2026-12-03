//! The level the company's requests start at (issue #304, ADR-240): read
//! and set by those who manage its access policies.

use axum::Json;
use axum::extract::State;
use mimorya_core::autonomy::OFFERED_LEVELS;

use crate::app::AppState;
use crate::contract::Done;
use crate::contract::admin::{AutonomyUpdate, AutonomyView};
use crate::http::{ApiResult, Body};
use crate::plugins::Auth;
use crate::services::admin::{default_autonomy, set_default_autonomy};

pub async fn show(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<AutonomyView>> {
    let access = state.access.context(identity).await?;
    let level = default_autonomy(&state.db, &access).await?;
    Ok(Json(AutonomyView {
        level: level.into(),
        offered: OFFERED_LEVELS.into_iter().map(Into::into).collect(),
    }))
}

pub async fn update(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<AutonomyUpdate>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    set_default_autonomy(&state.db, &state.access, &access, body.level.into()).await?;
    Ok(Json(Done::OK))
}
