//! The operator's applications of the catalogue of connectors (ADR-249): a
//! file `<key>.json` in `MIMORYA_CONNECTOR_CATALOG_DIR`, offered after the
//! platform's applications and added in one click as theirs are; one the
//! catalogue refuses, or a folder the API cannot read, stops the start.

use crate::support;

use std::fs;
use std::path::PathBuf;

use axum::http::StatusCode;
use mimorya_connectors::testing::{FakeAuthorizationServer, OAuthQuirk, serve_oauth_mcp_http};
use mimorya_core::demo::user;
use serde_json::json;
use support::TestApi;
use support::catalog::{CATALOG, add, connectors, shown};
use support::mcp::PRIVATE_DEPLOYMENT;

const KEY: &str = "MIMORYA_CONNECTOR_CATALOG_DIR";

/// An application of the operator at `url`, as its file holds it.
fn application(key: &str, prefix: &str, url: &str) -> String {
    json!({
        "key": key,
        "name": "Classeurs Nova",
        "publisher": "Atelier Nova",
        "category": "files",
        "summary": "Les classeurs de l’atelier : les chercher et les lire.",
        "url": url,
        "prefix": prefix,
        "authorization": { "kind": "registered", "holder": "person" },
        "note": "Un compte Atelier Nova est nécessaire.",
        "documentation": "https://docs.atelier-nova.example/mcp"
    })
    .to_string()
}

/// A folder of this test alone holding `file`, named `name`.
fn folder(test: &str, name: &str, file: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mimorya-apps-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join(name), file).unwrap();
    path
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_operator_s_application_is_offered_last_and_added_in_one_click() {
    let authority = FakeAuthorizationServer::start().await;
    let server = serve_oauth_mcp_http(&authority, OAuthQuirk::None).await;
    let file = application("nova-classeurs", "novaclasseurs", &server.url);
    let path = folder("offered", "nova-classeurs.json", &file);
    let mut env = PRIVATE_DEPLOYMENT.to_vec();
    env.push((KEY, path.to_str().unwrap()));
    let api = TestApi::start_with(&env).await;
    let _ = fs::remove_dir_all(&path);
    let paul = api.sign_in(user::PAUL).await;

    // After the platform's applications, as its file describes it.
    let read = paul.get(CATALOG).await.json();
    let applications = read["applications"].as_array().unwrap();
    let last = applications.last().unwrap();
    assert_eq!(last["key"], "nova-classeurs");
    assert!(applications.iter().any(|a| a["key"] == "github"));
    let shown_once = shown(&paul, "nova-classeurs").await;
    assert_eq!(shown_once["name"], "Classeurs Nova");
    assert_eq!(shown_once["publisher"], "Atelier Nova");
    assert_eq!(shown_once["perPerson"], true);
    assert!(shown_once["added"].is_null());

    // Added as a platform's application is: its client registered.
    let before = connectors(&paul).await;
    let added = add(&paul, "nova-classeurs", json!({})).await;
    let id = added["id"].as_str().expect("id").to_string();
    assert_eq!(connectors(&paul).await, before + 1);
    assert_eq!(authority.registered().len(), 1);
    assert_eq!(shown(&paul, "nova-classeurs").await["added"], json!(id));
    let deleted = paul.delete(&format!("/admin/connectors/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_application_that_breaks_the_catalogue_stops_the_start() {
    // The key of a platform's application.
    let file = application(
        "github",
        "novaclasseurs",
        "https://mcp.atelier-nova.example/mcp",
    );
    let path = folder("taken", "github.json", &file);
    let refused = TestApi::refused_start(&[(KEY, path.to_str().unwrap())]).await;
    let _ = fs::remove_dir_all(&path);
    assert!(
        refused.contains(&format!(
            "{KEY} : « github » : clé déjà prise dans le catalogue"
        )),
        "{refused}"
    );

    // A server on a private network, which this deployment does not reach.
    let file = application("nova-classeurs", "novaclasseurs", "http://127.0.0.1:9/mcp");
    let path = folder("private", "nova-classeurs.json", &file);
    let refused = TestApi::refused_start(&[(KEY, path.to_str().unwrap())]).await;
    let _ = fs::remove_dir_all(&path);
    assert!(
        refused.contains(&format!(
            "{KEY} : « nova-classeurs », adresse du serveur : Adresse en https:// attendue"
        )),
        "{refused}"
    );

    // A folder the API cannot read.
    let refused = TestApi::refused_start(&[(KEY, "/nonexistent/mimorya-applications")]).await;
    assert!(
        refused.contains(&format!(
            "{KEY} : dossier /nonexistent/mimorya-applications"
        )),
        "{refused}"
    );
}
