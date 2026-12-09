//! The company's groups as its identity provider reads and creates them
//! through SCIM (ADR-258). It reads every group of the company, page by
//! page in the order they were made, or the one its filter names (its name,
//! compared without case, or its own identifier of it), or one by its
//! identifier, each with its members unless it leaves them out
//! (`excludedAttributes=members`, as Entra ID asks); a group of another
//! company is not there. It creates a group under a name no other group of
//! the company holds, its members accounts SCIM sees: an account of
//! another company, or one it removed, is refused as unknown. A group
//! grants nothing at this step. The creation is audited by the platform
//! (`system`), naming the token and the members, never its secret.

use std::collections::HashMap;

use mimorya_core::scim::{GroupFilter, UNKNOWN_MEMBER, parse_group_filter, read_new_group};
use mimorya_db::Database;
use mimorya_db::TenantTx;
use mimorya_db::repositories::audit::{AuditEntry, append_audit};
use mimorya_db::repositories::scim_groups::{
    ScimGroupRow, ScimMemberRow, add_group_members, count_scim_groups, create_scim_group,
    group_members, scim_group, scim_group_by_external_id, scim_group_by_name, scim_groups_page,
};
use mimorya_db::repositories::scim_users::scim_visible_accounts;
use serde_json::{Value, json};
use uuid::Uuid;

use super::caller::{ScimCaller, open, refuse};
use super::group_grants::maker_of;
use super::users::ScimPage;
use crate::contract::{SCIM_LIST_SCHEMA, ScimGroup, ScimGroupList, scim_group_fields};
use crate::http::scim::{ScimError, ScimResult};

/// Whether `excluded` (`excludedAttributes`, comma separated) leaves the
/// members out.
pub fn without_members(excluded: Option<&str>) -> bool {
    excluded.is_some_and(|excluded| {
        excluded
            .split(',')
            .map(str::trim)
            .any(|attribute| attribute.eq_ignore_ascii_case("members"))
    })
}

/// The page of the company's groups `page` asks for, as read at `base`.
pub async fn list_scim_groups(
    db: &Database,
    secret: Option<&str>,
    page: ScimPage,
    base: &str,
) -> ScimResult<ScimGroupList> {
    let (_, mut tx) = open(db, secret).await?;
    let (start, count) = match page.bounds() {
        Ok(bounds) => bounds,
        Err(refused) => return refuse(tx, refused).await,
    };
    let filter = match page.filter.as_deref().map(parse_group_filter).transpose() {
        Ok(filter) => filter,
        Err(problem) => return refuse(tx, ScimError::invalid_filter(problem)).await,
    };
    let (total, rows) = match filter {
        None => {
            let total = count_scim_groups(&mut tx).await?;
            (total, scim_groups_page(&mut tx, start - 1, count).await?)
        }
        Some(filter) => {
            let found = match &filter {
                GroupFilter::DisplayName(name) => scim_group_by_name(&mut tx, name).await?,
                GroupFilter::ExternalId(id) => scim_group_by_external_id(&mut tx, id).await?,
            };
            let total = i64::from(found.is_some());
            let shown = found.filter(|_| start == 1 && count > 0);
            (total, shown.into_iter().collect())
        }
    };
    let without = without_members(page.excluded_attributes.as_deref());
    let resources = shown(&mut tx, &rows, without, base).await?;
    tx.commit().await?;
    Ok(ScimGroupList {
        schemas: vec![SCIM_LIST_SCHEMA.into()],
        total_results: total,
        start_index: start,
        items_per_page: resources.len() as i64,
        resources,
    })
}

/// The company's group `id`, as read at `base`, its members unless
/// `without_members`.
pub async fn read_scim_group(
    db: &Database,
    secret: Option<&str>,
    id: Option<Uuid>,
    without_members: bool,
    base: &str,
) -> ScimResult<ScimGroup> {
    let (_, mut tx) = open(db, secret).await?;
    let found = match id {
        Some(id) => scim_group(&mut tx, id).await?,
        None => None,
    };
    let Some(row) = found else {
        return refuse(tx, ScimError::no_group()).await;
    };
    let mut shown = shown(&mut tx, &[row], without_members, base).await?;
    tx.commit().await?;
    shown
        .pop()
        .ok_or_else(|| anyhow::anyhow!("group read but not shown").into())
}

