//! The groups the company's identity provider sends through SCIM (ADR-258)
//! as its administration reads them (`role:manage`, company-wide), with the
//! roles each gives its members, and the body that makes one give a role
//! (ADR-259).

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

use super::AssignmentScope;

/// `GET /admin/scim/groups`: the company's most recent groups, newest
/// first.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroups {
    pub groups: Vec<ScimGroupView>,
    /// When older ones were left out, how many are listed at most: the
    /// most recent ones (ADR-238).
    pub cut_at: Option<u32>,
}

/// A group, as the identity provider names it, and the roles it gives.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroupView {
    pub id: Uuid,
    pub name: String,
    /// How many accounts the provider put in it.
    pub members: i64,
    pub created_at: String,
    pub roles: Vec<GroupRoleView>,
}

/// A role a group gives each of its members, on a scope.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GroupRoleView {
    pub id: Uuid,
    pub role_id: Uuid,
    pub role_name: String,
    pub scope: AssignmentScope,
    /// Role and scope, readable.
    pub label: String,
    /// How many hold the role through the group.
    pub holders: i64,
}

/// Body of `POST /admin/scim/groups/{id}/roles`.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupRoleGrant {
    pub role_id: Uuid,
    pub scope: AssignmentScope,
}
