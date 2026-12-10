//! What a company's screens offer of the permission catalog (issue #304,
//! ADR-239): the permissions of a connector type only where the company has
//! one of its connectors, as the demo company does; a permission one of its
//! roles, policies, pending proposals or tool rules still names stays
//! offered without it, so that it can be taken away.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept};
use support::companies::create;
use support::owner::owner_runs;
use support::{Client, TestApi};
use uuid::Uuid;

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

/// The demo permissions `client` is offered among the access policies.
async fn in_policies(client: &Client<'_>) -> Vec<String> {
    let mut all = offered(client, "/admin/policies", "permissions", Some("permission")).await;
    all.extend(offered(client, "/admin/policies", "domains", None).await);
    let mut demo: Vec<String> = of_the_demo(&all).into_iter().map(str::to_owned).collect();
    demo.sort();
    demo
}

/// A condition the policies' rules accept on any permission: whoever acts
/// for an agent.
const FOR_AGENTS: &str =
    r#"{"op": "eq", "left": {"attr": "context.actorType"}, "right": {"value": "agent"}}"#;

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn policies_proposals_and_tool_rules_keep_a_permission_offered() {
    let api = TestApi::start().await;
    let acme = create(&api, "acme-regles", "jeanne.martin@acme-regles.example").await;
    let accepted = accept(&api, &acme.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.session_from(&accepted);
    let (tenant_id, admin) = (acme.tenant_id, acme.admin_id);
    assert_eq!(in_policies(&jeanne).await, Vec::<String>::new());

    // A deny policy keeps its permission offered; one on a domain, each
    // permission of the domain; deleted, neither.
    let mut policies = Vec::new();
    for permissions in [json!(["planning:read"]), json!(["intervention:*"])] {
        let created = jeanne
            .post(
                "/admin/policies",
                json!({
                    "description": "Règle d'un ancien connecteur",
                    "permissions": permissions,
                    "condition": serde_json::from_str::<Value>(FOR_AGENTS).unwrap(),
                }),
            )
            .await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
        policies.push(created.json()["id"].as_str().unwrap().to_owned());
    }
    let offered_now = in_policies(&jeanne).await;
    for permission in ["planning:read", "intervention:read", "intervention"] {
        assert!(offered_now.iter().any(|p| p == permission), "{permission}");
    }
    assert!(!offered_now.iter().any(|p| p == "planning:apply"));
    // The domain names those no policy restricts too, offered to roles.
    let roles = offered(&jeanne, "/admin/roles", "catalog", Some("permission")).await;
    assert!(roles.contains(&"intervention:write".to_owned()));
    assert!(!roles.contains(&"planning:apply".to_owned()));
    for id in &policies {
        let deleted = jeanne.delete(&format!("/admin/policies/{id}")).await;
        assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
    }
    assert_eq!(in_policies(&jeanne).await, Vec::<String>::new());

    // A proposal keeps it offered while it waits, not once expired.
    owner_runs(
        &format!(
            "insert into policy_proposals (tenant_id, description, permissions, condition, \
               enabled, proposed_by_user_id, proposed_at, expires_at) \
             values ($1, 'Proposée', '{{planning:apply}}', '{FOR_AGENTS}', true, $2, \
               now() - interval '1 day', now() + interval '1 day')"
        ),
        &[tenant_id, admin],
    )
    .await;
    assert_eq!(in_policies(&jeanne).await, ["planning", "planning:apply"]);
    owner_runs(
        "update policy_proposals set expires_at = now() - interval '1 hour' where tenant_id = $1",
        &[tenant_id],
    )
    .await;
    assert_eq!(in_policies(&jeanne).await, Vec::<String>::new());
    // Expired, it is still named by its label, as every permission is.
    let listing = jeanne.get("/admin/policies").await.json();
    let label = (listing["labels"].as_array().unwrap().iter())
        .find(|l| l["permission"] == "planning:apply")
        .map(|l| l["label"].as_str().unwrap().to_owned());
    assert_eq!(label.as_deref(), Some("Appliquer des plannings"));

    // A tool rule of another connector keeps it offered among the tool
    // rules; one stored askew names nothing and fails no screen.
    let connector = Uuid::new_v4();
    owner_runs(
        "insert into connector_instances (id, tenant_id, type, name, config, tool_policies) \
         values ($1, $2, 'mcp', 'Ancien outil', '{\"transport\": \"http\", \"prefix\": \"old\", \
           \"url\": \"https://mcp.example.com/mcp\"}', \
           '{\"old_read\": {\"permissions\": [\"intervention:read\"]}, \
             \"old_odd\": {\"permissions\": \"planning:read\"}}')",
        &[connector, tenant_id],
    )
    .await;
    let tools = offered(
        &jeanne,
        "/admin/connectors",
        "permissions",
        Some("permission"),
    )
    .await;
    assert_eq!(of_the_demo(&tools), ["intervention:read"]);
    owner_runs(
        "update connector_instances set tool_policies = '[\"intervention:read\"]' where id = $1",
        &[connector],
    )
    .await;
    assert_eq!(of_the_demo(&everywhere(&jeanne).await), Vec::<&str>::new());
    owner_runs(
        "delete from connector_instances where id = $1",
        &[connector],
    )
    .await;
}
