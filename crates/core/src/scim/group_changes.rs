//! What a change the identity provider sends to a group sets (ADR-258): a
//! replacement (`PUT`) or a patch's operations (`PATCH`, RFC 7644 §3.5.2),
//! as Entra ID and Okta send them. Kept: the group's name (`displayName`,
//! which may change, never go), the provider's identifier (`externalId`,
//! which may be taken away) and its members, added, removed or replaced in
//! the order of the operations: Entra ID adds and removes them by their
//! `value`, Okta removes one by `members[value eq "…"]`. Anything else is
//! read by no one, as at creation.

use serde_json::{Map, Value};
use uuid::Uuid;

use super::changes::{ChangeRefused, attribute_in, field, optional, required, syntax, text};
use super::filter::equality;
use super::group::{ScimGroupFields, group_name, members_of};
use super::user::{NUL, external_id_of};

/// The lowercase prefix of the group's core schema, which a path may carry.
const CORE: &str = "urn:ietf:params:scim:schemas:core:2.0:group:";

/// A change to a group's members, made in its turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemberChange {
    /// These accounts become members, if they were not.
    Add(Vec<Uuid>),
    /// These accounts are no longer members, if they were.
    Remove(Vec<Uuid>),
    /// The members are these accounts alone; none takes them all away.
    Replace(Vec<Uuid>),
}

/// What a change to a group sets; each field `None` (or empty) when the
/// change leaves it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroupChanges {
    pub display_name: Option<String>,
    /// `Some(None)` takes the provider's identifier away.
    pub external_id: Option<Option<String>>,
    /// In their order.
    pub members: Vec<MemberChange>,
}

/// What a replacement (`PUT`) sets: the kept attributes it sends; those it
/// leaves out stay as they are, as an account's (ADR-183).
pub fn group_replacement(fields: ScimGroupFields) -> Result<GroupChanges, ChangeRefused> {
    if fields
        .external_id
        .as_deref()
        .is_some_and(|id| id.contains('\0'))
    {
        return Err(ChangeRefused::Value(NUL.into()));
    }
    let display_name = match fields.display_name {
        Some(name) => Some(group_name(Some(&name)).map_err(ChangeRefused::Value)?),
        None => None,
    };
    let external_id = match fields.external_id {
        Some(id) => Some(external_id_of(Some(id)).map_err(ChangeRefused::Value)?),
        None => None,
    };
    let members = match fields.members {
        Some(members) => vec![MemberChange::Replace(
            members_of(members).map_err(ChangeRefused::Value)?,
        )],
        None => Vec::new(),
    };
    Ok(GroupChanges {
        display_name,
        external_id,
        members,
    })
}

/// What the operations of a patch set, applied in their order.
pub fn group_patch(operations: &[Value]) -> Result<GroupChanges, ChangeRefused> {
    if operations.is_empty() {
        return Err(syntax("Operations : au moins une opération"));
    }
    let mut changes = GroupChanges::default();
    for operation in operations {
        let operation = operation
            .as_object()
            .ok_or_else(|| syntax("Chaque opération est un objet"))?;
        let op = text(operation, "op")
            .ok_or_else(|| syntax("op : add, replace ou remove"))?
            .to_ascii_lowercase();
        let path = text(operation, "path").map(|path| attribute_in(path, CORE));
        let value = field(operation, "value");
        match (op.as_str(), path) {
            ("add" | "replace", Some(path)) => {
                set(
                    &mut changes,
                    op == "add",
                    &path,
                    value.unwrap_or(&Value::Null),
                )?;
            }
            ("add" | "replace", None) => {
                let values = value
                    .and_then(Value::as_object)
                    .ok_or_else(|| syntax("value : un objet, sans path"))?;
                for (name, value) in values {
                    set(&mut changes, op == "add", &attribute_in(name, CORE), value)?;
                }
            }
            ("remove", Some(path)) => remove(&mut changes, &path, value)?,
            ("remove", None) => return Err(syntax("remove : un path, obligatoire")),
            _ => return Err(syntax("op : add, replace ou remove")),
        }
    }
    Ok(changes)
}

/// Sets what `attribute` (lowercase) names to `value`: added to the
/// members (`add`), or replacing them; an attribute not kept is read by no
/// one.
fn set(
    changes: &mut GroupChanges,
    add: bool,
    attribute: &str,
    value: &Value,
) -> Result<(), ChangeRefused> {
    match attribute {
        "displayname" => {
            let name = required(value, "displayName")?;
            changes.display_name = Some(group_name(Some(&name)).map_err(ChangeRefused::Value)?);
        }
        "externalid" => {
            let id = optional(value, "externalId")?;
            changes.external_id = Some(external_id_of(id).map_err(ChangeRefused::Value)?);
        }
        "members" => {
            let members = member_values(value)?;
            changes.members.push(match add {
                true => MemberChange::Add(members),
                false => MemberChange::Replace(members),
            });
        }
        _ => {}
    }
    Ok(())
}

/// Takes away what `attribute` (lowercase) names, if it may go: the members
/// `value` names, one member by its filter, or all of them.
fn remove(
    changes: &mut GroupChanges,
    attribute: &str,
    value: Option<&Value>,
) -> Result<(), ChangeRefused> {
    match attribute {
        "members" => changes.members.push(match value {
            None | Some(Value::Null) => MemberChange::Replace(Vec::new()),
            Some(value) => MemberChange::Remove(member_values(value)?),
        }),
        "externalid" => changes.external_id = Some(None),
        "displayname" => {
            return Err(ChangeRefused::Mutability(
                "displayName : ne se retire pas".into(),
            ));
        }
        filtered if filtered.starts_with("members[") => {
            let member = filtered
                .strip_prefix("members[")
                .and_then(|rest| rest.strip_suffix(']'))
                .and_then(equality)
                .filter(|(attribute, _)| attribute.eq_ignore_ascii_case("value"))
                .ok_or_else(|| syntax("remove : members[value eq \"…\"] seulement"))?;
            let members = members_of(vec![member.1]).map_err(ChangeRefused::Value)?;
            changes.members.push(MemberChange::Remove(members));
        }
        _ => {}
    }
    Ok(())
}

/// The accounts a list of members (`[{ "value": "…" }]`) names; none when
/// it is null.
fn member_values(value: &Value) -> Result<Vec<Uuid>, ChangeRefused> {
    let refused = || ChangeRefused::Value("members : une liste de { \"value\": \"…\" }".into());
    let listed = match value {
        Value::Null => return Ok(Vec::new()),
        Value::Array(listed) => listed,
        _ => return Err(refused()),
    };
    let values = listed
        .iter()
        .map(|member| {
            member
                .as_object()
                .and_then(|member: &Map<String, Value>| field(member, "value"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(refused)
        })
        .collect::<Result<Vec<_>, _>>()?;
    members_of(values).map_err(ChangeRefused::Value)
}

#[cfg(test)]
#[path = "group_changes_tests.rs"]
mod tests;
