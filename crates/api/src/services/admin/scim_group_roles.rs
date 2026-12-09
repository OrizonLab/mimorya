//! The roles the company's groups give (ADR-259). An administrator who
//! grants roles on the whole company (`role:manage`) associates a group the
//! identity provider sends through SCIM (ADR-258) with a role on a scope,
//! by the rules of a grant (an administration role on the whole company
//! only, a known role and unit), and removes the association. The group's
//! members hold the role while they are in it, whoever the provider puts
//! there: so a group gives no administration permission its administrator
//! does not hold on the whole company, and nobody changes the roles of a
//! group they are in, as nobody changes their own rights. An association
//! gives its role only to the members a token put there with the power of
//! its maker (`token_given_members`): the others stay members, without it.
//! Audited without the group's name, which may say something of its
//! members.

use std::collections::{BTreeMap, BTreeSet};

use mimorya_core::DomainError;
use mimorya_core::administration::{
    administration_permissions, assignment_problem, group_grant_problem, token_given_members,
    token_requirements,
};
use mimorya_core::authz::{AssignmentScope, AuthorizationEngine};
use mimorya_db::Database;
use mimorya_db::TenantTx;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::roles::get_role;
use mimorya_db::repositories::scim_group_roles::{
    create_group_role, delete_group_role, group_role, group_role_taken, is_group_member,
    member_makers,
};
use mimorya_db::repositories::scim_groups::scim_group;
use serde_json::json;
use uuid::Uuid;

use super::{audit_entry, begin_checked_change, current_tree, holds_company_wide};
use crate::services::AccessContext;

const PERMISSION: &str = "role:manage";

/// Makes the group `group_id` give the role `role_id` on `scope` to each of
/// its members. The association.
pub async fn associate_group_role(
    db: &Database,
    access: &AccessContext,
    group_id: Uuid,
    role_id: Uuid,
    scope: AssignmentScope,
) -> anyhow::Result<Uuid> {
    access.require_tenant_wide(PERMISSION)?;
    let (mut tx, engine) = begin_checked_change(db, access, PERMISSION).await?;
    group_of_others(&mut tx, access, group_id).await?;
    // As stored now: an administrator may have just changed its permissions.
    let Some(role) = get_role(&mut tx, role_id).await? else {
        return Err(DomainError::unknown("Rôle inconnu", "role", role_id).into());
    };
    let tree = current_tree(&mut tx).await?;
    if let AssignmentScope::OrgUnit { org_unit_id, .. } = scope
        && tree.get(org_unit_id).is_none()
    {
        return Err(DomainError::unknown("Unité inconnue", "org_unit", org_unit_id).into());
    }
    if let Some(problem) = assignment_problem(&role.permissions, &scope, &tree) {
        return Err(DomainError::validation(problem).into());
    }
    let given = administration_permissions(&role.permissions);
    refuse_unheld(&mut tx, &engine, access, &given).await?;
    if group_role_taken(&mut tx, group_id, role_id, &scope).await? {
        return Err(DomainError::conflict("Ce groupe donne déjà ce rôle sur ce périmètre").into());
    }
    let (holders, members) = token_holders(&mut tx, &engine, group_id, &given).await?;
    let tenant_id = access.subject.tenant_id;
    let (id, held) =
        create_group_role(&mut tx, tenant_id, group_id, role_id, &scope, &holders).await?;
    append_audit(
        &mut tx,
        audit_entry(access, "scim_group.role_given", "scim_group", group_id).metadata(json!({
            "associationId": id,
            "role": role.key,
            "scope": scope,
            "holders": held,
            "leftOut": members - held,
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}

/// Removes the association `id`: its group's members no longer hold its
/// role through it.
pub async fn dissociate_group_role(
    db: &Database,
    access: &AccessContext,
    id: Uuid,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    let (mut tx, _) = begin_checked_change(db, access, PERMISSION).await?;
    let Some(association) = group_role(&mut tx, id).await? else {
        return Err(DomainError::not_found("Association introuvable").into());
    };
    group_of_others(&mut tx, access, association.group_id).await?;
    delete_group_role(&mut tx, id).await?;
    append_audit(
        &mut tx,
        audit_entry(
            access,
            "scim_group.role_withdrawn",
            "scim_group",
            association.group_id,
        )
        .metadata(json!({
            "associationId": id,
            "role": association.role_key,
            "scope": association.scope(),
            "holders": association.holders,
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Refuses that a group give the administration permissions `given` that
/// the administrator does not hold on the whole company, as stored now
/// (`engine`, read under the administration lock).
pub(super) async fn refuse_unheld(
    tx: &mut TenantTx,
    engine: &AuthorizationEngine,
    access: &AccessContext,
    given: &[&str],
) -> anyhow::Result<()> {
    let held = held_company_wide(tx, engine, access.subject.user_id, given).await?;
    match group_grant_problem(given, |p| held.contains(&p)) {
        Some(problem) => Err(DomainError::forbidden(problem).into()),
        None => Ok(()),
    }
}

/// Which of `permissions` the account `user_id` holds now on the whole
/// company, as stored (`engine`, read under the administration lock).
pub(crate) async fn held_company_wide<'a>(
    tx: &mut TenantTx,
    engine: &AuthorizationEngine,
    user_id: Uuid,
    permissions: &[&'a str],
) -> anyhow::Result<Vec<&'a str>> {
    let mut held = Vec::new();
    for permission in permissions {
        if holds_company_wide(tx, engine, user_id, permission).await? {
            held.push(*permission);
        }
    }
    Ok(held)
}

/// The members of the group `group_id` that a role giving the
/// administration permissions `given` goes to: those a token put there
/// with the power of its maker, as its maker holds now. With how many
/// members the group holds.
async fn token_holders(
    tx: &mut TenantTx,
    engine: &AuthorizationEngine,
    group_id: Uuid,
    given: &[&str],
) -> anyhow::Result<(Vec<Uuid>, i64)> {
    let members = member_makers(tx, group_id).await?;
    let required = token_requirements(given);
    let makers: BTreeSet<Uuid> = members.iter().filter_map(|(_, maker)| *maker).collect();
    let mut held = BTreeMap::new();
    for maker in makers {
        held.insert(
            maker,
            held_company_wide(tx, engine, maker, &required).await?,
        );
    }
    let holders = token_given_members(&members, &required, |maker, permission| {
        held.get(&maker)
            .is_some_and(|permissions| permissions.contains(&permission))
    });
    Ok((holders, i64::try_from(members.len())?))
}

/// The company's group `group_id`, refused when unknown or when the
/// administrator is one of its members: its roles are theirs.
async fn group_of_others(
    tx: &mut TenantTx,
    access: &AccessContext,
    group_id: Uuid,
) -> anyhow::Result<()> {
    if scim_group(tx, group_id).await?.is_none() {
        return Err(DomainError::not_found("Groupe introuvable").into());
    }
    if is_group_member(tx, group_id, access.subject.user_id).await? {
        return Err(DomainError::forbidden(
            "Vous êtes membre de ce groupe : vous ne changez pas ses rôles. Un autre \
             administrateur peut les changer.",
        )
        .into());
    }
    Ok(())
}
