//! What a SCIM token may give through the groups it fills (ADR-259,
//! ADR-261). A group an administrator made give roles gives them to whom
//! the token puts there; a token is made by whoever manages the company's
//! accounts (`user:manage`), and its holder acts as the identity provider.
//! So the accounts a token adds to such a group receive its roles only if
//! the token's maker could make the group give them, holding now, on the
//! whole company, the right to grant roles and each administration
//! permission they give; and the maker never receives them through their
//! own token, as nobody changes their own rights. The others are members
//! all the same, as the provider's directory says, without the roles: the
//! provider is never refused, and the update's audit entry names those left
//! out, and why as its reason, which the audit tab shows, never the
//! group's name. Each member keeps the maker of the
//! token that added it: a group associated with a role later gives it only
//! to the members a token could have put there then (`token_given_members`).

use std::collections::BTreeSet;

use mimorya_core::administration::{
    administration_permissions, token_given_members, token_member_problem, token_requirements,
};
use mimorya_db::TenantTx;
use mimorya_db::repositories::bearer_tokens::{TokenTable, token_maker};
use mimorya_db::repositories::org::load_authorization_data;
use mimorya_db::repositories::scim_group_roles::given_permissions;
use uuid::Uuid;

use super::caller::ScimCaller;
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

/// The accounts a token adds to a group, split by what they receive.
pub(super) struct AddedMembers {
    /// Those who receive the roles the group gives.
    pub given: Vec<Uuid>,
    /// Those who are members without them.
    pub left_out: Vec<Uuid>,
    /// Why, in French, a reason per cause, when some are left out.
    pub reason: Option<String>,
}

/// The accounts `added` to the group `group_id` by a token made by `maker`,
/// split between those who receive the roles the group gives and those
/// left out: all receive them when it gives none.
pub(super) async fn added_members(
    tx: &mut TenantTx,
    maker: Option<Uuid>,
    group_id: Uuid,
    added: &[Uuid],
) -> anyhow::Result<AddedMembers> {
    let all = AddedMembers {
        given: added.to_vec(),
        left_out: Vec::new(),
        reason: None,
    };
    if added.is_empty() {
        return Ok(all);
    }
    let roles = given_permissions(tx, group_id).await?;
    if roles.is_empty() {
        return Ok(all);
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
    let holds = |p: &str| held.contains(&p);
    let members: Vec<(Uuid, Option<Uuid>)> = added.iter().map(|m| (*m, maker)).collect();
    let given = token_given_members(&members, &required, |_, p| holds(p));
    let receiving: BTreeSet<&Uuid> = given.iter().collect();
    let left_out: Vec<Uuid> = added
        .iter()
        .filter(|m| !receiving.contains(m))
        .copied()
        .collect();
    let reason = if left_out.is_empty() {
        None
    } else {
        token_member_problem(maker, &left_out, &required, holds)
    };
    Ok(AddedMembers {
        given,
        left_out,
        reason,
    })
}
