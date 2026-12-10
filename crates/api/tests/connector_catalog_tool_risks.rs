//! The risks the server of an application of the catalogue declares of its
//! tools (ADR-250): proposed when an administrator tests the connector,
//! never in force until saved; then saved as any rule is. A server typed by
//! hand proposes none, even one declaring the same, nor does its trial; nor
//! does an application's connector moved to another address.

use crate::support;

use std::collections::HashMap;

use axum::http::StatusCode;
use mimorya_connectors::testing::{Quirk, serve_mcp_http};
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::catalog::{add, application, start, token};
use support::mcp::{TOKEN, add as add_by_hand, listed, mcp_body};
use support::{Client, TestApi};

const LIST: &str = "mcp_fichiers_list_files";
const ADD: &str = "mcp_fichiers_add_file";
const DELETE: &str = "mcp_fichiers_delete_file";
const RENAME: &str = "mcp_fichiers_rename_file";

/// The connector `id` tested: each tool's risk in force and the risk
/// proposed, by name.
async fn tested(admin: &Client<'_>, id: &str) -> HashMap<String, (Value, Value)> {
    let test = admin
        .post(&format!("/admin/connectors/{id}/test"), json!({}))
        .await;
    assert_eq!(test.status, StatusCode::OK, "{}", test.text());
    let test = test.json();
    assert_eq!(test["ok"], true, "{test}");
    proposals(&test)
}

fn proposals(test: &Value) -> HashMap<String, (Value, Value)> {
    test["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| {
            let name = tool["name"].as_str().expect("name").to_string();
            (name, (tool["risk"].clone(), tool["proposedRisk"].clone()))
        })
        .collect()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_risks_an_application_declares_are_proposed_then_saved() {
    let url = serve_mcp_http(Some(TOKEN), Quirk::AnnotatedTools).await;
    let api = start(vec![application("fichiers", "fichiers", &url, token())]).await;
    let paul = api.sign_in(user::PAUL).await;
    let added = add(&paul, "fichiers", json!({ "token": TOKEN })).await;
    let id = added["id"].as_str().expect("id").to_string();

    // What the server says of each tool, and nothing where it says nothing;
    // none in force: each still waits for a person's validation.
    let tools = tested(&paul, &id).await;
    assert_eq!(tools[LIST], (json!("write"), json!("read")));
    assert_eq!(tools[ADD], (json!("write"), json!("write")));
    assert_eq!(tools[DELETE], (json!("write"), json!("irreversible")));
    assert_eq!(tools[RENAME], (json!("write"), Value::Null));
    assert_eq!(listed(&paul, &id).await["toolPolicies"], json!({}));

    // Taken by the administrator: in force as any rule saved.
    let rules = json!({ "toolPolicies": {
        LIST: { "enabled": true, "risk": "read", "permissions": [] },
        ADD: { "enabled": true, "risk": "write", "permissions": [] },
        DELETE: { "enabled": true, "risk": "irreversible", "permissions": [] },
        RENAME: { "enabled": true, "risk": "write", "permissions": [] },
    } });
    let saved = paul.patch(&format!("/admin/connectors/{id}"), rules).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    let tools = tested(&paul, &id).await;
    assert_eq!(tools[LIST], (json!("read"), json!("read")));
    assert_eq!(
        tools[DELETE],
        (json!("irreversible"), json!("irreversible"))
    );
    let kept = listed(&paul, &id).await;
    assert_eq!(kept["toolPolicies"][LIST]["risk"], "read", "{kept}");
    // Each test proposes it again, whatever was saved instead.
    let rules = json!({ "toolPolicies": {
        LIST: { "enabled": true, "risk": "write", "permissions": [] },
    } });
    let saved = paul.patch(&format!("/admin/connectors/{id}"), rules).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    assert_eq!(
        tested(&paul, &id).await[LIST],
        (json!("write"), json!("read"))
    );
    let deleted = paul.delete(&format!("/admin/connectors/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_server_typed_by_hand_proposes_nothing() {
    let url = serve_mcp_http(Some(TOKEN), Quirk::AnnotatedTools).await;
    let api = TestApi::start_with(&support::mcp::PRIVATE_DEPLOYMENT).await;
    let paul = api.sign_in(user::PAUL).await;

    // Tried before it is added: its tools as they declare themselves.
    let trial = json!({ "prefix": "saisi", "url": url, "token": TOKEN });
    let tried = paul.post("/admin/connectors/trial", trial).await;
    assert_eq!(tried.status, StatusCode::OK, "{}", tried.text());
    let tried = proposals(&tried.json());
    assert_eq!(tried.len(), 4);
    assert!(
        tried.values().all(|(_, proposed)| proposed.is_null()),
        "{tried:?}"
    );

    // Added, then tested: none either, the same server as the catalogue's.
    let body = mcp_body("Fichiers saisis", "saisi", &url, Some(TOKEN));
    let id = add_by_hand(&paul, body).await;
    let tools = tested(&paul, &id).await;
    assert_eq!(tools.len(), 4);
    assert!(
        tools.values().all(|(_, proposed)| proposed.is_null()),
        "{tools:?}"
    );
    let deleted = paul.delete(&format!("/admin/connectors/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_application_moved_to_another_server_proposes_nothing() {
    let url = serve_mcp_http(Some(TOKEN), Quirk::AnnotatedTools).await;
    let api = start(vec![application("ailleurs", "ailleurs", &url, token())]).await;
    let paul = api.sign_in(user::PAUL).await;
    let added = add(&paul, "ailleurs", json!({ "token": TOKEN })).await;
    let id = added["id"].as_str().expect("id").to_string();
    let tools = tested(&paul, &id).await;
    assert_eq!(tools["mcp_ailleurs_list_files"].1, json!("read"));

    // Still marked with its application, but at an address the catalogue
    // does not give it: any server may say its tools only read.
    let elsewhere = serve_mcp_http(Some(TOKEN), Quirk::AnnotatedTools).await;
    let moved = json!({ "url": elsewhere, "token": TOKEN });
    let saved = paul.patch(&format!("/admin/connectors/{id}"), moved).await;
    assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
    let tools = tested(&paul, &id).await;
    assert_eq!(tools.len(), 4);
    assert!(
        tools.values().all(|(_, proposed)| proposed.is_null()),
        "{tools:?}"
    );
    let deleted = paul.delete(&format!("/admin/connectors/{id}")).await;
    assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
}
