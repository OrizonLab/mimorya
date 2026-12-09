//! Roles and the permission catalog (`role:manage`), and custom roles as the
//! administration writes them.

use mimorya_core::authz::{Enforcement as CoreEnforcement, PermissionInfo};
use mimorya_db::repositories::roles::RoleRow;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

use crate::http::{trimmed, trimmed_opt};

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RoleView {
    pub id: Uuid,
    pub key: String,
    pub name: String,
    pub description: String,
    /// Provided by the platform: neither changed nor deleted.
    pub is_system: bool,
    pub permissions: Vec<String>,
    /// Assignments of the role, expired ones and those a group gives
    /// included.
    pub assignments: i64,
    /// The groups of the identity provider that give it (ADR-259): while
    /// one does, it is not deleted.
    pub groups: i64,
    pub held_by_you: bool,
}

impl RoleView {
    pub fn new(role: &RoleRow, held_by_you: bool) -> Self {
        Self {
            id: role.id,
            key: role.key.clone(),
            name: role.name.clone(),
            description: role.description.clone(),
            is_system: role.is_system,
            permissions: role.permissions.clone(),
            assignments: role.assignments,
            groups: role.group_roles,
            held_by_you,
        }
    }
}

/// Where a permission is checked so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum Enforcement {
    /// Declared, not checked anywhere yet.
    NotYet,
    /// Checked on the person holding it and on the acting agent.
    Holder,
    /// Also checked on each resource.
    PerResource,
}

impl From<CoreEnforcement> for Enforcement {
    fn from(enforcement: CoreEnforcement) -> Self {
        match enforcement {
            CoreEnforcement::NotYet => Self::NotYet,
            CoreEnforcement::Holder => Self::Holder,
            CoreEnforcement::PerResource => Self::PerResource,
        }
    }
}

#[derive(Debug, Serialize, TS)]
pub struct PermissionView {
    pub permission: String,
    pub label: String,
    /// `false`: the agent can never exercise it.
    pub delegable: bool,
    pub enforcement: Enforcement,
}

impl From<&PermissionInfo> for PermissionView {
    fn from(p: &PermissionInfo) -> Self {
        Self {
            permission: p.permission.into(),
            label: p.label.into(),
            delegable: p.delegable,
            enforcement: p.enforcement.into(),
        }
    }
}

/// `GET /admin/roles`.
#[derive(Debug, Serialize, TS)]
pub struct Roles {
    pub roles: Vec<RoleView>,
    pub catalog: Vec<PermissionView>,
}

/// Body of `POST /admin/roles`: a custom role and its permissions.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewRole {
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(min = 2, max = 80))]
    pub name: String,
    /// Absent: none.
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[validate(length(max = 500))]
    #[ts(optional)]
    pub description: Option<String>,
    #[validate(length(max = 100))]
    pub permissions: Vec<String>,
}

/// Body of `PATCH /admin/roles/{id}`: only the fields sent change.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RoleUpdate {
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[validate(length(min = 2, max = 80))]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[validate(length(max = 500))]
    #[ts(optional)]
    pub description: Option<String>,
    #[serde(default)]
    #[validate(length(max = 100))]
    #[ts(optional)]
    pub permissions: Option<Vec<String>>,
}
