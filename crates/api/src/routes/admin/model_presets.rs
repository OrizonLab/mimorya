//! The company's model presets (`settings:manage`, company-wide, ADR-230):
//! read with the one its settings match, or applied.

use axum::Json;
use axum::extract::State;

use crate::app::AppState;
use crate::contract::Done;
use crate::contract::admin::{ModelPresetChoice, ModelPresetsView};
use crate::http::{ApiResult, Body};
use crate::plugins::Auth;
use crate::services::admin::{apply_model_preset, company_model_presets};

pub async fn show(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<ModelPresetsView>> {
    let access = state.access.context(identity).await?;
    Ok(Json(
        company_model_presets(&state.db, &state.llm, &access).await?,
    ))
}

pub async fn apply(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<ModelPresetChoice>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    apply_model_preset(&state.db, &state.llm, &access, &body).await?;
    Ok(Json(Done::OK))
}
