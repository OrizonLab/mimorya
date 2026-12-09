//! What a SCIM token gives through the groups it fills (ADR-259): whoever
//! holds a token acts as the identity provider, and a token is made by
//! whoever manages the company's accounts. So a token puts accounts in a
//! group that gives roles only if its maker could make the group give
//! them, holding now on the whole company the right to grant roles and
//! each administration permission they give; and never puts its maker
//! there. A group that gives no role takes anyone, but gives a role it is
//! later associated with only to the members such a token put there. Each
//! refusal is audited, naming the token, never the group's name.

mod support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::{role, user};
use serde_json::{Value, json};
use support::audit_exports::audit_log;
use support::scim::{made, patch_of, refusal, send};
use support::{Client, TestApi, TestResponse};
use uuid::Uuid;

/// The operation that adds the account `member` to a group.
fn adding(member: Uuid) -> Value {
    patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": member }] }]))
}

/// The refusal's detail, after checking it is SCIM's 403.
fn forbidden(response: &TestResponse) -> String {
    assert_eq!(refusal(response), (StatusCode::FORBIDDEN, Value::Null));
    response.json()["detail"]
        .as_str()
        .unwrap_or_default()
        .to_string()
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

    // Claire's token puts nobody there: not herself, nor anyone else, for
    // she may not make the group give its role.
    for (member, said) in [
        (user::CLAIRE, "personne ne change ses propres droits"),
        (user::LEA, "(role:manage, "),
    ] {
        let refused = send(&api, claire_token, Method::PATCH, &path, &adding(member)).await;
        let detail = forbidden(&refused);
        assert!(detail.contains(said), "{detail}");
    }
    assert!(!grants_roles(&claire).await);
    let lea = api.sign_in(user::LEA).await;
    assert!(!grants_roles(&lea).await);
    // Not by replacing the members either.
    let replaced = json!({
        "displayName": "Admins IT",
        "members": [{ "value": user::MARC }, { "value": user::CLAIRE }],
    });
    let refused = send(&api, claire_token, Method::PUT, &path, &replaced).await;
    forbidden(&refused);
    assert!(!grants_roles(&claire).await);

    // Paul's token does not put Paul there, though he holds it all.
    let refused = send(&api, paul_token, Method::PATCH, &path, &adding(user::PAUL)).await;
    let detail = forbidden(&refused);
    assert!(
        detail.contains("personne ne change ses propres droits"),
        "{detail}"
    );
    // It puts Léa there: she holds what Paul may make a group give.
    let added = send(&api, paul_token, Method::PATCH, &path, &adding(user::LEA)).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    assert!(grants_roles(&lea).await);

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
    let hugo = api.sign_in(user::HUGO).await;
    assert!(!grants_roles(&hugo).await);
    let listed = paul.get("/admin/scim/groups").await.json();
    let listed = listed["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == readers_id.as_str())
        .unwrap()
        .clone();
    assert_eq!(listed["members"], 3, "{listed}");
    assert_eq!(listed["roles"][0]["holders"], 1, "{listed}");
    let association = audit_log(&paul)
        .await
        .into_iter()
        .find(|entry| {
            entry["action"] == "scim_group.role_given" && entry["resourceId"] == readers_id
        })
        .unwrap();
    assert_eq!(association["metadata"]["leftOut"], 2, "{association}");

    // Each refusal audited as denied, naming the token, not the group.
    let denied: Vec<Value> = audit_log(&paul)
        .await
        .into_iter()
        .filter(|entry| {
            entry["action"] == "scim_group.updated"
                && entry["outcome"] == "denied"
                && entry["resourceId"] == id
        })
        .collect();
    assert_eq!(denied.len(), 4, "{denied:?}");
    let by_claire = denied
        .iter()
        .filter(|entry| entry["metadata"]["scimToken"] == claire_token_id)
        .count();
    assert_eq!(by_claire, 3);
    assert!(!format!("{denied:?}").contains("Admins IT"));
}
