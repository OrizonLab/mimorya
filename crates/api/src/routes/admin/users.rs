//! The user directory (`user:read`) and account management (`user:manage`,
//! company-wide): a new account gets an invitation link (ADR-027), e-mailed
//! or shown once; a password is reset by an e-mailed link (ADR-029) or a
//! temporary password shown once; a second factor is reset (ADR-202).
//! Emails, logins, rights and whether a second factor is on are only shown
//! to administrators. A disabled account is erased, its address typed again
//! (`user:erase`, ADR-189).

use std::collections::{HashMap, HashSet};

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::CACHE_CONTROL;
use mimorya_core::account_erasure::erasable_status;
use mimorya_db::repositories::invitations::pending_invitations;
use mimorya_db::repositories::role_assignments::{RoleAssignmentRow, list_role_assignments};
use mimorya_db::repositories::second_factors::second_factor_holders;
use mimorya_db::repositories::users::list_users;

use super::connectors::admin;
use crate::app::AppState;
use crate::contract::Done;
use crate::contract::admin::{
    AccountErasure, AccountUpdate, Assignment, Directory, DirectoryRights, DirectoryUser,
    ErasedAccount, InvitationIssued, NewAccount, ResetLinkSent, StatusChange, TemporaryPassword,
    UserCreated,
};
use crate::contract::stored_text;
use crate::http::{ApiResult, Body, PathId, iso};
use crate::plugins::Auth;
use crate::services::access::{AccessContext, describe_scope};
use crate::services::admin::{
    LinkSender, NewUserInput, UserChanges, create_user, erase_account, issue_invitation,
    reset_password, reset_second_factor, send_reset_link, update_user,
};
use crate::services::permission_catalog::permission_catalog;

pub async fn list(
    State(state): State<AppState>,
    Auth(identity): Auth,
) -> ApiResult<Json<Directory>> {
    let access = state.access.context(identity).await?;
    access.require("user:read")?;
    let manage_users = access.require_tenant_wide("user:manage").is_ok();
    let manage_roles = access.require_tenant_wide("role:manage").is_ok();
    let erase = access.require_tenant_wide("user:erase").is_ok();
    let mut tx = state.db.begin(identity.tenant_id).await?;
    let users = list_users(&mut tx).await?;
    let assignments = if manage_roles {
        list_role_assignments(&mut tx).await?
    } else {
        Vec::new()
    };
    let (invitations, second_factors) = if manage_users {
        let holders: HashSet<_> = second_factor_holders(&mut tx).await?.into_iter().collect();
        (pending_invitations(&mut tx).await?, holders)
    } else {
        (HashMap::new(), HashSet::new())
    };
    tx.commit().await?;

    let tree = access.org_tree();
    let users = users
        .iter()
        .map(|u| {
            let admin = manage_users || manage_roles;
            let own: Vec<&RoleAssignmentRow> =
                assignments.iter().filter(|a| a.user_id == u.id).collect();
            Ok(DirectoryUser {
                id: u.id,
                display_name: u.display_name.clone(),
                job_title: u.job_title.clone(),
                status: stored_text("account status", &u.status)?,
                org_unit: u.primary_unit_id.map(|unit| tree.path_label(unit)),
                // Who erases a disabled account types its address again
                // (ADR-190): that one's alone.
                email: (admin || (erase && erasable_status(&u.status))).then(|| u.email.clone()),
                last_login_at: admin.then(|| u.last_login_at.as_ref().map(iso)),
                org_unit_id: admin.then_some(u.primary_unit_id),
                clearance: admin
                    .then(|| stored_text("account clearance", &u.clearance))
                    .transpose()?,
                // Only to those who set them (ADR-023).
                attributes: manage_users.then(|| u.attributes.clone()),
                invitation_expires_at: manage_users.then(|| invitations.get(&u.id).map(iso)),
                second_factor: manage_users.then(|| second_factors.contains(&u.id)),
                grants: manage_roles.then(|| own.iter().map(|a| grant_label(&access, a)).collect()),
                assignments: manage_roles
                    .then(|| own.iter().map(|a| assignment_view(&access, a)).collect()),
                erasable: erase.then(|| erasable_status(&u.status)),
            })
        })
        .collect::<anyhow::Result<_>>()?;
    Ok(Json(Directory {
        users,
        can_manage: DirectoryRights {
            users: manage_users,
            roles: manage_roles,
            erase,
        },
        email_enabled: state.mailer.is_some(),
    }))
}

fn grant_label(access: &AccessContext, a: &RoleAssignmentRow) -> String {
    let label = format!(
        "{} — {}",
        a.role_name,
        describe_scope(&a.scope(), access.org_tree())
    );
    // A role a group gives goes with the group (ADR-259): say which.
    match &a.scim_group_name {
        Some(group) => format!("{label} (groupe « {group} »)"),
        None => label,
    }
}

