//! The company's skills (`skill:manage`, company-wide, ADR-052): the list, a
//! skill with its versions and evaluation cases (ADR-103), and their
//! changes, the agent's proposals turned down among them (ADR-100). Every member reads the active
//! skills through the agent (`skill:read`); these screens are their managers'.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use mimorya_core::DomainError;
use mimorya_db::repositories::skill_eval_cases::list_eval_cases;
use mimorya_db::repositories::skills::{get_skill, list_skill_versions, list_skills};

use crate::app::AppState;
use crate::contract::admin::{
    NewSkill, NewSkillVersion, SkillActivation, SkillDetail, SkillEvalCaseView, SkillList,
    SkillRejection, SkillTimeSaved, SkillUpdate, SkillVersionCreated, SkillVersionView, SkillView,
};
use crate::contract::{Created, Done};
use crate::http::{ApiResult, Body, PathId};
use crate::plugins::Auth;
use crate::services::admin::{
    SkillInput, VersionInput, activate_skill, add_skill_version, create_skill, delete_skill,
    reject_skill_proposal, retire_skill, set_skill_time, update_skill,
};

const PERMISSION: &str = "skill:manage";

pub async fn list(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<SkillList>> {
    let access = state.access.context(identity).await?;
    access.require_tenant_wide(PERMISSION)?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let skills = list_skills(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(SkillList {
        skills: skills
            .iter()
            .map(SkillView::from_row)
            .collect::<anyhow::Result<_>>()?,
    }))
}

pub async fn show(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<SkillDetail>> {
    let access = state.access.context(identity).await?;
    access.require_tenant_wide(PERMISSION)?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let skill = get_skill(&mut tx, id)
        .await?
        .ok_or_else(|| DomainError::not_found("Compétence introuvable"))?;
    let versions = list_skill_versions(&mut tx, id).await?;
    let cases = list_eval_cases(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(SkillDetail {
        skill: SkillView::from_row(&skill)?,
        versions: versions
            .iter()
            .map(SkillVersionView::from_row)
            .collect::<anyhow::Result<_>>()?,
        cases: cases.iter().map(SkillEvalCaseView::from_row).collect(),
    }))
}

pub async fn create(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<NewSkill>,
) -> ApiResult<(StatusCode, Json<Created>)> {
    let access = state.access.context(identity).await?;
    let input = SkillInput {
        name: body.name,
        description: body.description,
        content: body.content,
        changelog: body.changelog.unwrap_or_default(),
        quality_criteria: body.quality_criteria,
        model_escalation: body.model_escalation.unwrap_or(false),
    };
    let id = create_skill(&state.db, &access, input).await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

pub async fn update(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<SkillUpdate>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    update_skill(&state.db, &access, id, body.description).await?;
    Ok(Json(Done::OK))
}

/// The time one use of the skill is estimated to save (ADR-245).
pub async fn time_saved(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<SkillTimeSaved>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    set_skill_time(&state.db, &access, id, body.minutes_saved).await?;
    Ok(Json(Done::OK))
}

pub async fn remove(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    delete_skill(&state.db, &access, id).await?;
    Ok(Json(Done::OK))
}

pub async fn add_version(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<NewSkillVersion>,
) -> ApiResult<(StatusCode, Json<SkillVersionCreated>)> {
    let access = state.access.context(identity).await?;
    let version = VersionInput {
        content: body.content,
        changelog: body.changelog.unwrap_or_default(),
        quality_criteria: body.quality_criteria,
        model_escalation: body.model_escalation,
    };
    let version = add_skill_version(&state.db, &access, id, version).await?;
    Ok((StatusCode::CREATED, Json(SkillVersionCreated { version })))
}

pub async fn activate(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<SkillActivation>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    let confirmed = body.confirmed.unwrap_or(false);
    activate_skill(&state.db, &access, id, body.version, confirmed).await?;
    Ok(Json(Done::OK))
}

pub async fn retire(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    retire_skill(&state.db, &access, id).await?;
    Ok(Json(Done::OK))
}

/// Turns down a proposal of the agent's (ADR-100).
pub async fn reject(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<SkillRejection>,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    reject_skill_proposal(&state.db, &access, id, body.version).await?;
    Ok(Json(Done::OK))
}
