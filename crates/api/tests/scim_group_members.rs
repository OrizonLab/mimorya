//! What the administration reads of a group the identity provider sends
//! (ADR-260): its members, newest first, each with the associations whose
//! role it holds through the group, so that a member left out, which a
//! token put there without the power to give the role (ADR-259), is seen
//! as such; whether the reader is a member, whose roles another
//! administrator sets; and how many groups give each role, which keeps it.
//! Its members' names and addresses are read with the directory's
//! permission too.

mod support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::{role, user};
use serde_json::{Value, json};
use support::TestApi;
use support::accounts::assignment_of;
use support::scim::{made, patch_of, send};
use uuid::Uuid;

/// The operation that adds the account `member` to a group.
fn adding(member: Uuid) -> Value {
    patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": member }] }]))
}

/// The group `id` as `groups` (`GET /admin/scim/groups`) lists it.
fn group_in(groups: &Value, id: &str) -> Value {
    groups["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("{id} listed: {groups}"))
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_administrator_reads_a_group_s_members_and_what_each_holds() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, paul_secret) = made(&paul, "Microsoft Entra ID").await;
    let paul_token = Some(paul_secret.as_str());

    // Claire manages the company's accounts, and does not grant roles: the
    // members her token puts in a group receive none of its roles.
    let accounts = paul
        .post(
            "/admin/roles",
            json!({ "name": "Gestion des comptes", "permissions": ["user:manage"] }),
        )
        .await;
    assert_eq!(accounts.status, StatusCode::CREATED, "{}", accounts.text());
    let granted = paul
        .post(
            &format!("/admin/users/{}/assignments", user::CLAIRE),
            json!({ "roleId": accounts.json()["id"], "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    let claire = api.sign_in(user::CLAIRE).await;
    let (_, claire_secret) = made(&claire, "Entra ID de Claire").await;

    let group = json!({ "displayName": "Référents", "members": [{ "value": user::HUGO }] });
    let created = send(&api, Some(&claire_secret), Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_string();
    let added = send(
        &api,
        paul_token,
        Method::PATCH,
        &format!("/Groups/{id}"),
        &adding(user::LUCAS),
    )
    .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    let members = format!("/admin/scim/groups/{id}/members");

    // Before any association: both members, the newest first, holding
    // nothing through the group.
    let read = paul.get(&members).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.text());
    let read = read.json();
    assert_eq!(read["cutAt"], Value::Null, "{read}");
    let listed: Vec<&Value> = read["members"].as_array().unwrap().iter().collect();
    assert_eq!(listed.len(), 2, "{read}");
    assert_eq!(listed[0]["id"], json!(user::LUCAS), "{read}");
    assert_eq!(listed[1]["id"], json!(user::HUGO), "{read}");
    assert_eq!(
        listed[0]["email"], "lucas.petit@neo-maintenance.example",
        "{read}"
    );
    assert_eq!(listed[0]["status"], "active", "{read}");
    assert!(listed.iter().all(|m| m["roles"] == json!([])), "{read}");

    // The group gives the knowledge manager's role: Lucas, whom Paul's
    // token put there, holds it; Hugo, whom Claire's did, is left out.
    let given = paul
        .post(
            &format!("/admin/scim/groups/{id}/roles"),
            json!({ "roleId": role::KNOWLEDGE_MANAGER, "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let association = given.json()["id"].clone();
    let read = paul.get(&members).await.json();
    let roles_of = |member: Uuid| {
        read["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["id"] == json!(member))
            .map(|m| m["roles"].clone())
            .unwrap()
    };
    assert_eq!(roles_of(user::LUCAS), json!([association]), "{read}");
    assert_eq!(roles_of(user::HUGO), json!([]), "{read}");
    let shown = group_in(&paul.get("/admin/scim/groups").await.json(), &id);
    assert_eq!(shown["members"], 2, "{shown}");
    assert_eq!(shown["roles"][0]["holders"], 1, "{shown}");
    assert_eq!(shown["includesYou"], false, "{shown}");

    // The role says a group gives it: it is not deleted while one does.
    let roles = paul.get("/admin/roles").await.json();
    let knowledge = roles["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == json!(role::KNOWLEDGE_MANAGER))
        .cloned()
        .unwrap();
    assert_eq!(knowledge["groups"], 1, "{knowledge}");

    // A group Paul is in says so to him; the others do not.
    let direction = json!({ "displayName": "Direction", "members": [{ "value": user::PAUL }] });
    let created = send(&api, paul_token, Method::POST, "/Groups", &direction).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let direction = created.json()["id"].as_str().unwrap().to_string();
    let shown = group_in(&paul.get("/admin/scim/groups").await.json(), &direction);
    assert_eq!(shown["includesYou"], true, "{shown}");
    let shown = group_in(&paul.get("/admin/scim/groups").await.json(), &id);
    assert_eq!(shown["includesYou"], false, "{shown}");

    // Read by who grants roles company-wide only; Claire does not.
    assert_eq!(claire.get(&members).await.status, StatusCode::FORBIDDEN);

    // Granting roles, Claire reads them; without the directory's
    // permission, the names and addresses stay hidden, the groups do not.
    let roles = paul
        .post(
            "/admin/roles",
            json!({ "name": "Gestion des rôles", "permissions": ["role:manage"] }),
        )
        .await;
    assert_eq!(roles.status, StatusCode::CREATED, "{}", roles.text());
    let granted = paul
        .post(
            &format!("/admin/users/{}/assignments", user::CLAIRE),
            json!({ "roleId": roles.json()["id"], "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    let claire = api.sign_in(user::CLAIRE).await;
    let read = claire.get(&members).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.text());
    let base = assignment_of(&paul, user::CLAIRE, role::MEMBER).await;
    let withdrawn = paul.delete(&format!("/admin/assignments/{base}")).await;
    assert_eq!(withdrawn.status, StatusCode::OK, "{}", withdrawn.text());
    let claire = api.sign_in(user::CLAIRE).await;
    assert_eq!(
        claire.get("/admin/users").await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(claire.get(&members).await.status, StatusCode::FORBIDDEN);
    assert_eq!(
        claire.get("/admin/scim/groups").await.status,
        StatusCode::OK
    );
}
