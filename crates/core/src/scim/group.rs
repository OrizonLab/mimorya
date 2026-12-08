//! What a group the identity provider sends may hold, and what is kept of
//! it (ADR-258): its name (`displayName`, the group's alone in the company,
//! compared without case), the provider's own identifier (`externalId`) and
//! its members, accounts of the company named by their identifier
//! (`members[].value`, as the provider read it from SCIM). Anything else
//! the provider sends is read by no one.

use std::collections::HashSet;

use serde_json::Value;
use uuid::Uuid;

use super::user::{NUL, external_id_of, filled};

/// Longest name of a group, in characters, as Entra ID allows.
pub const GROUP_NAME_MAX_CHARS: usize = 256;

/// Why a member is refused: no account of the company holds its identifier,
/// or SCIM no longer sees it.
pub const UNKNOWN_MEMBER: &str = "members : un membre n’est pas un compte de l’entreprise";

/// What a group sent by the provider holds, as the API read it: each field
/// absent when the provider did not send it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScimGroupFields {
    pub display_name: Option<String>,
    pub external_id: Option<String>,
    /// Each member's `value`, as sent; `None` without `members`.
    pub members: Option<Vec<String>>,
}

/// A group to create, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewScimGroup {
    pub display_name: String,
    pub external_id: Option<String>,
    /// Each account once, in the order sent.
    pub members: Vec<Uuid>,
}

/// The group `fields` describe, or why it cannot be created, said in French
/// for the provider's logs.
pub fn read_new_group(fields: ScimGroupFields) -> Result<NewScimGroup, String> {
    if fields
        .external_id
        .as_deref()
        .is_some_and(|id| id.contains('\0'))
    {
        return Err(NUL.into());
    }
    Ok(NewScimGroup {
        display_name: group_name(fields.display_name.as_deref())?,
        external_id: external_id_of(fields.external_id)?,
        members: members_of(fields.members.unwrap_or_default())?,
    })
}

/// The group's name `name` gives, trimmed: never empty, without control
/// characters, refused when too long.
pub(super) fn group_name(name: Option<&str>) -> Result<String, String> {
    let name = filled(name).ok_or("displayName : le nom du groupe, obligatoire")?;
    if name.chars().any(char::is_control) {
        return Err("displayName : sans caractère de contrôle".into());
    }
    if name.chars().count() > GROUP_NAME_MAX_CHARS {
        return Err(format!(
            "displayName : {GROUP_NAME_MAX_CHARS} caractères au plus"
        ));
    }
    Ok(name.to_string())
}

/// The accounts `values` name, each once, in their order: refused when one
/// is not an account's identifier.
/// Why a list of members cannot be read.
const NOT_A_LIST: &str = "members : une liste de { \"value\": \"…\" }";

/// The values of a list of members (`[{ "value": "…" }]`), as sent, the
/// `value` named in any case; anything else is refused.
pub fn listed_members(listed: &Value) -> Result<Vec<String>, String> {
    let listed = listed.as_array().ok_or(NOT_A_LIST)?;
    listed
        .iter()
        .map(|member| {
            member
                .as_object()
                .and_then(|member| {
                    member
                        .iter()
                        .find(|(name, _)| name.eq_ignore_ascii_case("value"))
                })
                .and_then(|(_, value)| value.as_str())
                .map(str::to_string)
                .ok_or_else(|| NOT_A_LIST.to_string())
        })
        .collect()
}

pub(super) fn members_of(values: Vec<String>) -> Result<Vec<Uuid>, String> {
    let mut seen = HashSet::new();
    let mut members = Vec::new();
    for value in values {
        let id: Uuid = value.trim().parse().map_err(|_| UNKNOWN_MEMBER)?;
        if seen.insert(id) {
            members.push(id);
        }
    }
    Ok(members)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEA: &str = "6f3a1c2e-0b7d-4e59-9a51-1d2c3b4a5e6f";
    const MARC: &str = "0c9d8e7f-6a5b-4c3d-8e2f-1a0b9c8d7e6f";

    fn fields(name: &str, members: &[&str]) -> ScimGroupFields {
        ScimGroupFields {
            display_name: Some(name.into()),
            external_id: None,
            members: Some(members.iter().map(|m| m.to_string()).collect()),
        }
    }

    #[test]
    fn keeps_the_name_trimmed_and_each_member_once() {
        let group = read_new_group(fields(" Techniciens Lyon ", &[LEA, MARC, LEA])).unwrap();
        assert_eq!(group.display_name, "Techniciens Lyon");
        assert_eq!(
            group.members,
            vec![LEA.parse::<Uuid>().unwrap(), MARC.parse().unwrap()]
        );
        let none = ScimGroupFields {
            members: None,
            external_id: Some("  ".into()),
            ..fields("Direction", &[])
        };
        let group = read_new_group(none).unwrap();
        assert!(group.members.is_empty());
        assert_eq!(group.external_id, None);
    }

    #[test]
    fn refuses_a_group_it_could_not_keep() {
        let long = "G".repeat(GROUP_NAME_MAX_CHARS + 1);
        for (sent, said) in [
            (fields("  ", &[]), "obligatoire"),
            (fields(&long, &[]), "256 caractères"),
            (fields("Tech\u{7}niciens", &[]), "contrôle"),
            (fields("Tech\0", &[]), "contrôle"),
            (fields("Techniciens", &["lea.martin@neo.example"]), "membre"),
            (
                ScimGroupFields {
                    external_id: Some("a\0b".into()),
                    ..fields("Techniciens", &[])
                },
                "nul",
            ),
        ] {
            let refused = read_new_group(sent.clone()).unwrap_err();
            assert!(refused.contains(said), "{sent:?}: {refused}");
        }
        let display_name = Some("Techniciens".into());
        let nameless = ScimGroupFields {
            display_name: None,
            ..ScimGroupFields::default()
        };
        assert!(read_new_group(nameless).is_err());
        let named = ScimGroupFields {
            display_name,
            ..ScimGroupFields::default()
        };
        assert!(read_new_group(named).is_ok());
    }
}
