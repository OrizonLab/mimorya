//! The administration's « Mise en route » (ADR-237): the steps of the
//! company's start its reader takes, and which are done.

use axum::Json;
use axum::extract::State;
use mimorya_core::getting_started::GettingStartedStep;

use crate::app::AppState;
use crate::contract::admin::{GettingStarted, GettingStartedItem, GettingStartedStepView};
use crate::http::ApiResult;
use crate::plugins::Auth;
use crate::services::admin::getting_started;

pub async fn show(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<GettingStarted>> {
    let access = state.access.context(identity).await?;
    let steps = getting_started(&state.db, &state.llm, &access).await?;
    Ok(Json(GettingStarted {
        steps: steps
            .into_iter()
            .map(|(step, done)| GettingStartedItem {
                step: view(step),
                done,
            })
            .collect(),
    }))
}

fn view(step: GettingStartedStep) -> GettingStartedStepView {
    match step {
        GettingStartedStep::Model => GettingStartedStepView::Model,
        GettingStartedStep::Organization => GettingStartedStepView::Organization,
        GettingStartedStep::Accounts => GettingStartedStepView::Accounts,
        GettingStartedStep::SecondAdministrator => GettingStartedStepView::SecondAdministrator,
        GettingStartedStep::Skills => GettingStartedStepView::Skills,
        GettingStartedStep::Connectors => GettingStartedStepView::Connectors,
    }
}
