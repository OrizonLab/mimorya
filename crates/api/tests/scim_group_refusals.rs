//! What a group cannot be, and whose it is (ADR-258): a group needs a name
//! no other group of its company holds, without case, and an identifier at
//! the provider no other holds; its members are accounts SCIM sees, never
//! an unknown one nor another company's; its name never goes. A token
//! reaches its company's groups only: another company's are not there, by
//! identifier, name or page, to read, change or delete, and the same name
//! is theirs to take. A session proves nothing to SCIM.

use crate::support;

use axum::http::{Method, StatusCode};
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept};
use support::scim::{get, made, patch_of, refusal, scim_as, send};
use support::{TestApi, companies};
use uuid::Uuid;

/// The group the token `secret` creates from `body`: its path.
async fn created(api: &TestApi, secret: &str, body: Value) -> String {
    let made = send(api, Some(secret), Method::POST, "/Groups", &body).await;
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.text());
    format!("/Groups/{}", made.json()["id"].as_str().unwrap())
}

/// How many groups the token `secret` finds named `name` (URL-encoded).
async fn named(api: &TestApi, secret: &str, name: &str) -> Value {
    let path = format!("/Groups?filter=displayName%20eq%20%22{name}%22");
    let found = get(api, Some(secret), &path).await;
    assert_eq!(found.status, StatusCode::OK, "{}", found.text());
    found.json()["totalResults"].clone()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn what_a_group_cannot_be() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, secret) = made(&paul, "Okta").await;
    let token = Some(secret.as_str());
    let post = |body: Value| {
        let api = &api;
        async move { send(api, token, Method::POST, "/Groups", &body).await }
    };

    // Nameless, or a member that is no account of the company: refused,
    // nothing created.
    for body in [
        json!({ "externalId": "sans-nom" }),
        json!({ "displayName": "   " }),
        json!({ "displayName": "Refusé", "members": [{ "value": Uuid::new_v4() }] }),
        json!({ "displayName": "Refusé", "members": [{ "value": "pas-un-compte" }] }),
        json!({ "displayName": "Refusé", "members": "tous" }),
    ] {
        let refused = post(body.clone()).await;
        assert_eq!(
            refusal(&refused),
            (StatusCode::BAD_REQUEST, json!("invalidValue")),
            "{body}"
        );
    }
    assert_eq!(named(&api, &secret, "Refus%C3%A9").await, 0);

    // A name or an identifier another group holds.
    let first = created(
        &api,
        &secret,
        json!({ "displayName": "Techniciens", "externalId": "okta-1" }),
    )
    .await;
    let second = created(&api, &secret, json!({ "displayName": "Bureau" })).await;
    for body in [
        json!({ "displayName": "TECHNICIENS" }),
        json!({ "displayName": "Autre", "externalId": "okta-1" }),
    ] {
        let refused = post(body.clone()).await;
        assert_eq!(
            refusal(&refused),
            (StatusCode::CONFLICT, json!("uniqueness")),
            "{body}"
        );
    }
    for operations in [
        json!([{ "op": "replace", "path": "displayName", "value": "techniciens" }]),
        json!([{ "op": "add", "path": "externalId", "value": "okta-1" }]),
    ] {
        let refused = send(&api, token, Method::PATCH, &second, &patch_of(operations)).await;
        assert_eq!(
            refusal(&refused),
            (StatusCode::CONFLICT, json!("uniqueness"))
        );
    }
    let replaced = json!({ "displayName": "Techniciens" });
    let refused = send(&api, token, Method::PUT, &second, &replaced).await;
    assert_eq!(
        refusal(&refused),
        (StatusCode::CONFLICT, json!("uniqueness"))
    );
    // Renamed in its own case, it stays its own.
    let own = patch_of(json!([{ "op": "replace", "path": "displayName", "value": "TECHNICIENS" }]));
    let renamed = send(&api, token, Method::PATCH, &first, &own).await;
    assert_eq!(
        renamed.json()["displayName"],
        "TECHNICIENS",
        "{}",
        renamed.text()
    );

    // Its name never goes; a patch says what it does, as SCIM writes it.
    let cases = [
        (
            json!([{ "op": "remove", "path": "displayName" }]),
            "mutability",
        ),
        (
            json!([{ "op": "remove", "path": "members[display eq \"Marc\"]" }]),
            "invalidSyntax",
        ),
        (json!([]), "invalidSyntax"),
        (
            json!([{ "op": "add", "path": "members", "value": [{ "value": Uuid::new_v4() }] }]),
            "invalidValue",
        ),
    ];
    for (operations, kind) in cases {
        let refused = send(&api, token, Method::PATCH, &first, &patch_of(operations)).await;
        assert_eq!(
            refusal(&refused),
            (StatusCode::BAD_REQUEST, json!(kind)),
            "{kind}"
        );
    }
    let group = get(&api, token, &first).await.json();
    assert_eq!(group["displayName"], "TECHNICIENS");
    assert_eq!(group["members"], json!([]));

    // A filter it does not read; a group not there.
    let filter = get(&api, token, "/Groups?filter=displayName%20co%20%22T%22").await;
    assert_eq!(
        refusal(&filter),
        (StatusCode::BAD_REQUEST, json!("invalidFilter"))
    );
    for path in [
        format!("/Groups/{}", Uuid::new_v4()),
        "/Groups/inconnu".into(),
    ] {
        let missing = get(&api, token, &path).await;
        assert_eq!(refusal(&missing), (StatusCode::NOT_FOUND, Value::Null));
        assert_eq!(missing.json()["detail"], "Groupe introuvable");
    }
    for path in [first, second] {
        let deleted = scim_as(&api, token, Method::DELETE, &path, None).await;
        assert_eq!(deleted.status, StatusCode::NO_CONTENT, "{}", deleted.text());
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_token_reaches_its_company_s_groups_only() {
    let api = TestApi::start().await;
    let address = "jeanne.martin@acme-groupes.example";
    let company = companies::create(&api, "acme-groupes", address).await;
    let accepted = accept(&api, &company.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.sign_in_with(address, INVITED_PASSWORD).await;
    let paul = api.sign_in(user::PAUL).await;
    let (_, theirs) = made(&jeanne, "Okta Acme").await;
    let (_, ours) = made(&paul, "Entra Néo").await;
    let jeanne_id = get(&api, Some(&theirs), "/Users").await.json()["Resources"][0]["id"].clone();

    let group = json!({ "displayName": "Partagé", "members": [{ "value": user::MARC }] });
    let path = created(&api, &ours, group).await;

    // Not there for another company's token: not listed, not found by its
    // name, not read, changed nor deleted.
    let listed = get(&api, Some(&theirs), "/Groups").await.json();
    assert_eq!(listed["totalResults"], 0, "{listed}");
    let ours_listed = get(&api, Some(&ours), "/Groups").await.json();
    let resources = ours_listed["Resources"].as_array().unwrap();
    let group_id = path.trim_start_matches("/Groups/");
    assert!(
        resources.iter().any(|group| group["id"] == group_id),
        "{ours_listed}"
    );
    assert_eq!(named(&api, &theirs, "Partag%C3%A9").await, 0);
    let rename = patch_of(json!([{ "op": "replace", "path": "displayName", "value": "Pris" }]));
    for refused in [
        get(&api, Some(&theirs), &path).await,
        send(&api, Some(&theirs), Method::PATCH, &path, &rename).await,
        send(
            &api,
            Some(&theirs),
            Method::PUT,
            &path,
            &json!({ "displayName": "Pris" }),
        )
        .await,
        scim_as(&api, Some(&theirs), Method::DELETE, &path, None).await,
    ] {
        assert_eq!(refusal(&refused), (StatusCode::NOT_FOUND, Value::Null));
    }
    let ours_now = get(&api, Some(&ours), &path).await.json();
    assert_eq!(ours_now["displayName"], "Partagé");
    assert_eq!(ours_now["members"][0]["value"], json!(user::MARC));

    // Another company's account is no member, either way.
    let marc = json!({ "displayName": "Avec Marc", "members": [{ "value": user::MARC }] });
    let refused = send(&api, Some(&theirs), Method::POST, "/Groups", &marc).await;
    assert_eq!(
        refusal(&refused),
        (StatusCode::BAD_REQUEST, json!("invalidValue"))
    );
    let add =
        patch_of(json!([{ "op": "add", "path": "members", "value": [{ "value": jeanne_id }] }]));
    let refused = send(&api, Some(&ours), Method::PATCH, &path, &add).await;
    assert_eq!(
        refusal(&refused),
        (StatusCode::BAD_REQUEST, json!("invalidValue"))
    );

    // The same name is theirs to take.
    let same = json!({ "displayName": "Partagé", "members": [{ "value": jeanne_id }] });
    let their_path = created(&api, &theirs, same).await;
    assert_eq!(named(&api, &theirs, "Partag%C3%A9").await, 1);
    assert_eq!(named(&api, &ours, "Partag%C3%A9").await, 1);
    assert_eq!(
        refusal(&get(&api, Some(&ours), &their_path).await),
        (StatusCode::NOT_FOUND, Value::Null)
    );

    // Paul's session reads, creates and deletes no group.
    let scim_path = format!("/scim/v2{path}");
    for refused in [
        paul.get("/scim/v2/Groups").await,
        paul.post("/scim/v2/Groups", json!({ "displayName": "Session" }))
            .await,
        paul.patch(&scim_path, rename).await,
        paul.delete(&scim_path).await,
    ] {
        assert_eq!(
            refused.status,
            StatusCode::UNAUTHORIZED,
            "{}",
            refused.text()
        );
    }
    assert_eq!(named(&api, &ours, "Session").await, 0);
    let still = get(&api, Some(&ours), &path).await.json();
    assert_eq!(still["displayName"], "Partagé");
}
