//! The conversations' welcome (ADR-236), for whoever may converse
//! (`agent:use`): the suggestions of the company's active skills added from
//! the catalogue, when the agent may load them for the person (`skill:read`,
//! as a run of theirs on the web checks it). A skill the company wrote
//! suggests nothing.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use mimorya_core::authz::{Actor, WEB_CHANNEL};
use mimorya_db::repositories::skill_catalog::active_catalog_skills;

use crate::app::AppState;
use crate::contract::{Welcome, WelcomeSuggestion};
use crate::http::ApiResult;
use crate::plugins::Auth;
use crate::services::runs::agent_reads_skills;

pub fn routes() -> Router<AppState> {
    Router::new().route("/welcome", get(show))
}

async fn show(State(state): State<AppState>, Auth(identity): Auth) -> ApiResult<Json<Welcome>> {
    let access = state.access.context(identity).await?;
    access.require("agent:use")?;
    let agent = Actor::agent(None).with_channel(WEB_CHANNEL);
    if !agent_reads_skills(&access, &agent) {
        return Ok(Json(Welcome {
            suggestions: Vec::new(),
        }));
    }
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let held = active_catalog_skills(&mut tx).await?;
    tx.commit().await?;
    let held: Vec<(&str, &str)> = held
        .iter()
        .map(|(pack, name)| (pack.as_str(), name.as_str()))
        .collect();
    let suggestions = state
        .skill_catalog
        .suggested(&held)
        .into_iter()
        .map(|skill| WelcomeSuggestion {
            skill: skill.name.clone(),
            text: skill.suggestion.clone(),
        })
        .collect();
    Ok(Json(Welcome { suggestions }))
}
