//! The conversations' welcome (ADR-236), for whoever may converse
//! (`agent:use`): the suggestions of the company's active skills added from
//! the catalogue, which the agent may load for the person (`skill:read`, as
//! a run of theirs checks it). A skill the company wrote suggests nothing.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use mimorya_core::authz::Actor;
use mimorya_db::repositories::skill_catalog::held_skills;

use crate::app::AppState;
use crate::contract::{Welcome, WelcomeSuggestion};
use crate::http::ApiResult;
use crate::plugins::Auth;

pub fn routes() -> Router<AppState> {
    Router::new().route("/welcome", get(show))
}

async fn show(State(state): State<AppState>, Auth(identity): Auth) -> ApiResult<Json<Welcome>> {
    let access = state.access.context(identity).await?;
    access.require("agent:use")?;
    if !access
        .engine
        .has(&access.subject, "skill:read", &Actor::agent(None))
    {
        return Ok(Json(Welcome {
            suggestions: Vec::new(),
        }));
    }
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let held = held_skills(&mut tx).await?;
    tx.commit().await?;
    let active: Vec<(&str, &str)> = held
        .iter()
        .filter(|skill| skill.status == "active")
        .filter_map(|skill| Some((skill.catalog_pack.as_deref()?, skill.name.as_str())))
        .collect();
    let suggestions = state
        .skill_catalog
        .suggested(&active)
        .into_iter()
        .map(|skill| WelcomeSuggestion {
            skill: skill.name.clone(),
            text: skill.suggestion.clone(),
        })
        .collect();
    Ok(Json(Welcome { suggestions }))
}
