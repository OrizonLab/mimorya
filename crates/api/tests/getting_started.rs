//! The administration's « Mise en route » (ADR-237). A new company's first
//! administrator reads every step to take, none done, whatever the demo
//! company beside it holds; each is done as the company's state says, once
//! taken: a unit, an account, a second company-wide administrator once
//! active, a skill, a connector, a model. Each step is shown to whoever
//! holds its permission on the whole company; whoever takes none, or holds
//! them on a unit only, is refused. The interface asks for them knowing the
//! same permissions.

use crate::support;

use std::fs;
use std::path::Path;
use std::time::Duration;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use mimorya_core::getting_started::GettingStartedStep;
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept, create_partial_admin, holder_of};
use support::companies::{create, supplied};
use support::rest::{add_rest, rest_body};
use support::{Client, TestApi};

const START: &str = "/admin/getting-started";
const ALL: [&str; 6] = [
    "model",
    "organization",
    "accounts",
    "secondAdministrator",
    "skills",
    "connectors",
];

/// The steps `client` reads, each with whether it is done.
async fn steps(client: &Client<'_>) -> Vec<(String, bool)> {
    let read = client.get(START).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.text());
    read.json()["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let step = s["step"].as_str().unwrap().to_owned();
            (step, s["done"].as_bool().unwrap())
        })
        .collect()
}

/// The steps `client` reads as done.
async fn done(client: &Client<'_>) -> Vec<String> {
    let read = steps(client).await;
    read.into_iter()
        .filter_map(|(step, done)| done.then_some(step))
        .collect()
}

