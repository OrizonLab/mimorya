//! The catalogue of connectors (ADR-248): an administrator of the whole
//! company reads its applications, the platform's then those given after
//! them, and adds one in one click: its MCP server added as if typed, marked
//! with the application, and its OAuth declared as the catalogue says — the
//! platform registering its own client, or the client typed — for each
//! person to authorize; a token, for an application authorized so, typed
//! with it and kept sealed. Once added, the catalogue names the company's
//! connector; it is not added twice, and once deleted it is added again.

use crate::support;

use axum::http::StatusCode;
use mimorya_connectors::testing::{
    CLIENT_ID, CLIENT_SECRET, FakeAuthorizationServer, OAuthQuirk, serve_demo_docs_http,
    serve_oauth_mcp_http,
};
use mimorya_core::demo::{tenant, user};
use serde_json::{Value, json};
use support::TestApi;
use support::catalog::{
    CATALOG, add, application, client, registered, shown, start, token, try_add,
};
use support::connector_sessions::runs_see;
use support::mcp::{TOKEN, listed};
use support::person_authorizations::{PERSON_AUTHORIZED, person_authorize, person_kept};
use support::sso::location;

/// The audit entries `action` of the connector `id`: their metadata.
async fn audited(api: &TestApi, id: &str, action: &str) -> Vec<Value> {
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let rows: Vec<Value> = sqlx::query_scalar(
        "select metadata from audit_log where resource_id = $1 and action = $2 order by id",
    )
    .bind(id)
    .bind(action)
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    rows
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_application_is_added_in_one_click_and_each_person_authorizes_it() {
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

    // The platform's applications first, then the tests' one, not added.
    let read = paul.get(CATALOG).await.json();
    let keys: Vec<&str> = read["applications"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["key"].as_str().unwrap())
        .collect();
    assert!(
        keys.contains(&"github") && keys.contains(&"notion"),
        "{keys:?}"
    );
    assert_eq!(keys.last(), Some(&"classeur"));
    let back = paul.get("/admin/connectors").await.json()["oauthRedirectUri"].clone();
    assert_eq!(read["oauthRedirectUri"], back);
    assert_eq!(read["secretsAvailable"], true);
    let github = shown(&paul, "github").await;
    assert_eq!(github["authorization"], "client");
    assert_eq!(github["perPerson"], true);
    assert!(github["steps"].as_str().is_some_and(|s| !s.is_empty()));
    let stripe = shown(&paul, "stripe").await;
    assert_eq!(stripe["authorization"], "token");
    assert_eq!(stripe["perPerson"], false);
    let offered = shown(&paul, "classeur").await;
    assert_eq!(offered["authorization"], "registered");
    assert_eq!(offered["categoryLabel"], "Fichiers");
    assert_eq!(offered["perPerson"], true);
    assert!(offered["steps"].is_null());
    assert!(offered["note"].as_str().is_some());
    assert!(offered["added"].is_null());

    // Added: the server as typed, the platform's client registered there,
    // for each person.
    let added = add(&paul, "classeur", json!({})).await;
    let id = added["id"].as_str().unwrap().to_string();
    assert!(added["problem"].is_null(), "{added}");
    assert_eq!(added["oauth"]["registered"], true, "{added}");
    assert_eq!(added["oauth"]["perPerson"], true);
    assert_eq!(authority.registered().len(), 1);
    let instance = listed(&paul, &id).await;
    assert_eq!(instance["mcp"]["url"], server.url.as_str());
    assert_eq!(instance["mcp"]["prefix"], "classeur");
    assert_eq!(instance["enabled"], true);
    assert_eq!(instance["mcp"]["oauth"]["registered"], true);
    assert_eq!(shown(&paul, "classeur").await["added"], id.as_str());
    let created = audited(&api, &id, "connector.created").await;
    assert_eq!(created[0]["catalogKey"], "classeur");

    // Marc authorizes it for himself; his runs see its tools.
    assert_eq!(
        location(&person_authorize(&marc, &authority, &id).await),
        PERSON_AUTHORIZED
    );
    let kept = person_kept(&api, &id, user::MARC).await.expect("kept");
    assert!(authority.accepts(&kept, &server.url));
    assert!(runs_see(&api, "classeur").await);

    // Not added twice; deleted, it is added again.
    let twice = try_add(&paul, "classeur", json!({})).await;
    assert_eq!(twice.status, StatusCode::CONFLICT);
    assert!(twice.text().contains("déjà ajoutée"), "{}", twice.text());
    assert_eq!(authority.registered().len(), 1);
    let deleted = paul.delete(&format!("/admin/connectors/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
    assert!(shown(&paul, "classeur").await["added"].is_null());
    let again = add(&paul, "classeur", json!({})).await;
    assert_ne!(again["id"], id.as_str());
    assert_eq!(shown(&paul, "classeur").await["added"], again["id"]);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_application_authorized_by_a_token_is_added_with_it_kept_sealed() {
    let url = serve_demo_docs_http(Some(TOKEN)).await;
    let api = start(vec![application("procedures", "docs", &url, token())]).await;
    let paul = api.sign_in(user::PAUL).await;

    let added = add(&paul, "procedures", json!({ "token": TOKEN })).await;
    let id = added["id"].as_str().unwrap().to_string();
    assert!(
        added["oauth"].is_null() && added["problem"].is_null(),
        "{added}"
    );
    let instance = listed(&paul, &id).await;
    assert_eq!(instance["mcp"]["tokenStored"], true, "{instance}");
    assert!(runs_see(&api, "docs").await);
    // Never shown nor audited.
    let read = paul.get("/admin/connectors").await.text();
    assert!(!read.contains(TOKEN) && !added.to_string().contains(TOKEN));
    let created = audited(&api, &id, "connector.created").await;
    assert_eq!(created[0]["catalogKey"], "procedures");
    assert!(!format!("{created:?}").contains(TOKEN));
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_application_authorized_with_a_client_takes_the_one_typed() {
    let authority = FakeAuthorizationServer::start().await;
    let server = serve_oauth_mcp_http(&authority, OAuthQuirk::None).await;
    let api = start(vec![application(
        "dossiers",
        "dossiers",
        &server.url,
        client(),
    )])
    .await;
    let paul = api.sign_in(user::PAUL).await;
    let lea = api.sign_in(user::LEA).await;

    let typed = json!({ "clientId": CLIENT_ID, "clientSecret": CLIENT_SECRET });
    let added = add(&paul, "dossiers", typed).await;
    let id = added["id"].as_str().unwrap().to_string();
    let oauth = &added["oauth"];
    assert_eq!(oauth["registered"], false, "{added}");
    assert_eq!(oauth["clientId"], CLIENT_ID);
    assert_eq!(oauth["clientSecretStored"], true);
    assert_eq!(oauth["perPerson"], true);
    assert!(authority.registered().is_empty());
    assert!(!added.to_string().contains(CLIENT_SECRET));
    let declared = audited(&api, &id, "connector.oauth_declared").await;
    assert_eq!(declared.len(), 1);
    assert!(!format!("{declared:?}").contains(CLIENT_SECRET));

    assert_eq!(
        location(&person_authorize(&lea, &authority, &id).await),
        PERSON_AUTHORIZED
    );
    let kept = person_kept(&api, &id, user::LEA).await.expect("kept");
    assert!(authority.accepts(&kept, &server.url));
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_publisher_that_refuses_the_platform_s_client_leaves_the_connector_to_declare() {
    let closed = FakeAuthorizationServer::start().await;
    closed.set(|settings| settings.registration = false);
    let server = serve_oauth_mcp_http(&closed, OAuthQuirk::None).await;
    let api = start(vec![application(
        "ferme",
        "ferme",
        &server.url,
        registered(),
    )])
    .await;
    let paul = api.sign_in(user::PAUL).await;

    // Added, its reason said, no OAuth declared.
    let added = add(&paul, "ferme", json!({})).await;
    let id = added["id"].as_str().unwrap().to_string();
    assert!(added["oauth"].is_null(), "{added}");
    assert!(
        added["problem"]
            .as_str()
            .is_some_and(|problem| !problem.is_empty()),
        "{added}"
    );
    let instance = listed(&paul, &id).await;
    assert!(instance["mcp"]["oauth"].is_null());
    assert_eq!(shown(&paul, "ferme").await["added"], id.as_str());
    // Declared from its card with a client typed by hand.
    let typed = json!({ "clientId": CLIENT_ID, "clientSecret": CLIENT_SECRET });
    let declared = paul
        .put(&format!("/admin/connectors/{id}/oauth"), typed)
        .await;
    assert_eq!(declared.status, StatusCode::OK, "{}", declared.text());
}
