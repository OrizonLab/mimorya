//! A group as the company's identity provider reads it through SCIM (RFC
//! 7643 §4.2, ADR-258), and a page of groups. Its names are SCIM's
//! (`displayName`, `members`, `Resources`…), not the application's.

use mimorya_db::repositories::scim_groups::{ScimGroupRow, ScimMemberRow};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

use super::scim::ScimMeta;
use crate::http::iso;

pub const GROUP_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:Group";

/// A group, as the provider reads it.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroup {
    pub schemas: Vec<String>,
    pub id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub external_id: Option<String>,
    pub display_name: String,
    /// Left out when the provider asked so (`excludedAttributes=members`).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub members: Option<Vec<ScimMember>>,
    pub meta: ScimMeta,
}

/// A member of a group: an account of the company.
#[derive(Debug, Serialize, TS)]
pub struct ScimMember {
    /// The account's identifier.
    pub value: Uuid,
    #[serde(rename = "$ref")]
    pub reference: String,
    /// The account's name.
    pub display: String,
}

impl ScimGroup {
    /// The group `row`, as the provider reaching SCIM at `base` reads it,
    /// with its `members` when shown.
    pub fn of(row: &ScimGroupRow, members: Option<&[ScimMemberRow]>, base: &str) -> Self {
        Self {
            schemas: vec![GROUP_SCHEMA.into()],
            id: row.id,
            external_id: row.external_id.clone(),
            display_name: row.display_name.clone(),
            members: members.map(|members| {
                members
                    .iter()
                    .map(|member| ScimMember {
                        value: member.user_id,
                        reference: format!("{base}/Users/{}", member.user_id),
                        display: member.display_name.clone(),
                    })
                    .collect()
            }),
            meta: ScimMeta {
                resource_type: "Group".into(),
                created: iso(&row.created_at),
                last_modified: iso(&row.updated_at),
                location: format!("{base}/Groups/{}", row.id),
            },
        }
    }
}

/// A page of groups (`GET /scim/v2/Groups`).
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScimGroupList {
    pub schemas: Vec<String>,
    /// Every group the request matches, on this page or not.
    pub total_results: i64,
    /// The place of the page's first group, from 1.
    pub start_index: i64,
    pub items_per_page: i64,
    #[serde(rename = "Resources")]
    pub resources: Vec<ScimGroup>,
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::contract::scim_url;

    #[test]
    fn writes_a_group_as_scim_names_it() {
        let at = Utc.with_ymd_and_hms(2026, 12, 8, 9, 30, 0).unwrap();
        let row = ScimGroupRow {
            id: Uuid::nil(),
            display_name: "Techniciens Lyon".into(),
            external_id: None,
            created_at: at,
            updated_at: at,
        };
        let member = ScimMemberRow {
            group_id: Uuid::nil(),
            user_id: Uuid::max(),
            display_name: "Léa Martin".into(),
        };
        let base = scim_url("https://m.example/");
        let group = serde_json::to_value(ScimGroup::of(&row, Some(&[member]), &base)).unwrap();
        assert_eq!(group["schemas"][0], GROUP_SCHEMA);
        assert_eq!(group["displayName"], "Techniciens Lyon");
        assert!(group.get("externalId").is_none());
        assert_eq!(group["members"][0]["value"], Uuid::max().to_string());
        assert_eq!(group["members"][0]["display"], "Léa Martin");
        assert_eq!(
            group["members"][0]["$ref"],
            format!("https://m.example/api/scim/v2/Users/{}", Uuid::max())
        );
        assert_eq!(group["meta"]["resourceType"], "Group");
        assert_eq!(
            group["meta"]["location"],
            format!("https://m.example/api/scim/v2/Groups/{}", Uuid::nil())
        );
        let unlisted = serde_json::to_value(ScimGroup::of(&row, None, &base)).unwrap();
        assert!(unlisted.get("members").is_none());
    }
}
