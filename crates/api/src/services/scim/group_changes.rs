//! The company's groups as its identity provider changes and deletes them
//! through SCIM (ADR-258), once the token is read: a replacement (`PUT`) or
//! a patch (`PATCH`) renames the group, under a name no other group of the
//! company holds, gives or takes away the provider's identifier, and adds,
//! removes or replaces its members in the order of the operations; an
//! account added must be one SCIM sees, an account removed need not. A
//! deletion (`DELETE`) deletes the group and its members. A member added
//! holds the roles the group gives when the token may make it hold them,
//! and is a member without them otherwise, never refused (ADR-259,
//! ADR-261); a member removed loses them. Each change is audited by the
//! platform (`system`), naming the token, the accounts added and removed,
//! those left out of the roles and why, and how many assignments of roles
//! that gave and took away.

use std::collections::BTreeSet;

use mimorya_core::scim::{
    GroupChanges, MemberChange, UNKNOWN_MEMBER, group_patch, group_replacement,
};
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::scim_group_roles::given_assignments;
use mimorya_db::repositories::scim_groups::{
    ScimGroupRow, add_group_members, delete_scim_group, group_external_id_taken, group_member_ids,
    group_name_taken, remove_group_members, scim_group, update_scim_group,
};
use mimorya_db::{Database, TenantTx};
use serde_json::{Value, json};
use uuid::Uuid;

use super::caller::{ScimCaller, open, refuse};
use super::changes::refused;
use super::group_grants::{added_members, maker_of};
use super::groups::{all_seen, audited, shown};
use crate::contract::{ScimGroup, scim_group_fields, scim_operations};
use crate::http::scim::{ScimError, ScimResult};

/// Replaces the group `id` by what `body` sends, as read at `base`.
pub async fn replace_scim_group(
    db: &Database,
    secret: Option<&str>,
    id: Option<Uuid>,
    body: ScimResult<Value>,
    base: &str,
) -> ScimResult<ScimGroup> {
    let (caller, tx) = open(db, secret).await?;
    let read = body.and_then(|body| {
        let fields = scim_group_fields(&body).map_err(ScimError::invalid_value)?;
        group_replacement(fields).map_err(refused)
    });
    match read {
        Ok(changes) => change(caller, tx, id, changes, base).await,
        Err(error) => refuse(tx, error).await,
    }
}

/// Applies to the group `id` the operations `body` sends, as read at
/// `base`.
pub async fn patch_scim_group(
    db: &Database,
    secret: Option<&str>,
    id: Option<Uuid>,
    body: ScimResult<Value>,
    base: &str,
) -> ScimResult<ScimGroup> {
    let (caller, tx) = open(db, secret).await?;
    let read = body.and_then(|body| {
        let operations = scim_operations(&body).map_err(ScimError::invalid_syntax)?;
        group_patch(operations).map_err(refused)
    });
    match read {
        Ok(changes) => change(caller, tx, id, changes, base).await,
        Err(error) => refuse(tx, error).await,
    }
}

