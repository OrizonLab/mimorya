//! What a SCIM token gives through the groups it fills (ADR-259, ADR-261):
//! whoever holds a token acts as the identity provider, and a token is made
//! by whoever manages the company's accounts. So the accounts a token puts
//! in a group that gives roles receive them only if its maker could make
//! the group give them, holding now on the whole company the right to grant
//! roles and each administration permission they give, and never its maker
//! through their own token; the others are members all the same, without
//! the roles, and the provider is never refused. A group that gives no role
//! gives a role it is later associated with only to the members such a
//! token put there. Each update names those left out and why, never the
//! group's name.

mod support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::{role, user};
use serde_json::{Value, json};
use support::audit_exports::audit_log;
use support::scim::{made, patch_of, send};
use support::{Client, TestApi};
use uuid::Uuid;

/// The operation that adds the account `member` to a group.
fn adding(member: Uuid) -> Value {
    patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": member }] }]))
}

/// The operation that takes the account `member` out of a group.
fn removing(member: Uuid) -> Value {
    patch_of(json!([{ "op": "remove", "path": "members", "value": [{ "value": member }] }]))
}

/// The group `id` as `GET /admin/scim/groups` lists it to `session`.
async fn listed(session: &Client<'_>, id: &str) -> Value {
    session.get("/admin/scim/groups").await.json()["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == id)
        .cloned()
        .unwrap()
}

/// Whether `session`'s account may grant roles now.
async fn grants_roles(session: &Client<'_>) -> bool {
    session.get("/admin/scim/groups").await.status == StatusCode::OK
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_token_gives_through_groups_no_more_than_its_maker() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, paul_secret) = made(&paul, "Microsoft Entra ID").await;
    let paul_token = Some(paul_secret.as_str());

    // Claire manages the company's accounts, and nothing else.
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
    let (claire_token_id, claire_secret) = made(&claire, "Entra ID de Claire").await;
    let claire_token = Some(claire_secret.as_str());

    // Paul makes the IT administrators' group give the technical
    // administrator's role.
    let group = json!({ "displayName": "Admins IT", "members": [{ "value": user::MARC }] });
    let created = send(&api, paul_token, Method::POST, "/Groups", &group).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_string();
    let path = format!("/Groups/{id}");
    let given = paul
        .post(
            &format!("/admin/scim/groups/{id}/roles"),
            json!({ "roleId": role::TENANT_ADMIN, "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());

    // Claire's token puts herself and Léa there, then replaces the members
    // with Hugo in too: each is a member, without the role, for she may not
    // make the group give it.
    for member in [user::CLAIRE, user::LEA] {
        let added = send(&api, claire_token, Method::PATCH, &path, &adding(member)).await;
        assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    }
    let replaced = json!({
        "displayName": "Admins IT",
        "members": [
            { "value": user::MARC },
            { "value": user::CLAIRE },
            { "value": user::LEA },
            { "value": user::HUGO },
        ],
    });
    let replaced = send(&api, claire_token, Method::PUT, &path, &replaced).await;
    assert_eq!(replaced.status, StatusCode::OK, "{}", replaced.text());
    assert_eq!(replaced.json()["members"].as_array().unwrap().len(), 4);
    assert!(!grants_roles(&claire).await);
    let lea = api.sign_in(user::LEA).await;
    assert!(!grants_roles(&lea).await);
    let hugo = api.sign_in(user::HUGO).await;
    assert!(!grants_roles(&hugo).await);

    // Paul's token puts Paul there too, without the role through it: he
    // holds it already, and now only reads the group's roles.
    let added = send(&api, paul_token, Method::PATCH, &path, &adding(user::PAUL)).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    let shown = listed(&paul, &id).await;
    assert_eq!(shown["members"], 5, "{shown}");
    assert_eq!(shown["roles"][0]["holders"], 1, "{shown}");
    assert_eq!(shown["includesYou"], true, "{shown}");

    // Taken out and put back by Paul's token, Léa holds what Paul may make
    // a group give.
    let removed = send(&api, paul_token, Method::PATCH, &path, &removing(user::LEA)).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
    let added = send(&api, paul_token, Method::PATCH, &path, &adding(user::LEA)).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    assert!(grants_roles(&lea).await);
    assert_eq!(listed(&paul, &id).await["roles"][0]["holders"], 2);

    // A group that gives no role takes anyone, Claire's token included:
    // herself and Hugo, before the group gives anything.
    let readers = json!({ "displayName": "Lecteurs", "members": [{ "value": user::HUGO }] });
    let readers = send(&api, claire_token, Method::POST, "/Groups", &readers).await;
    assert_eq!(readers.status, StatusCode::CREATED, "{}", readers.text());
    let readers_id = readers.json()["id"].as_str().unwrap().to_string();
    let readers = format!("/Groups/{readers_id}");
    let added = send(
        &api,
        claire_token,
        Method::PATCH,
        &readers,
        &adding(user::CLAIRE),
    )
    .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    let added = send(
        &api,
        paul_token,
        Method::PATCH,
        &readers,
        &adding(user::LUCAS),
    )
    .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    // Paul then makes it give the technical administrator's role: only
    // Lucas holds it, whom Paul's token put there. Claire and Hugo stay
    // members, without it.
    let given = paul
        .post(
            &format!("/admin/scim/groups/{readers_id}/roles"),
            json!({ "roleId": role::TENANT_ADMIN, "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(given.status, StatusCode::CREATED, "{}", given.text());
    let lucas = api.sign_in(user::LUCAS).await;
    assert!(grants_roles(&lucas).await);
    assert!(!grants_roles(&claire).await);
    assert!(!grants_roles(&hugo).await);
    let readers_shown = listed(&paul, &readers_id).await;
    assert_eq!(readers_shown["members"], 3, "{readers_shown}");
    assert_eq!(readers_shown["roles"][0]["holders"], 1, "{readers_shown}");
    let association = audit_log(&paul)
        .await
        .into_iter()
        .find(|entry| {
            entry["action"] == "scim_group.role_given" && entry["resourceId"] == readers_id
        })
        .unwrap();
    assert_eq!(association["metadata"]["leftOut"], 2, "{association}");

    // Nothing refused; each update names those left out and why, never
    // the group's name.
    let updates: Vec<Value> = audit_log(&paul)
        .await
        .into_iter()
        .filter(|entry| entry["action"] == "scim_group.updated" && entry["resourceId"] == id)
        .collect();
    assert!(
        updates.iter().all(|e| e["outcome"] == "success"),
        "{updates:?}"
    );
    let left_out = |token: &str, member: Uuid| {
        updates.iter().find(|e| {
            e["metadata"]["scimToken"] == token && e["metadata"]["leftOut"] == json!([member])
        })
    };
    let because = |entry: Option<&Value>| {
        entry.expect("left out audited")["metadata"]["leftOutBecause"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let token = claire_token_id.as_str();
    for member in [user::CLAIRE, user::LEA, user::HUGO] {
        assert!(left_out(token, member).is_some(), "{member}: {updates:?}");
    }
    assert!(
        because(left_out(token, user::CLAIRE)).contains("personne ne change ses propres droits")
    );
    assert!(because(left_out(token, user::LEA)).contains("(role:manage, "));
    let paul_own = updates
        .iter()
        .find(|e| e["metadata"]["leftOut"] == json!([user::PAUL]));
    assert!(because(paul_own).contains("personne ne change ses propres droits"));
    let lea_given = updates.iter().find(|e| {
        e["metadata"]["added"] == json!([user::LEA]) && e["metadata"].get("leftOut").is_none()
    });
    assert_eq!(
        lea_given.expect("Léa given")["metadata"]["assignmentsGiven"],
        1
    );
    assert!(!format!("{updates:?}").contains("Admins IT"));
}
