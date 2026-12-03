//! What a company's screens offer of the permission catalog (issue #304):
//! the permissions of a connector type only where the company has one of
//! its connectors, as the demo company does; a permission one of its roles
//! still grants stays offered without it, so that it can be taken away.

mod support;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept};
use support::companies::create;
use support::{Client, TestApi};

/// The permissions `client` reads at `path`, in `key`, by their `field`.
async fn offered(client: &Client<'_>, path: &str, key: &str, field: Option<&str>) -> Vec<String> {
    let read = client.get(path).await;
    assert_eq!(read.status, StatusCode::OK, "{path}: {}", read.text());
    let body = read.json();
    let entries = body[key].as_array().unwrap();
    entries
        .iter()
        .map(|entry: &Value| match field {
            Some(field) => entry[field].as_str().unwrap().to_owned(),
            None => entry.as_str().unwrap().to_owned(),
        })
        .collect()
}

/// Every place the administration offers permissions: roles, tool
/// policies, access policies and their domains.
async fn everywhere(client: &Client<'_>) -> Vec<String> {
    let mut all = offered(client, "/admin/roles", "catalog", Some("permission")).await;
    all.extend(
        offered(
            client,
            "/admin/connectors",
            "permissions",
            Some("permission"),
        )
        .await,
    );
    all.extend(offered(client, "/admin/policies", "permissions", Some("permission")).await);
    all.extend(offered(client, "/admin/policies", "domains", None).await);
    all
}

fn of_the_demo(permissions: &[String]) -> Vec<&str> {
    permissions
        .iter()
        .map(String::as_str)
        .filter(|p| p.starts_with("intervention") || p.starts_with("planning"))
        .collect()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_connector_s_permissions_are_offered_where_the_company_has_it() {
    let api = TestApi::start().await;
    let acme = create(
        &api,
        "acme-catalogue",
        "jeanne.martin@acme-catalogue.example",
    )
    .await;
    let accepted = accept(&api, &acme.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.session_from(&accepted);
    let paul = api.sign_in(user::PAUL).await;

    // A company without the demo connector is offered none of its
    // permissions; the demo company, which has it, is offered them.
    assert_eq!(of_the_demo(&everywhere(&jeanne).await), Vec::<&str>::new());
    let demo = everywhere(&paul).await;
    for permission in ["intervention:read", "planning:apply", "intervention"] {
        assert!(of_the_demo(&demo).contains(&permission), "{permission}");
    }
    assert!(
        offered(&jeanne, "/admin/roles", "catalog", Some("permission"))
            .await
            .contains(&"agent:use".to_owned())
    );

    // A role that grants one keeps it offered, alone, until taken away.
    let created = jeanne
        .post(
            "/admin/roles",
            json!({ "name": "Ancien rôle", "permissions": ["agent:use", "intervention:read"] }),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["id"].as_str().unwrap().to_owned();
    let roles = offered(&jeanne, "/admin/roles", "catalog", Some("permission")).await;
    assert_eq!(of_the_demo(&roles), ["intervention:read"]);
    let changed = jeanne
        .patch(
            &format!("/admin/roles/{id}"),
            json!({ "permissions": ["agent:use"] }),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.text());
    assert_eq!(of_the_demo(&everywhere(&jeanne).await), Vec::<&str>::new());
}
