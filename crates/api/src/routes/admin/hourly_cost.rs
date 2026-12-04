//! The company's average loaded hourly cost (ADR-245), which turns the
//! hours its requests save into euros: read and set by those who manage its
//! settings.

use axum::Json;
use axum::extract::State;
use mimorya_core::time_saved::{MAX_HOURLY_COST_EUROS, MIN_HOURLY_COST_EUROS};

use crate::app::AppState;
use crate::contract::Done;
use crate::contract::admin::{HourlyCostUpdate, HourlyCostView};
use crate::http::{ApiResult, Body};
use crate::plugins::Auth;
use crate::services::admin::{hourly_cost, set_hourly_cost};

pub async fn show(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<HourlyCostView>> {
    let access = state.access.context(identity).await?;
    let euros = hourly_cost(&state.db, &access).await?;
    Ok(Json(HourlyCostView {
        euros,
        min: MIN_HOURLY_COST_EUROS,
        max: MAX_HOURLY_COST_EUROS,
    }))
}

pub async fn update(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<HourlyCostUpdate>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    set_hourly_cost(&state.db, &access, body.euros).await?;
    Ok(Json(Done::OK))
}