/// The first step that `client` reads as done besides those of `before`,
/// once every process loaded the change (a model the operator supplies).
async fn newly_done(client: &Client<'_>, before: &[String]) -> String {
    for _ in 0..100 {
        let now = done(client).await;
        if let Some(step) = now.into_iter().find(|s| !before.contains(s)) {
            return step;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no step became done");
}

fn id(value: &Value) -> String {
    value["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_new_company_s_steps_are_done_as_its_administrator_takes_them() {
    let api = TestApi::start().await;
    let slug = "acme-start";
    let acme = create(&api, slug, &format!("jeanne.martin@{slug}.example")).await;
    let accepted = accept(&api, &acme.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.session_from(&accepted);

    // Every step, none done: the demo company's units, accounts, skills and
    // connectors say nothing of this one.
    let read = steps(&jeanne).await;
    let names: Vec<&str> = read.iter().map(|(s, _)| s.as_str()).collect();
    assert_eq!(names, ALL);
    assert!(read.iter().all(|(_, done)| !done), "{read:?}");

    // A unit beneath the company.
    let organization = jeanne.get("/admin/organization").await.json();
    let root = organization["units"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["parentId"].is_null())
        .map(id)
        .unwrap();
    let unit = jeanne
        .post(
            "/admin/org-units",
            json!({ "parentId": root, "name": "Atelier", "type": "team" }),
        )
        .await;
    assert_eq!(unit.status, StatusCode::CREATED, "{}", unit.text());
    assert_eq!(done(&jeanne).await, ["organization"]);

    // Another account, invited: counted at once.
    let email = format!("louis.durand@{slug}.example");
    let invited = jeanne
        .post(
            "/admin/users",
            json!({ "email": email, "displayName": "Louis Durand", "orgUnitId": id(&unit.json()) }),
        )
        .await;
    assert_eq!(invited.status, StatusCode::CREATED, "{}", invited.text());
    let louis = invited.json();
    assert_eq!(done(&jeanne).await, ["organization", "accounts"]);

    // Made an administrator of the whole company: a second one only once
    // his account is active.
    let roles = jeanne.get("/admin/roles").await.json();
    let admin_role = roles["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["key"] == "tenant_admin")
        .map(id)
        .unwrap();
    let granted = jeanne
        .post(
            &format!("/admin/users/{}/assignments", id(&louis)),
            json!({ "roleId": admin_role, "scope": { "type": "tenant" } }),
        )
        .await;
    assert_eq!(granted.status, StatusCode::CREATED, "{}", granted.text());
    assert_eq!(done(&jeanne).await, ["organization", "accounts"]);
    let link = louis["invitation"]["link"].as_str().unwrap();
    let joined = accept(&api, link, INVITED_PASSWORD).await;
    assert_eq!(joined.status, StatusCode::OK, "{}", joined.text());
    assert_eq!(
        done(&jeanne).await,
        ["organization", "accounts", "secondAdministrator"]
    );

    // A skill of the catalogue, added active.
    let skill = jeanne
        .post(
            "/admin/skill-catalog/additions",
            json!({ "pack": "tous-metiers", "skill": "synthese-document" }),
        )
        .await;
    assert_eq!(skill.status, StatusCode::CREATED, "{}", skill.text());
    assert_eq!(
        done(&jeanne).await,
        ["organization", "accounts", "secondAdministrator", "skills"]
    );

    // A connector: done while it is enabled.
    let crm = add_rest(
        &jeanne,
        rest_body("CRM", "https://crm.acme-start.example", None),
    )
    .await;
    let mut before = done(&jeanne).await;
    assert_eq!(before.last().map(String::as_str), Some("connectors"));
    let off = jeanne
        .patch(
            &format!("/admin/connectors/{crm}"),
            json!({ "enabled": false }),
        )
        .await;
    assert_eq!(off.status, StatusCode::OK, "{}", off.text());
    assert!(!done(&jeanne).await.contains(&"connectors".to_owned()));

    // The model, supplied by the operator: the last step.
    supplied(slug).await;
    before.retain(|s| s != "connectors");
    assert_eq!(newly_done(&jeanne, &before).await, "model");
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn each_step_is_shown_to_whoever_holds_its_permission_on_the_whole_company() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let names = |read: Vec<(String, bool)>| -> Vec<String> {
        read.into_iter().map(|(step, _)| step).collect()
    };
    assert_eq!(names(steps(&paul).await), ALL);
    let skills = holder_of(&api, &paul, "start.skills", &["skill:manage"]).await;
    assert_eq!(names(steps(&skills).await), ["skills"]);
    let both = holder_of(
        &api,
        &paul,
        "start.both",
        &["connector:manage", "org:manage"],
    )
    .await;
    // In the steps' order, not the role's.
    assert_eq!(names(steps(&both).await), ["organization", "connectors"]);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn whoever_takes_no_step_on_the_whole_company_is_refused() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    // The technical administrator's role, on the north team only.
    let mut partial = create_partial_admin(&api, &paul, "start.partiel").await;
    let partial = support::accounts::activate(&api, &mut partial).await;
    // Rights that take no step: reading the directory and the usage.
    let reader = holder_of(&api, &paul, "start.lecteur", &["user:read", "usage:read"]).await;
    for client in [&marc, &partial, &reader] {
        let refused = client.get(START).await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
        // Nothing of the company's state is said.
        assert!(!refused.text().contains("done"), "{}", refused.text());
    }
    let anonymous = api.anonymous().get(START).await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
}

/// The interface asks for the steps only of whoever holds one of their
/// permissions somewhere (`STEP_PERMISSIONS`): the core's, in its order.
#[test]
fn the_interface_knows_the_steps_permissions() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/web/components/admin/getting-started/steps.ts");
    let text = fs::read_to_string(&path).expect("steps.ts");
    let declared = &text[text.find("STEP_PERMISSIONS").expect("the list")..];
    let list = &declared[declared.find("= [").expect("its values") + 3..];
    let list = &list[..list.find(']').expect("its end")];
    let read: Vec<&str> = list
        .split(',')
        .map(|item| item.trim().trim_matches('\''))
        .filter(|item| !item.is_empty())
        .collect();
    let core: Vec<&str> = GettingStartedStep::ALL
        .iter()
        .map(|step| step.permission())
        .collect();
    assert_eq!(read, core);
}
