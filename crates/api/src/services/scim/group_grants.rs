//! What a SCIM token may give through the groups it fills (ADR-259). A
//! group an administrator made give roles gives them to whoever the token
//! puts there; a token is made by whoever manages the company's accounts
//! (`user:manage`), and its holder acts as the identity provider. So a
//! token puts accounts in a group that gives roles only if its maker could
//! make the group give them, holding now, on the whole company, the right
//! to grant roles and each administration permission they give; and never
//! puts its maker there, as nobody changes their own rights. A refusal is
//! audited (`denied`), naming the token and the accounts it would have
//! added, never the group's name. Each member keeps the maker of the token
//! that added it: a group associated with a role later gives it only to
//! the members a token could have put there then (`token_given_members`).

use std::collections::BTreeSet;

use mimorya_core::administration::{
    administration_permissions, token_member_problem, token_requirements,
};
use mimorya_db::TenantTx;
use mimorya_db::repositories::audit::{AuditEntry, append_audit};
use mimorya_db::repositories::bearer_tokens::{TokenTable, token_maker};
use mimorya_db::repositories::org::load_authorization_data;
use mimorya_db::repositories::scim_group_roles::given_permissions;
use serde_json::json;
use uuid::Uuid;

use super::caller::ScimCaller;
use crate::http::scim::ScimError;
use crate::services::admin::{engine_of, held_company_wide};

/// The account that made the caller's token; `None` once it is gone.
pub(super) async fn maker_of(
    tx: &mut TenantTx,
    caller: &ScimCaller,
) -> anyhow::Result<Option<Uuid>> {
    Ok(token_maker(tx, TokenTable::Scim, caller.token_id)
        .await?
        .flatten())
}

/// Why the caller's token, made by `maker`, may not add the accounts
/// `added` to the group `group_id`, the refusal audited in `tx`; `None`
/// when it may: nobody added, or a group that gives no role.
pub(super) async fn refused_members(
    tx: &mut TenantTx,
    caller: &ScimCaller,
    maker: Option<Uuid>,
    group_id: Uuid,
    added: &[Uuid],
) -> anyhow::Result<Option<ScimError>> {
    if added.is_empty() {
        return Ok(None);
    }
    let roles = given_permissions(tx, group_id).await?;
    if roles.is_empty() {
        return Ok(None);
    }
    let given: BTreeSet<&str> = roles
        .iter()
        .flat_map(|permissions| administration_permissions(permissions))
        .collect();
    let required = token_requirements(&given.into_iter().collect::<Vec<_>>());
    let held = match maker {
        Some(maker) => {
            // The company's rules as stored now, under the administration lock.
            let engine = engine_of(load_authorization_data(tx).await?)?;
            held_company_wide(tx, &engine, maker, &required).await?
        }
        None => Vec::new(),
    };
    let Some(problem) = token_member_problem(maker, added, &required, |p| held.contains(&p)) else {
        return Ok(None);
    };
    let entry = AuditEntry::new(caller.tenant_id, "system", "scim_group.updated", "denied")
        .resource("scim_group", group_id)
        .reason(problem.clone())
        .metadata(json!({ "via": "scim", "scimToken": caller.token_id, "added": added }));
    append_audit(tx, entry).await?;
    Ok(Some(ScimError::forbidden(problem)))
}
