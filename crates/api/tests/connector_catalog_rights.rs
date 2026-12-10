//! Who adds an application of the catalogue of connectors, and what is
//! refused (ADR-248): an administrator of some teams, or a person who
//! administers nothing, neither reads the catalogue nor adds from it; an
//! application it does not hold is not found; what is typed is what its
//! authorization asks, or nothing is added; without the master key,
//! nothing is added, a public client neither. Each company adds for itself: one's connector is never
//! named in another's catalogue, nor stops it adding the same application.

use crate::support;

use axum::http::StatusCode;
use mimorya_connectors::testing::{
    CLIENT_ID, CLIENT_SECRET, FakeAuthorizationServer, OAuthQuirk, serve_demo_docs_http,
    serve_oauth_mcp_http,
};
use mimorya_core::demo::user;
use serde_json::json;
use support::TestApi;
use support::accounts::{INVITED_PASSWORD, accept, activate, create_partial_admin};
use support::catalog::{
    CATALOG, add, application, client, connectors, registered, shown, start, token, try_add,
};
use support::companies;
use support::mcp::TOKEN;

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_an_administrator_of_the_whole_company_reads_and_adds() {
    let authority = FakeAuthorizationServer::start().await;
    let server = serve_oauth_mcp_http(&authority, OAuthQuirk::None).await;
    let api = start(vec![application(
        "classeur",
        "classeur",
        &server.url,
        registered(),
    )])
    .await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let mut partial = create_partial_admin(&api, &paul, "admin.equipe.catalogue").await;
    let partial = activate(&api, &mut partial).await;
    let before = connectors(&paul).await;
    for someone in [&marc, &partial] {
        assert_eq!(someone.get(CATALOG).await.status, StatusCode::FORBIDDEN);
        let refused = try_add(someone, "classeur", json!({})).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
    }
    assert_eq!(connectors(&paul).await, before);
    assert!(authority.registered().is_empty());
    // An application the catalogue does not hold.
    let unknown = try_add(&paul, "absente", json!({})).await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    assert!(unknown.text().contains("introuvable"), "{}", unknown.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn what_is_typed_is_what_the_application_asks_or_nothing_is_added() {
    let authority = FakeAuthorizationServer::start().await;
    let server = serve_oauth_mcp_http(&authority, OAuthQuirk::None).await;
    let url = serve_demo_docs_http(Some(TOKEN)).await;
    let api = start(vec![
        application("inscrite", "inscrite", &server.url, registered()),
        application("saisie", "saisie", &server.url, client()),
        application("jeton", "jeton", &url, token()),
    ])
    .await;
    let paul = api.sign_in(user::PAUL).await;
    let before = connectors(&paul).await;
    for (key, typed, said) in [
        ("jeton", json!({}), "Jeton requis"),
        ("jeton", json!({ "token": "  " }), "Jeton requis"),
        (
            "jeton",
            json!({ "token": TOKEN, "clientId": CLIENT_ID }),
            "aucun client OAuth",
        ),
        ("inscrite", json!({ "token": TOKEN }), "aucun jeton"),
        (
            "inscrite",
            json!({ "clientId": CLIENT_ID }),
            "ne les donnez pas",
        ),
        ("saisie", json!({}), "Identifiant du client requis"),
        ("saisie", json!({ "token": TOKEN }), "aucun jeton"),
    ] {
        let refused = try_add(&paul, key, typed.clone()).await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{key} {typed}");
        assert!(
            refused.text().contains(said),
            "{key} {typed}: {}",
            refused.text()
        );
        assert!(!refused.text().contains(TOKEN));
    }
    // Unknown fields refused, like every body.
    let unknown = try_add(
        &paul,
        "jeton",
        json!({ "token": TOKEN, "url": "https://x" }),
    )
    .await;
    assert_eq!(unknown.status, StatusCode::BAD_REQUEST);
    assert_eq!(connectors(&paul).await, before);
    assert!(authority.registered().is_empty());
    for key in ["inscrite", "saisie", "jeton"] {
        assert!(shown(&paul, key).await["added"].is_null());
    }
    // A public client: an identifier alone.
    let public = add(&paul, "saisie", json!({ "clientId": CLIENT_ID })).await;
    assert_eq!(public["oauth"]["clientSecretStored"], false, "{public}");
    let id = public["id"].as_str().unwrap();
    let deleted = paul.delete(&format!("/admin/connectors/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn without_the_master_key_nothing_is_added() {
    let authority = FakeAuthorizationServer::start().await;
    let server = serve_oauth_mcp_http(&authority, OAuthQuirk::None).await;
    let url = serve_demo_docs_http(Some(TOKEN)).await;
    let applications = vec![
        application("inscrite", "inscrite", &server.url, registered()),
        application("saisie", "saisie", &server.url, client()),
        application("jeton", "jeton", &url, token()),
    ];
    let unkeyed = [("MIMORYA_MCP_ALLOW_PRIVATE_NETWORK", "true")];
    let api = TestApi::start_with_catalog(&unkeyed, applications).await;
    let paul = api.sign_in(user::PAUL).await;
    // The catalogue says so, for the screen to ask nothing it cannot keep.
    assert_eq!(paul.get(CATALOG).await.json()["secretsAvailable"], false);
    let before = connectors(&paul).await;
    for (key, typed) in [
        ("inscrite", json!({})),
        (
            "saisie",
            json!({ "clientId": CLIENT_ID, "clientSecret": CLIENT_SECRET }),
        ),
        // A public client too: no one could authorize it.
        ("saisie", json!({ "clientId": CLIENT_ID })),
        ("jeton", json!({ "token": TOKEN })),
    ] {
        let refused = try_add(&paul, key, typed).await;
        assert!(
            refused.status.is_client_error() || refused.status.is_server_error(),
            "{key}: {}",
            refused.status
        );
        assert!(
            refused.text().contains("MIMORYA_MASTER_KEY"),
            "{key}: {}",
            refused.text()
        );
    }
    assert_eq!(connectors(&paul).await, before);
    assert!(authority.registered().is_empty());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn each_company_adds_for_itself() {
    let url = serve_demo_docs_http(Some(TOKEN)).await;
    let api = start(vec![application("partagee", "partage", &url, token())]).await;
    let paul = api.sign_in(user::PAUL).await;
    let address = "jeanne@catalogue-acme.example";
    let company = companies::create(&api, "catalogue-acme", address).await;
    let accepted = accept(&api, &company.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.sign_in_with(address, INVITED_PASSWORD).await;

    let ours = add(&paul, "partagee", json!({ "token": TOKEN })).await;
    assert!(shown(&jeanne, "partagee").await["added"].is_null());
    let theirs = add(&jeanne, "partagee", json!({ "token": TOKEN })).await;
    assert_ne!(ours["id"], theirs["id"]);
    assert_eq!(shown(&paul, "partagee").await["added"], ours["id"]);
    assert_eq!(shown(&jeanne, "partagee").await["added"], theirs["id"]);
    // Neither reaches the other's connector.
    let elsewhere = format!("/admin/connectors/{}", ours["id"].as_str().unwrap());
    assert_eq!(
        jeanne.delete(&elsewhere).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(shown(&paul, "partagee").await["added"], ours["id"]);
    // Neither left to the tests that follow.
    for (admin, added) in [(&paul, &ours), (&jeanne, &theirs)] {
        let id = added["id"].as_str().unwrap();
        let deleted = admin.delete(&format!("/admin/connectors/{id}")).await;
        assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
    }
}
