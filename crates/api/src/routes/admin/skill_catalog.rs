//! The platform's catalogue of skills (`skill:manage`, company-wide,
//! ADR-233): its packs read with what the company holds of each skill, and
//! a skill added to the company.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use mimorya_db::repositories::skill_catalog::held_skills;

use crate::app::AppState;
use crate::contract::Created;
use crate::contract::admin::{CatalogPackView, SkillCatalog, SkillCatalogAddition};
use crate::http::{ApiResult, Body};
use crate::plugins::Auth;
use crate::services::admin::add_catalog_skill;

const PERMISSION: &str = "skill:manage";

pub async fn show(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<SkillCatalog>> {
    let access = state.access.context(identity).await?;
    access.require_tenant_wide(PERMISSION)?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let held = held_skills(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(SkillCatalog {
        packs: state
            .skill_catalog
            .packs()
            .iter()
            .map(|pack| CatalogPackView::of(pack, &held))
            .collect::<anyhow::Result<_>>()?,
    }))
}

pub async fn add(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<SkillCatalogAddition>,
) -> ApiResult<(StatusCode, Json<Created>)> {
    let access = state.access.context(identity).await?;
    let catalog = &state.skill_catalog;
    let id = add_catalog_skill(&state.db, &access, catalog, &body.pack, &body.skill).await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}
