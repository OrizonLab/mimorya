//! A group the identity provider sends gives a role (ADR-259): an
//! administrator makes it give one on a scope, and each of its members
//! holds it while they are in it. A member the provider adds holds it at
//! once, one it removes loses it, as when the role is withdrawn from the
//! group or the group deleted; an account the provider removes loses what
//! its groups gave. What a group gives is shown with the group in the
//! directory, and is not revoked on its own. Each step audited, without the
//! group's name.

mod support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::{role, unit, user};
use serde_json::{Value, json};
use support::accounts::{create_account, directory_entry, permissions};
use support::audit_exports::audit_log;
use support::scim::{create, entra_user, made, patch_of, scim_as, send};
use support::{Client, TestApi};

/// The knowledge manager's role on the south team and its sub-units.
fn knowledge_on_south() -> Value {
    json!({
        "roleId": role::KNOWLEDGE_MANAGER,
        "scope": { "type": "org_unit", "orgUnitId": unit::TEAM_SOUTH, "includeDescendants": true },
    })
}

/// Whether `session`'s account may write the shared memory now.
async fn writes_memory(session: &Client<'_>) -> bool {
    let me = session.get("/auth/me").await.json();
    permissions(&me).contains(&"memory:write".to_string())
}

/// The administration's view of the group `id`.
async fn listed(paul: &Client<'_>, id: &str) -> Value {
    let groups = paul.get("/admin/scim/groups").await;
    assert_eq!(groups.status, StatusCode::OK, "{}", groups.text());
    groups.json()["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("group {id} listed"))
}

/// The last audit entry `action` of the group `id`.
async fn last_entry(paul: &Client<'_>, action: &str, id: &str) -> Value {
    audit_log(paul)
        .await
        .into_iter()
        .find(|entry| entry["action"] == action && entry["resourceId"] == id)
        .unwrap_or_else(|| panic!("{action} audited"))
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_group_gives_its_members_a_role_while_they_are_in_it() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let first = create_account(&paul, "groupe.premiere").await;
    let second = create_account(&paul, "groupe.seconde").await;
    let first_session = api.sign_in_with(&first.email, &first.password).await;
    let second_session = api.sign_in_with(&second.email, &second.password).await;
    let (_, secret) = made(&paul, "Microsoft Entra ID").await;
    let token = Some(secret.as_str());
    let group = json!({
        "displayName": "Référents connaissances",
        "members": [{ "value": first.id }]
    });
    let made_group = send(&api, token, Method::POST, "/Groups", &group).await;
    assert_eq!(
        made_group.status,
        StatusCode::CREATED,
        "{}",
        made_group.text()
    );
    let id = made_group.json()["id"].as_str().unwrap().to_string();
    let path = format!("/Groups/{id}");
    let shown = listed(&paul, &id).await;
    assert_eq!(shown["name"], "Référents connaissances");
    assert_eq!(shown["members"], 1);
    assert_eq!(shown["roles"], json!([]));
    assert!(!writes_memory(&first_session).await);

    // Given the role: its member holds it at once.
    let roles = format!("/admin/scim/groups/{id}/roles");
    let given = paul.post(&roles, knowledge_on_south()).await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let association = given.json()["id"].as_str().unwrap().to_string();
    assert!(writes_memory(&first_session).await);
    let audited = last_entry(&paul, "scim_group.role_given", &id).await;
    assert_eq!(audited["actorType"], "user");
    assert_eq!(audited["metadata"]["associationId"], association);
    assert_eq!(audited["metadata"]["role"], "knowledge_manager");
    assert_eq!(audited["metadata"]["holders"], 1);
    assert!(!audited.to_string().contains("Référents"), "{audited}");
    let shown = listed(&paul, &id).await;
    assert_eq!(shown["roles"][0]["id"], association);
    assert_eq!(shown["roles"][0]["roleId"], json!(role::KNOWLEDGE_MANAGER));
    assert_eq!(shown["roles"][0]["holders"], 1);
    assert_eq!(
        shown["roles"][0]["scope"],
        knowledge_on_south()["scope"],
        "{shown}"
    );

    // Shown with its group in the directory, and not revoked on its own.
    let entry = directory_entry(&paul, first.id).await;
    let from_group = entry["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["scimGroupId"] == id)
        .cloned()
        .expect("assignment from the group");
    let label = from_group["label"].as_str().unwrap();
    assert!(
        label.ends_with("(groupe « Référents connaissances »)"),
        "{label}"
    );
    let revoke = format!("/admin/assignments/{}", from_group["id"].as_str().unwrap());
    let refused = paul.delete(&revoke).await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert!(writes_memory(&first_session).await);

    // A member the provider adds holds it; one it removes loses it.
    let swap = patch_of(json!([
        { "op": "add", "path": "members", "value": [{ "value": second.id }] },
        { "op": "remove", "path": "members", "value": [{ "value": first.id }] }
    ]));
    let swapped = send(&api, token, Method::PATCH, &path, &swap).await;
    assert_eq!(swapped.status, StatusCode::OK, "{}", swapped.text());
    assert!(writes_memory(&second_session).await);
    assert!(!writes_memory(&first_session).await);
    let audited = last_entry(&paul, "scim_group.updated", &id).await;
    assert_eq!(audited["metadata"]["assignmentsGiven"], 1);
    assert_eq!(audited["metadata"]["assignmentsTaken"], 1);
    assert_eq!(listed(&paul, &id).await["roles"][0]["holders"], 1);

    // Withdrawn from the group: nobody holds it through it.
    let withdrawn = paul
        .delete(&format!("/admin/scim/group-roles/{association}"))
        .await;
    assert_eq!(withdrawn.status, StatusCode::OK, "{}", withdrawn.text());
    assert!(!writes_memory(&second_session).await);
    let audited = last_entry(&paul, "scim_group.role_withdrawn", &id).await;
    assert_eq!(audited["metadata"]["associationId"], association);
    assert_eq!(audited["metadata"]["holders"], 1);
    assert_eq!(listed(&paul, &id).await["roles"], json!([]));
    let again = paul
        .delete(&format!("/admin/scim/group-roles/{association}"))
        .await;
    assert_eq!(again.status, StatusCode::NOT_FOUND, "{}", again.text());

    // Given again, then the group deleted: gone with it.
    let given = paul.post(&roles, knowledge_on_south()).await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    assert!(writes_memory(&second_session).await);
    let deleted = scim_as(&api, token, Method::DELETE, &path, None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
    assert!(!writes_memory(&second_session).await);
    let audited = last_entry(&paul, "scim_group.deleted", &id).await;
    assert_eq!(audited["metadata"]["assignmentsTaken"], 1);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_account_the_provider_removes_loses_what_its_groups_give() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, secret) = made(&paul, "Okta").await;
    let token = Some(secret.as_str());
    let created = create(
        &api,
        token,
        &entra_user("ines.roy@neo-maintenance.example", "okta-ines"),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let account = created.json()["id"].as_str().unwrap().to_string();
    let group = json!({ "displayName": "Directeurs", "members": [{ "value": account }] });
    let made_group = send(&api, token, Method::POST, "/Groups", &group).await;
    assert_eq!(
        made_group.status,
        StatusCode::CREATED,
        "{}",
        made_group.text()
    );
    let id = made_group.json()["id"].as_str().unwrap().to_string();
    let director = json!({ "roleId": role::DIRECTOR, "scope": { "type": "tenant" } });
    let given = paul
        .post(&format!("/admin/scim/groups/{id}/roles"), director)
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let holds = |entry: &Value| {
        entry["assignments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["roleId"] == json!(role::DIRECTOR))
    };
    let account_id = account.parse().unwrap();
    assert!(holds(&directory_entry(&paul, account_id).await));

    // Removed by the provider: out of its groups, without their role.
    let removed = scim_as(
        &api,
        token,
        Method::DELETE,
        &format!("/Users/{account}"),
        None,
    )
    .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT, "{}", removed.text());
    assert!(!holds(&directory_entry(&paul, account_id).await));
    let audited = last_entry(&paul, "user.disabled", &account).await;
    assert_eq!(audited["metadata"]["groupsLeft"], 1);
    assert_eq!(audited["metadata"]["assignmentsTaken"], 1);
    let shown = listed(&paul, &id).await;
    assert_eq!(shown["members"], 0);
    assert_eq!(shown["roles"][0]["holders"], 0);

    let deleted = scim_as(&api, token, Method::DELETE, &format!("/Groups/{id}"), None).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
}