/// Creates the group `body` describes, as read at `base`; a body that could
/// not be read is refused once the token is.
pub async fn add_scim_group(
    db: &Database,
    secret: Option<&str>,
    body: ScimResult<Value>,
    base: &str,
) -> ScimResult<ScimGroup> {
    let (caller, mut tx) = open(db, secret).await?;
    let body = match body {
        Ok(body) => body,
        Err(refused) => return refuse(tx, refused).await,
    };
    let new = match scim_group_fields(&body).and_then(read_new_group) {
        Ok(new) => new,
        Err(problem) => return refuse(tx, ScimError::invalid_value(problem)).await,
    };
    // As an administrator's change: two creations at once see each other.
    tx.lock_administration().await?;
    if !all_seen(&mut tx, &new.members).await? {
        return refuse(tx, ScimError::invalid_value(UNKNOWN_MEMBER)).await;
    }
    let created = create_scim_group(
        &mut tx,
        caller.tenant_id,
        &new.display_name,
        new.external_id.as_deref(),
    )
    .await?;
    let Some(group_id) = created else {
        let taken = scim_group_by_name(&mut tx, &new.display_name).await?;
        let refused = match taken {
            Some(_) => ScimError::uniqueness("Ce displayName est déjà celui d’un autre groupe"),
            None => ScimError::uniqueness("Cet externalId est déjà celui d’un autre groupe"),
        };
        return refuse(tx, refused).await;
    };
    let maker = maker_of(&mut tx, &caller).await?;
    // A new group gives no role yet: nobody receives one through it.
    let members = &new.members;
    add_group_members(&mut tx, caller.tenant_id, group_id, members, &[], maker).await?;
    let details = json!({ "added": new.members });
    append_audit(
        &mut tx,
        audited(&caller, "scim_group.created", group_id, details),
    )
    .await?;
    let row = scim_group(&mut tx, group_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("group created but not read back"))?;
    let mut shown = shown(&mut tx, &[row], false, base).await?;
    tx.commit().await?;
    shown
        .pop()
        .ok_or_else(|| anyhow::anyhow!("group created but not shown").into())
}

/// Whether SCIM sees each of the accounts `members`.
pub(super) async fn all_seen(tx: &mut TenantTx, members: &[Uuid]) -> ScimResult<bool> {
    if members.is_empty() {
        return Ok(true);
    }
    Ok(scim_visible_accounts(tx, members).await?.len() == members.len())
}

/// The groups `rows`, as read at `base`, each with its members unless
/// `without_members`.
pub(super) async fn shown(
    tx: &mut TenantTx,
    rows: &[ScimGroupRow],
    without_members: bool,
    base: &str,
) -> ScimResult<Vec<ScimGroup>> {
    if without_members {
        return Ok(rows
            .iter()
            .map(|row| ScimGroup::of(row, None, base))
            .collect());
    }
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let mut by_group: HashMap<Uuid, Vec<ScimMemberRow>> = HashMap::new();
    for member in group_members(tx, &ids).await? {
        by_group.entry(member.group_id).or_default().push(member);
    }
    Ok(rows
        .iter()
        .map(|row| {
            let members = by_group.get(&row.id).map(Vec::as_slice).unwrap_or(&[]);
            ScimGroup::of(row, Some(members), base)
        })
        .collect())
}

/// The audit entry of a change the provider made to the group `group_id`
/// through SCIM, naming its token, with its `details`.
pub(super) fn audited(
    caller: &ScimCaller,
    action: &str,
    group_id: Uuid,
    details: Value,
) -> AuditEntry {
    let mut metadata = json!({ "via": "scim", "scimToken": caller.token_id });
    if let (Some(all), Value::Object(more)) = (metadata.as_object_mut(), details) {
        all.extend(more);
    }
    AuditEntry::new(caller.tenant_id, "system", action, "success")
        .resource("scim_group", group_id)
        .metadata(metadata)
}