/// Deletes the group `id` and its members.
pub async fn remove_scim_group(
    db: &Database,
    secret: Option<&str>,
    id: Option<Uuid>,
) -> ScimResult<()> {
    let (caller, mut tx) = open(db, secret).await?;
    // After the token's row, as every change of the company's (ADR-183).
    tx.lock_administration().await?;
    let Some(row) = found(&mut tx, id).await? else {
        return refuse(tx, ScimError::no_group()).await;
    };
    let removed: Vec<Uuid> = group_member_ids(&mut tx, row.id).await?;
    let taken = given_assignments(&mut tx, row.id, &removed).await?;
    delete_scim_group(&mut tx, row.id).await?;
    let removed: BTreeSet<Uuid> = removed.into_iter().collect();
    let details = json!({ "removed": removed, "assignmentsTaken": taken });
    append_audit(
        &mut tx,
        audited(&caller, "scim_group.deleted", row.id, details),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Applies `changes` to the group `id`, in the transaction `tx` the
/// caller's token opened.
async fn change(
    caller: ScimCaller,
    mut tx: TenantTx,
    id: Option<Uuid>,
    changes: GroupChanges,
    base: &str,
) -> ScimResult<ScimGroup> {
    tx.lock_administration().await?;
    let Some(row) = found(&mut tx, id).await? else {
        return refuse(tx, ScimError::no_group()).await;
    };
    if let Some(problem) = refusal(&mut tx, &row, &changes).await? {
        return refuse(tx, problem).await;
    }
    let current: BTreeSet<Uuid> = group_member_ids(&mut tx, row.id)
        .await?
        .into_iter()
        .collect();
    let members = members_after(&current, &changes.members);
    let added: Vec<Uuid> = members.difference(&current).copied().collect();
    let removed: Vec<Uuid> = current.difference(&members).copied().collect();
    if !all_seen(&mut tx, &added).await? {
        return refuse(tx, ScimError::invalid_value(UNKNOWN_MEMBER)).await;
    }
    let maker = maker_of(&mut tx, &caller).await?;
    let receiving = added_members(&mut tx, maker, row.id, &added).await?;
    let mut changed = changed(&row, &changes);
    if !added.is_empty() || !removed.is_empty() {
        changed.push("members");
    }
    if changed.is_empty() {
        // Nothing kept changes: the group is as it was, its last change and
        // the audit untouched; the token's use is noted.
        let mut shown = shown(&mut tx, &[row], false, base).await?;
        tx.commit().await?;
        return shown
            .pop()
            .ok_or_else(|| anyhow::anyhow!("group read but not shown").into());
    }
    let external_id = changes.external_id.as_ref().map(Option::as_deref);
    update_scim_group(
        &mut tx,
        row.id,
        changes.display_name.as_deref(),
        external_id,
    )
    .await?;
    let taken = given_assignments(&mut tx, row.id, &removed).await?;
    let given_to = &receiving.given;
    let given =
        add_group_members(&mut tx, caller.tenant_id, row.id, &added, given_to, maker).await?;
    remove_group_members(&mut tx, row.id, &removed).await?;
    let mut details = json!({
        "changed": changed,
        "added": added,
        "removed": removed,
        "assignmentsGiven": given,
        "assignmentsTaken": taken,
    });
    if !receiving.left_out.is_empty() {
        details["leftOut"] = json!(receiving.left_out);
    }
    let mut entry = audited(&caller, "scim_group.updated", row.id, details);
    // Why some are left out, where the audit tab shows it.
    if let Some(reason) = receiving.reason {
        entry = entry.reason(reason);
    }
    append_audit(&mut tx, entry).await?;
    let row = scim_group(&mut tx, row.id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("group changed but not read back"))?;
    let mut shown = shown(&mut tx, &[row], false, base).await?;
    tx.commit().await?;
    shown
        .pop()
        .ok_or_else(|| anyhow::anyhow!("group changed but not shown").into())
}

/// The members once `member_changes` are made to `current`, in their order.
fn members_after(current: &BTreeSet<Uuid>, member_changes: &[MemberChange]) -> BTreeSet<Uuid> {
    let mut members = current.clone();
    for change in member_changes {
        match change {
            MemberChange::Add(ids) => members.extend(ids.iter().copied()),
            MemberChange::Remove(ids) => {
                for id in ids {
                    members.remove(id);
                }
            }
            MemberChange::Replace(ids) => members = ids.iter().copied().collect(),
        }
    }
    members
}

/// The company's group `id`.
async fn found(tx: &mut TenantTx, id: Option<Uuid>) -> ScimResult<Option<ScimGroupRow>> {
    Ok(match id {
        Some(id) => scim_group(tx, id).await?,
        None => None,
    })
}

/// Why `changes` cannot be made to the group `row`, if they cannot: its
/// name and the provider's identifier are one group's only.
async fn refusal(
    tx: &mut TenantTx,
    row: &ScimGroupRow,
    changes: &GroupChanges,
) -> ScimResult<Option<ScimError>> {
    if let Some(name) = &changes.display_name
        && group_name_taken(tx, row.id, name).await?
    {
        return Ok(Some(ScimError::uniqueness(
            "Ce displayName est déjà celui d’un autre groupe",
        )));
    }
    if let Some(Some(external_id)) = &changes.external_id
        && group_external_id_taken(tx, row.id, external_id).await?
    {
        return Ok(Some(ScimError::uniqueness(
            "Cet externalId est déjà celui d’un autre groupe",
        )));
    }
    Ok(None)
}

/// The attributes `changes` give the group `row` another value, as SCIM
/// names them; never their values.
fn changed(row: &ScimGroupRow, changes: &GroupChanges) -> Vec<&'static str> {
    let name = changes.display_name.as_ref();
    let external_id = changes.external_id.as_ref();
    [
        ("displayName", name.is_some_and(|n| *n != row.display_name)),
        (
            "externalId",
            external_id.is_some_and(|e| *e != row.external_id),
        ),
    ]
    .into_iter()
    .filter_map(|(name, set)| set.then_some(name))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_the_member_changes_in_their_order() {
        let [lea, marc, paul] = [Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3)];
        let current = BTreeSet::from([lea, marc]);
        let after = members_after(
            &current,
            &[
                MemberChange::Add(vec![paul]),
                MemberChange::Remove(vec![lea, Uuid::from_u128(9)]),
            ],
        );
        assert_eq!(after, BTreeSet::from([marc, paul]));
        let replaced = members_after(
            &current,
            &[
                MemberChange::Replace(vec![paul]),
                MemberChange::Add(vec![lea]),
                MemberChange::Replace(Vec::new()),
                MemberChange::Add(vec![marc]),
            ],
        );
        assert_eq!(replaced, BTreeSet::from([marc]));
    }
}
