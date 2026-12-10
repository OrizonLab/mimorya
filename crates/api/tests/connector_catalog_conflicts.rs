//! What stops an application of the catalogue of connectors from being
//! added (ADR-248), nothing added nor registered at its publisher: a server
//! the company added by hand under its name or its prefix, and the same
//! application added twice at once, the second told it is added already.

use crate::support;

use axum::http::StatusCode;
use mimorya_connectors::testing::{FakeAuthorizationServer, OAuthQuirk, serve_oauth_mcp_http};
use mimorya_core::demo::user;
use serde_json::json;
use support::catalog::{application, connectors, registered, shown, start, try_add};
use support::mcp::{add as add_by_hand, mcp_body};

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_server_added_by_hand_keeps_its_name_and_its_prefix() {
    let authority = FakeAuthorizationServer::start().await;
    let server = serve_oauth_mcp_http(&authority, OAuthQuirk::None).await;
    let api = start(vec![application(
        "classeur-pris",
        "classeur",
        &server.url,
        registered(),
    )])
    .await;
    let paul = api.sign_in(user::PAUL).await;
    // Its name is « Application classeur ».
    for (name, prefix, refusal) in [
        ("Serveur des fichiers", "classeur", "préfixe"),
        ("Application classeur", "fichiers", "porte déjà ce nom"),
    ] {
        let by_hand = add_by_hand(&paul, mcp_body(name, prefix, &server.url, None)).await;
        let before = connectors(&paul).await;
        let refused = try_add(&paul, "classeur-pris", json!({})).await;
        assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
        assert!(refused.text().contains(refusal), "{}", refused.text());
        assert_eq!(connectors(&paul).await, before);
        assert!(shown(&paul, "classeur-pris").await["added"].is_null());
        let deleted = paul.delete(&format!("/admin/connectors/{by_hand}")).await;
        assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
    }
    assert!(authority.registered().is_empty());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_same_application_added_twice_at_once_is_added_once() {
    let authority = FakeAuthorizationServer::start().await;
    let server = serve_oauth_mcp_http(&authority, OAuthQuirk::None).await;
    let api = start(vec![application(
        "classeur-double",
        "double",
        &server.url,
        registered(),
    )])
    .await;
    let paul = api.sign_in(user::PAUL).await;
    let before = connectors(&paul).await;
    let (first, second) = tokio::join!(
        try_add(&paul, "classeur-double", json!({})),
        try_add(&paul, "classeur-double", json!({})),
    );
    let (added, refused) = if first.status == StatusCode::CREATED {
        (first, second)
    } else {
        (second, first)
    };
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.text());
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert!(
        refused.text().contains("déjà ajoutée"),
        "{}",
        refused.text()
    );
    assert_eq!(connectors(&paul).await, before + 1);
    // Only the connector added was registered at the publisher.
    assert_eq!(authority.registered().len(), 1);
    let id = added.json()["id"].as_str().expect("id").to_string();
    assert_eq!(shown(&paul, "classeur-double").await["added"], json!(id));
    let deleted = paul.delete(&format!("/admin/connectors/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}
