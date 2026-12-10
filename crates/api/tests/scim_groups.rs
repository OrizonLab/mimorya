//! The company's groups as its identity provider keeps them through SCIM
//! (ADR-258): Entra ID creates a group with its members, finds it by its
//! name without its members, adds and removes members by their value and
//! renames it; Okta replaces it, removes a member by its filter and renames
//! it without a path. Each change audited by the platform, naming the token
//! and the accounts added and removed, never the group's name; a change
//! that changes nothing is not. A deleted group is gone; an account the
//! provider disables stays a member, one it removes leaves every group.
//! The groups are read page by page, in the order they were made.

use crate::support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::audit_exports::audit_log;
use support::scim::{create, entra_user, get, made, patch_of, refusal, scim_as, send};
use support::{Client, TestApi};
use uuid::Uuid;

const GROUP_SCHEMA: &str = "urn:ietf:params:scim:schemas:core:2.0:Group";

/// The members of `group`, by identifier, sorted.
fn members(group: &Value) -> Vec<String> {
    let listed = group["members"].as_array().expect("members shown");
    let mut ids: Vec<String> = listed
        .iter()
        .map(|member| member["value"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

/// The identifiers of `accounts`, sorted.
fn ids(accounts: &[Uuid]) -> Vec<String> {
    let mut ids: Vec<String> = accounts.iter().map(Uuid::to_string).collect();
    ids.sort();
    ids
}

/// The last audit entry `action` of the group `id`.
async fn last_entry(paul: &Client<'_>, action: &str, id: &Value) -> Value {
    audit_log(paul)
        .await
        .into_iter()
        .find(|entry| entry["action"] == action && entry["resourceId"] == *id)
        .unwrap_or_else(|| panic!("{action} audited"))
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_provider_keeps_a_group_and_its_members() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (token_id, secret) = made(&paul, "Microsoft Entra ID").await;
    let token = Some(secret.as_str());

    // Created as Entra ID sends it, with its members.
    let group = json!({
        "schemas": [GROUP_SCHEMA],
        "displayName": "Techniciens Lyon",
        "externalId": "entra-tech",
        "members": [{ "value": user::MARC.to_string() }, { "value": user::LEA }]
    });
    let created = send(&api, token, Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let body = created.json();
    let id = body["id"].clone();
    let path = format!("/Groups/{}", id.as_str().unwrap());
    let location = body["meta"]["location"].as_str().unwrap();
    assert_eq!(created.headers["location"], location);
    assert!(location.ends_with(&path), "{location}");
    assert_eq!(body["meta"]["resourceType"], "Group");
    assert_eq!(members(&body), ids(&[user::MARC, user::LEA]));
    let marc = body["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["value"] == json!(user::MARC))
        .unwrap();
    assert_eq!(marc["display"], "Marc Lefèvre");
    let reference = marc["$ref"].as_str().unwrap();
    assert!(reference.ends_with(&format!("/Users/{}", user::MARC)));
    let audited = last_entry(&paul, "scim_group.created", &id).await;
    assert_eq!(audited["actorType"], "system");
    assert_eq!(
        audited["metadata"],
        json!({ "via": "scim", "scimToken": token_id, "added": [user::MARC, user::LEA] })
    );
    assert!(!audited.to_string().contains("Techniciens"), "{audited}");

    // Found by its name, without case, without its members as Entra ID
    // asks; by its identifier at the provider, with them.
    let by_name = "/Groups?filter=displayName%20eq%20%22techniciens%20lyon%22\
                   &excludedAttributes=members";
    let found = get(&api, token, by_name).await.json();
    assert_eq!(found["totalResults"], 1);
    assert_eq!(found["Resources"][0]["id"], id);
    assert!(found["Resources"][0].get("members").is_none(), "{found}");
    let by_external = "/Groups?filter=externalId%20eq%20%22entra-tech%22";
    let found = get(&api, token, by_external).await.json();
    assert_eq!(
        members(&found["Resources"][0]),
        ids(&[user::MARC, user::LEA])
    );
    let alone = get(&api, token, &format!("{path}?excludedAttributes=members")).await;
    assert!(alone.json().get("members").is_none(), "{}", alone.text());

    // A patch as Entra ID sends it: members added and removed by their
    // value, the group renamed.
    let operations = patch_of(json!([
        { "op": "Add", "path": "members", "value": [{ "value": user::LUCAS }] },
        { "op": "Remove", "path": "members", "value": [{ "value": user::MARC }] },
        { "op": "Replace", "path": "displayName", "value": "Techniciens Rhône" }
    ]));
    let patched = send(&api, token, Method::PATCH, &path, &operations).await;
    assert_eq!(patched.status, StatusCode::OK, "{}", patched.text());
    let group = patched.json();
    assert_eq!(group["displayName"], "Techniciens Rhône");
    assert_eq!(members(&group), ids(&[user::LEA, user::LUCAS]));
    let audited = last_entry(&paul, "scim_group.updated", &id).await;
    assert_eq!(
        audited["metadata"],
        json!({ "via": "scim", "scimToken": token_id, "changed": ["displayName", "members"],
                "added": [user::LUCAS], "removed": [user::MARC],
                "assignmentsGiven": 0, "assignmentsTaken": 0 })
    );

    // What the group already is: as it was, nothing audited.
    let latest = audit_log(&paul).await[0]["id"].clone();
    let again = patch_of(json!([
        { "op": "add", "path": "members", "value": [{ "value": user::LEA }] },
        { "op": "replace", "path": "displayName", "value": "Techniciens Rhône" }
    ]));
    let same = send(&api, token, Method::PATCH, &path, &again).await;
    assert_eq!(same.status, StatusCode::OK, "{}", same.text());
    assert_eq!(same.json()["meta"], group["meta"]);
    assert_eq!(audit_log(&paul).await[0]["id"], latest);

    // A replacement as Okta sends it: its members those it sends, its
    // identifier at Entra ID kept, as it leaves it out.
    let replaced = json!({
        "schemas": [GROUP_SCHEMA],
        "id": id,
        "displayName": "Techniciens Rhône",
        "members": [{ "value": user::LEA }, { "value": user::MARC }]
    });
    let put = send(&api, token, Method::PUT, &path, &replaced).await;
    assert_eq!(put.status, StatusCode::OK, "{}", put.text());
    assert_eq!(members(&put.json()), ids(&[user::LEA, user::MARC]));
    assert_eq!(put.json()["externalId"], "entra-tech");
    let audited = last_entry(&paul, "scim_group.updated", &id).await;
    assert_eq!(
        audited["metadata"],
        json!({ "via": "scim", "scimToken": token_id, "changed": ["members"],
                "added": [user::MARC], "removed": [user::LUCAS],
                "assignmentsGiven": 0, "assignmentsTaken": 0 })
    );

    // Okta takes a member away by its filter and renames without a path.
    let filter = format!("members[value eq \"{}\"]", user::MARC);
    let okta = patch_of(json!([
        { "op": "remove", "path": filter },
        { "op": "replace", "value": { "id": id, "displayName": "Équipe Rhône" } }
    ]));
    let patched = send(&api, token, Method::PATCH, &path, &okta).await;
    assert_eq!(patched.status, StatusCode::OK, "{}", patched.text());
    assert_eq!(patched.json()["displayName"], "Équipe Rhône");
    assert_eq!(members(&patched.json()), ids(&[user::LEA]));

    // Its identifier and every member taken away, then one given back.
    let emptied = patch_of(json!([
        { "op": "remove", "path": "externalId" },
        { "op": "remove", "path": "members" }
    ]));
    let empty = send(&api, token, Method::PATCH, &path, &emptied)
        .await
        .json();
    assert!(empty.get("externalId").is_none(), "{empty}");
    assert_eq!(empty["members"], json!([]));
    let back =
        patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": user::LEA }] }]));
    let back = send(&api, token, Method::PATCH, &path, &back).await;
    assert_eq!(members(&back.json()), ids(&[user::LEA]));

    // Deleted: gone, its members with it.
    let deleted = scim_as(&api, token, Method::DELETE, &path, None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
    let gone = get(&api, token, &path).await;
    assert_eq!(refusal(&gone), (StatusCode::NOT_FOUND, Value::Null));
    assert_eq!(gone.json()["detail"], "Groupe introuvable");
    let audited = last_entry(&paul, "scim_group.deleted", &id).await;
    assert_eq!(
        audited["metadata"],
        json!({ "via": "scim", "scimToken": token_id, "removed": [user::LEA],
                "assignmentsTaken": 0 })
    );
    let found = get(
        &api,
        token,
        "/Groups?filter=displayName%20eq%20%22%C3%89quipe%20Rh%C3%B4ne%22",
    )
    .await;
    assert_eq!(found.json()["totalResults"], 0);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_account_the_provider_removes_leaves_its_groups() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, secret) = made(&paul, "Microsoft Entra ID").await;
    let token = Some(secret.as_str());
    let address = "ines.groupes@neo-maintenance.example";
    let account = create(&api, token, &entra_user(address, "ines-groupes")).await;
    assert_eq!(account.status, StatusCode::CREATED, "{}", account.text());
    let ines: Uuid = account.json()["id"].as_str().unwrap().parse().unwrap();
    let group = json!({
        "displayName": "Groupe d’Inès",
        "members": [{ "value": ines }, { "value": user::MARC }]
    });
    let created = send(&api, token, Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let path = format!("/Groups/{}", created.json()["id"].as_str().unwrap());
    let account_path = format!("/Users/{ines}");

    // Disabled, the account stays a member, as in the provider's directory.
    let disabling = patch_of(json!([{ "op": "replace", "path": "active", "value": false }]));
    let disabled = send(&api, token, Method::PATCH, &account_path, &disabling).await;
    assert_eq!(disabled.json()["active"], false, "{}", disabled.text());
    let group = get(&api, token, &path).await.json();
    assert_eq!(members(&group), ids(&[ines, user::MARC]));
    let before = group["meta"]["lastModified"].as_str().unwrap().to_string();

    // Removed by the provider: out of every group, each changed then, and
    // the removal says how many it left.
    let removal = scim_as(&api, token, Method::DELETE, &account_path, None).await;
    assert_eq!(removal.status, StatusCode::NO_CONTENT, "{}", removal.text());
    let group = get(&api, token, &path).await.json();
    assert_eq!(members(&group), ids(&[user::MARC]));
    let after = group["meta"]["lastModified"].as_str().unwrap();
    assert!(after > before.as_str(), "{before} then {after}");
    let audited = audit_log(&paul)
        .await
        .into_iter()
        .find(|entry| entry["action"] == "user.disabled" && entry["resourceId"] == json!(ines))
        .expect("the removal audited");
    assert_eq!(audited["metadata"]["groupsLeft"], 1);

    // Out of SCIM's sight, the account is no member it may add.
    let add = patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": ines }] }]));
    let refused = send(&api, token, Method::PATCH, &path, &add).await;
    assert_eq!(
        refusal(&refused),
        (StatusCode::BAD_REQUEST, json!("invalidValue"))
    );
    let group = get(&api, token, &path).await.json();
    assert_eq!(members(&group), ids(&[user::MARC]));
    let deleted = scim_as(&api, token, Method::DELETE, &path, None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_provider_reads_the_groups_page_by_page() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, secret) = made(&paul, "Okta").await;
    let token = Some(secret.as_str());
    let counted = get(&api, token, "/Groups?count=0").await.json();
    assert_eq!(counted["Resources"], json!([]), "{counted}");
    let before = counted["totalResults"].as_i64().unwrap();

    // Three groups, made one after the other, each with its own members.
    let groups = [
        ("Atelier", vec![user::MARC]),
        ("Bureau", vec![user::LEA, user::LUCAS]),
        ("Chantier", Vec::new()),
    ];
    let mut paths = Vec::new();
    for (name, accounts) in &groups {
        let listed: Vec<Value> = accounts.iter().map(|id| json!({ "value": id })).collect();
        let group = json!({ "displayName": name, "members": listed });
        let created = send(&api, token, Method::POST, "/Groups", &group).await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
        paths.push(format!(
            "/Groups/{}",
            created.json()["id"].as_str().unwrap()
        ));
    }

    // Read as Okta imports them: in the order they were made, each with its
    // members; the page says where it starts and how many it holds.
    let page = format!("/Groups?startIndex={}&count=10", before + 1);
    let page = get(&api, token, &page).await.json();
    assert_eq!(page["totalResults"], before + 3);
    assert_eq!(page["startIndex"], before + 1);
    assert_eq!(page["itemsPerPage"], 3);
    let shown = page["Resources"].as_array().unwrap();
    assert_eq!(shown.len(), 3, "{page}");
    for ((name, accounts), group) in groups.iter().zip(shown) {
        assert_eq!(group["displayName"], *name);
        assert_eq!(members(group), ids(accounts), "{name}");
    }
    // One at a time: the second.
    let one = format!("/Groups?startIndex={}&count=1", before + 2);
    let one = get(&api, token, &one).await.json();
    assert_eq!(
        (&one["totalResults"], &one["itemsPerPage"]),
        (&json!(before + 3), &json!(1))
    );
    assert_eq!(one["Resources"][0]["displayName"], "Bureau");
    // Without their members, as Entra ID asks.
    let bare = format!(
        "/Groups?startIndex={}&excludedAttributes=members",
        before + 1
    );
    let bare = get(&api, token, &bare).await.json();
    let bare = bare["Resources"].as_array().unwrap();
    assert_eq!(bare.len(), 3);
    assert!(bare.iter().all(|group| group.get("members").is_none()));

    for path in paths {
        let deleted = scim_as(&api, token, Method::DELETE, &path, None).await;
        assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
    }
    let counted = get(&api, token, "/Groups?count=0").await.json();
    assert_eq!(counted["totalResults"], before);
}