fn assignment_view(access: &AccessContext, a: &RoleAssignmentRow) -> Assignment {
    Assignment {
        id: a.id,
        role_id: a.role_id,
        role_name: a.role_name.clone(),
        scope: (&a.scope()).into(),
        label: grant_label(access, a),
        expires_at: a.expires_at.as_ref().map(iso),
        scim_group_id: a.scim_group_id,
    }
}

/// Responses carrying a temporary password or an invitation link are never
/// stored by a cache.
type Secret<T> = ([(axum::http::HeaderName, &'static str); 1], Json<T>);

fn secret<T>(body: T) -> Secret<T> {
    ([(CACHE_CONTROL, "no-store")], Json(body))
}

pub async fn create(
    State(state): State<AppState>,
    Auth(identity): Auth,
    Body(body): Body<NewAccount>,
) -> ApiResult<(StatusCode, Secret<UserCreated>)> {
    let access = state.access.context(identity).await?;
    let input = NewUserInput {
        email: body.email,
        display_name: body.display_name,
        job_title: body.job_title.filter(|t| !t.is_empty()),
        org_unit_id: body.org_unit_id,
        clearance: body.clearance.map(Into::into).unwrap_or_default(),
    };
    let id = create_user(&state.db, &access, input).await?;
    let invitation = issue_invitation(&link_sender(&state), &access, id).await?;
    Ok((
        StatusCode::CREATED,
        secret(UserCreated {
            id,
            invitation: (&invitation).into(),
        }),
    ))
}

/// A new link for an account that never chose its password; the former
/// one stops working.
pub async fn invite(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Secret<InvitationIssued>> {
    let access = state.access.context(identity).await?;
    let invitation = issue_invitation(&link_sender(&state), &access, id).await?;
    Ok(secret(InvitationIssued {
        invitation: (&invitation).into(),
    }))
}

pub(super) fn link_sender(state: &AppState) -> LinkSender<'_> {
    LinkSender {
        db: &state.db,
        accounts: &state.access,
        mailer: state.mailer.as_deref(),
        web_origin: &state.config.web_origin,
        product: &state.config.brand.names.product,
    }
}

pub async fn update(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<AccountUpdate>,
) -> ApiResult<Json<Done>> {
    if body
        .job_title
        .as_ref()
        .and_then(Option::as_ref)
        .is_some_and(|t| t.chars().count() > 120)
    {
        return Err(crate::http::ApiError::invalid(vec![
            "jobTitle : longueur maximale 120".into(),
        ]));
    }
    let access = state.access.context(identity).await?;
    let changes = UserChanges {
        display_name: body.display_name,
        job_title: body.job_title,
        org_unit_id: body.org_unit_id,
        clearance: body.clearance.map(Into::into),
        active: body.status.map(|s| s == StatusChange::Active),
        attributes: body.attributes,
    };
    let (store, catalog) = (state.secret_store(), permission_catalog());
    update_user(&admin(&state, &store, &catalog), &access, id, changes).await?;
    Ok(Json(Done::OK))
}

pub async fn reset(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Secret<TemporaryPassword>> {
    let access = state.access.context(identity).await?;
    let password = reset_password(&state.db, &state.access, &access, id).await?;
    Ok(secret(TemporaryPassword {
        temporary_password: password,
    }))
}

/// Resets the account's second factor (ADR-202): its sessions close, its
/// next sign-in enrols again where the company requires one.
pub async fn reset_second_factor_of(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<Done>> {
    let access = state.access.context(identity).await?;
    reset_second_factor(&state.db, &access, id).await?;
    Ok(Json(Done::OK))
}

/// A reset link e-mailed to the account (ADR-029); the administrator never
/// sees it.
pub async fn send_link(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
) -> ApiResult<Json<ResetLinkSent>> {
    let access = state.access.context(identity).await?;
    let expires_at = send_reset_link(&link_sender(&state), &access, id).await?;
    Ok(Json(ResetLinkSent {
        expires_at: iso(&expires_at),
    }))
}

/// Erases a disabled account and what the platform keeps on the person
/// (ADR-189); what went, by its counts.
pub async fn erase(
    State(state): State<AppState>,
    Auth(identity): Auth,
    PathId(id): PathId,
    Body(body): Body<AccountErasure>,
) -> ApiResult<Json<ErasedAccount>> {
    let access = state.access.context(identity).await?;
    let (store, catalog) = (state.secret_store(), permission_catalog());
    let admin = admin(&state, &store, &catalog);
    let erased = erase_account(&admin, &access, id, &body.confirm_email).await?;
    Ok(Json(ErasedAccount {
        conversations: erased.conversations,
        messages: erased.messages,
        memories: erased.memories,
        runs: erased.runs,
    }))
}
