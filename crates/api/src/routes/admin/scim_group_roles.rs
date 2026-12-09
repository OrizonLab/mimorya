//! The groups the company's identity provider sends through SCIM and the
//! roles they give their members (`role:manage`, company-wide, ADR-259):
//! the most recent groups listed with their roles, a group's most recent
//! members with the roles each holds through it (ADR-260), a role given to
//! a group on a scope, and withdrawn.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use mimorya_core::DomainError;
use mimorya_db::repositories::scim_group_roles::{
    GroupRoleRow, group_roles, groups_including, listed_groups, listed_members,
};
use mimorya_db::repositories::scim_groups::scim_group;
use uuid::Uuid;

use crate::app::AppState;
use crate::contract::admin::{
    GroupRoleGrant, GroupRoleView, ScimGroupMemberView, ScimGroupMembers, ScimGroupView, ScimGroups,
};
use crate::contract::{Created, Done, stored_text};
use crate::http::{ApiResult, Body, PathId, iso};
use crate::plugins::Auth;
use crate::services::access::{AccessContext, describe_scope};
use crate::services::admin::{associate_group_role, dissociate_group_role};
use crate::services::listing::{most_recent, read_limit};

/// The groups listed at most.
const LISTED: u32 = 200;

/// The members of a group listed at most.
const LISTED_MEMBERS: u32 = 200;

pub async fn list(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<ScimGroups>> {
    let access = state.access.context(identity).await?;
    access.require_tenant_wide("role:manage")?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let read = listed_groups(&mut tx, read_limit(LISTED)).await?;
    let (groups, cut_at) = most_recent(read, LISTED);
    let ids: Vec<Uuid> = groups.iter().map(|g| g.id).collect();
    let roles = group_roles(&mut tx, &ids).await?;
    let yours = groups_including(&mut tx, identity.user_id, &ids).await?;
    tx.commit().await?;
    let groups = groups
        .into_iter()
        .map(|g| ScimGroupView {
            id: g.id,
            name: g.display_name,
            members: g.members,
            created_at: iso(&g.created_at),
            roles: roles
                .iter()
                .filter(|r| r.group_id == g.id)
                .map(|r| role_view(&access, r))
                .collect(),
            includes_you: yours.contains(&g.id),
        })
        .collect();
    Ok(Json(ScimGroups { groups, cut_at }))
}

pub async fn members(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(group_id): PathId,
) -> ApiResult<Json<ScimGroupMembers>> {
    let access = state.access.context(identity).await?;
    // Names and addresses, as the directory shows them.
    access.require("user:read")?;
    access.require_tenant_wide("role:manage")?;
    let mut tx = state.db.begin(identity.tenant_id).await?;
    if scim_group(&mut tx, group_id).await?.is_none() {
        return Err(DomainError::not_found("Groupe introuvable").into());
    }
    let read = listed_members(&mut tx, group_id, read_limit(LISTED_MEMBERS)).await?;
    tx.commit().await?;
    let (read, cut_at) = most_recent(read, LISTED_MEMBERS);
    let members = read
        .into_iter()
        .map(|m| {
            Ok(ScimGroupMemberView {
                id: m.user_id,
                display_name: m.display_name,
                email: m.email,
                status: stored_text("account status", &m.status)?,
                roles: m.roles,
            })
        })
        .collect::<anyhow::Result<_>>()?;
    Ok(Json(ScimGroupMembers { members, cut_at }))
}

fn role_view(access: &AccessContext, r: &GroupRoleRow) -> GroupRoleView {
    let scope = r.scope();
    GroupRoleView {
        id: r.id,
        role_id: r.role_id,
        role_name: r.role_name.clone(),
        label: format!(
            "{} — {}",
            r.role_name,
            describe_scope(&scope, access.org_tree())
        ),
        scope: (&scope).into(),
        holders: r.holders,
    }
}

pub async fn give(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(group_id): PathId,
    Body(body): Body<GroupRoleGrant>,
) -> ApiResult<(StatusCode, Json<Created>)> {
    let access = state.access.context(identity).await?;
    let id = associate_group_role(
        &state.db,
        &access,
        group_id,
        body.role_id,
        body.scope.into(),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

pub async fn withdraw(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    dissociate_group_role(&state.db, &access, id).await?;
    Ok(Json(Done::OK))
}
