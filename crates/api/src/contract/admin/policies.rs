//! Access policies (`policy:manage`): every policy, what a deny policy may
//! restrict and read, and a deny policy as the administration writes it
//! (ADR-022).

use mimorya_core::authz::Condition;
use mimorya_db::repositories::access_policies::PolicyRow;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use uuid::Uuid;
use validator::Validate;

use crate::contract::stored_text;
use crate::http::{iso, trimmed, trimmed_opt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PolicyEffect {
    Allow,
    Deny,
}

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PolicyView {
    pub id: Uuid,
    pub description: String,
    pub effect: PolicyEffect,
    pub permissions: Vec<String>,
    /// The condition as stored: `{ all }`, `{ any }`, `{ not }` or a comparison.
    #[ts(type = "Record<string, unknown>")]
    pub condition: Value,
    pub enabled: bool,
    /// A deny policy, written directly (ADR-022). An allow policy is only
    /// switched off or deleted directly; any other change of it takes a
    /// proposal another administrator approves (ADR-168).
    pub editable: bool,
    pub updated_at: String,
}

impl PolicyView {
    pub fn from_row(p: &PolicyRow) -> anyhow::Result<Self> {
        let effect = stored_text("policy effect", &p.effect)?;
        Ok(Self {
            id: p.id,
            description: p.description.clone(),
            effect,
            permissions: p.permissions.clone(),
            condition: p.condition.clone(),
            enabled: p.enabled,
            editable: effect == PolicyEffect::Deny,
            updated_at: iso(&p.updated_at),
        })
    }
}

/// A permission a policy may restrict: a business one the platform checks.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RestrictablePermission {
    pub permission: String,
    pub label: String,
    /// Checked resource by resource: a condition on the resource applies.
    pub per_resource: bool,
}

/// A permission and its label, to name it wherever a policy or a proposal
/// does, offered or not (ADR-239).
#[derive(Debug, Serialize, TS)]
pub struct PermissionName {
    pub permission: String,
    pub label: String,
}

/// An attribute a condition can read.
#[derive(Debug, Serialize, TS)]
pub struct ConditionAttribute {
    /// e.g. `subject.attributes.contractType`.
    pub path: String,
    pub label: String,
}

/// `GET /admin/policies`.
#[derive(Debug, Serialize, TS)]
pub struct Policies {
    pub policies: Vec<PolicyView>,
    pub permissions: Vec<RestrictablePermission>,
    /// Domains a policy may restrict as a whole (`domain:*`).
    pub domains: Vec<String>,
    pub attributes: Vec<ConditionAttribute>,
    /// The label of every permission of the platform and its connector
    /// types: a decided proposal may name one no longer offered.
    pub labels: Vec<PermissionName>,
}

/// Body of `POST /admin/policies`: a deny policy.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewPolicy {
    #[serde(deserialize_with = "trimmed")]
    #[validate(length(min = 3, max = 300))]
    pub description: String,
    #[validate(length(max = 50))]
    pub permissions: Vec<String>,
    /// `{ all }`, `{ any }`, `{ not }` or a comparison, as `PolicyView.condition`.
    #[ts(type = "Record<string, unknown>")]
    pub condition: Condition,
    /// Absent: enabled.
    #[serde(default)]
    #[ts(optional)]
    pub enabled: Option<bool>,
}

/// Body of `PATCH /admin/policies/{id}`: only the fields sent change.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PolicyUpdate {
    #[serde(default, deserialize_with = "trimmed_opt")]
    #[validate(length(min = 3, max = 300))]
    #[ts(optional)]
    pub description: Option<String>,
    #[serde(default)]
    #[validate(length(max = 50))]
    #[ts(optional)]
    pub permissions: Option<Vec<String>>,
    #[serde(default)]
    #[ts(optional, type = "Record<string, unknown>")]
    pub condition: Option<Condition>,
    #[serde(default)]
    #[ts(optional)]
    pub enabled: Option<bool>,
}
