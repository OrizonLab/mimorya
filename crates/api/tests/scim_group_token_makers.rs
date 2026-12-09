//! A SCIM token outlives its maker's account (ADR-259, ADR-261). Disabled,
//! its maker holds nothing; erased, it is gone. Either way, the accounts
//! the token then puts in a group that gives a role become members without
//! it: the provider is never refused, the members the token added before
//! keep what they received, and each update's audit reason says why the
//! new ones are left out.

mod support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::{role, user};
use serde_json::{Value, json};
use support::accounts::{activate, create_account};
use support::audit_exports::audit_log;
use support::scim::{made, patch_of, send};
use support::{Client, TestApi};
use uuid::Uuid;

/// The operation that adds the account `member` to a group.
fn adding(member: Uuid) -> Value {
    patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": member }] }]))
}

/// How many members the group `id` holds, and how many of them hold its
/// role, as `GET /admin/scim/groups` lists them to `session`.
async fn counts(session: &Client<'_>, id: &str) -> (i64, i64) {
    let groups = session.get("/admin/scim/groups").await.json();
    let group = groups["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == id)
        .cloned()
        .unwrap();
    let holders = group["roles"][0]["holders"].as_i64().unwrap();
    (group["members"].as_i64().unwrap(), holders)
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_token_gives_no_role_once_its_maker_is_gone() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;

    // An account that manages the accounts and grants roles, company-wide,
    // makes a token.
    let rights =
        json!({ "name": "Approvisionnement", "permissions": ["user:manage", "role:manage"] });
    let rights = paul.post("/admin/roles", rights).await;
    assert_eq!(rights.status, StatusCode::CREATED, "{}", rights.text());
    let mut maker = create_account(&paul, "jetons.scim").await;
    let granted = paul
        .post(
            &format!("/admin/users/{}/assignments", maker.id),
            json!({ "roleId": rights.json()["id"], "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    let session = activate(&api, &mut maker).await;
    let (_, secret) = made(&session, "Entra ID").await;
    let token = Some(secret.as_str());

    // Its token fills a group that Paul makes give the member's role:
    // Marc, then Léa, receive it.
    let group = json!({ "displayName": "Équipe Sud", "members": [{ "value": user::MARC }] });
    let created = send(&api, token, Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_string();
    let path = format!("/Groups/{id}");
    let given = paul
        .post(
            &format!("/admin/scim/groups/{id}/roles"),
            json!({ "roleId": role::MEMBER, "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let added = send(&api, token, Method::PATCH, &path, &adding(user::LEA)).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    assert_eq!(counts(&paul, &id).await, (2, 2));

    // Its maker disabled holds nothing: Hugo is a member without the role.
    let disabled = paul
        .patch(
            &format!("/admin/users/{}", maker.id),
            json!({ "status": "disabled" }),
        )
        .await;
    assert_eq!(disabled.status, StatusCode::OK, "{}", disabled.text());
    let added = send(&api, token, Method::PATCH, &path, &adding(user::HUGO)).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    assert_eq!(counts(&paul, &id).await, (3, 2));

    // Its maker erased is gone: Lucas is a member without the role. Marc
    // and Léa keep it.
    let erased = paul
        .post(
            &format!("/admin/users/{}/erasure", maker.id),
            json!({ "confirmEmail": maker.email }),
        )
        .await;
    assert_eq!(erased.status, StatusCode::OK, "{}", erased.text());
    let added = send(&api, token, Method::PATCH, &path, &adding(user::LUCAS)).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    assert_eq!(counts(&paul, &id).await, (4, 2));

    // Each update names who is left out, and why, in its reason.
    let updates: Vec<Value> = audit_log(&paul)
        .await
        .into_iter()
        .filter(|e| e["action"] == "scim_group.updated" && e["resourceId"] == id.as_str())
        .collect();
    let left_out = |member: Uuid| {
        let entry = updates
            .iter()
            .find(|e| e["metadata"]["added"] == json!([member]))
            .expect("update audited");
        assert_eq!(entry["outcome"], "success", "{entry}");
        assert_eq!(entry["metadata"]["assignmentsGiven"], 0, "{entry}");
        assert_eq!(entry["metadata"]["leftOut"], json!([member]), "{entry}");
        entry["reason"].as_str().unwrap_or_default().to_string()
    };
    let disabled = left_out(user::HUGO);
    assert!(disabled.contains("(role:manage)"), "{disabled}");
    let gone = left_out(user::LUCAS);
    assert!(gone.contains("n’existe plus"), "{gone}");
}
