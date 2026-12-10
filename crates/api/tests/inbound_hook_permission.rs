//! The right to triggers (`hook:manage`, ADR-229), apart from conversing.
//! Without it, nobody creates a trigger, resumes one or gives it a new token,
//! and what a trigger already made receives starts nothing, its author told
//! why; listing, pausing and deleting one's own stay open, so that one who
//! lost it may still stop theirs. The demo's technician holds it through
//! their role; a policy takes it away.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use serde_json::json;
use support::TestApi;
use support::hooks::{HOOKS, deliver, hook, listed};
use support::manager_approvals::without;
use support::scheduled::opened;

const NO_TRIGGERS: &str = "Il vous faut le droit de créer des déclencheurs (hook:manage) : \
     demandez-le à votre administrateur.";
const HOOK_REFUSED: &str =
    "Vous n’avez plus le droit de créer des déclencheurs (hook:manage) : rien n’a été lancé.";
const REFUSED: &str = "Ce déclencheur ne peut rien lancer pour l’instant.";

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn without_the_right_to_triggers_none_is_made_resumed_renewed_nor_run() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let (id, token) = hook(&marc, "Avant le retrait").await;
    let paused = marc
        .patch(&format!("{HOOKS}/{id}"), json!({ "enabled": false }))
        .await;
    assert_eq!(paused.status, StatusCode::OK, "{}", paused.text());
    let (running, running_token) = hook(&marc, "Toujours actif").await;
    let before = opened(user::MARC).await;

    let policy = without(&paul, user::MARC, "hook:manage").await;
    let refused = |answer: support::TestResponse| {
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{}", answer.text());
        assert_eq!(answer.error_message(), NO_TRIGGERS);
    };
    refused(
        marc.post(HOOKS, json!({ "title": "Après", "instruction": "Résume" }))
            .await,
    );
    refused(
        marc.patch(&format!("{HOOKS}/{id}"), json!({ "enabled": true }))
            .await,
    );
    refused(marc.post(&format!("{HOOKS}/{id}/token"), json!({})).await);
    // An active one is not rewritten either: it would receive the new words.
    refused(
        marc.patch(&format!("{HOOKS}/{running}"), json!({ "title": "Réécrit" }))
            .await,
    );
    // What an active trigger receives starts nothing; its author reads why.
    let delivered = deliver(&api, running, &running_token, "{}").await;
    assert_eq!(
        delivered.status,
        StatusCode::CONFLICT,
        "{}",
        delivered.text()
    );
    assert_eq!(delivered.error_message(), REFUSED);
    let kept = listed(&marc, running).await;
    assert_eq!(kept["lastDelivery"]["outcome"], "refused", "{kept}");
    assert_eq!(kept["lastDelivery"]["problem"], HOOK_REFUSED, "{kept}");
    assert_eq!(opened(user::MARC).await, before);
    assert!(api.model.as_ref().unwrap().requests().is_empty());
    // A paused one did not wake: as for anyone, it answers as unknown.
    let asleep = deliver(&api, id, &token, "{}").await;
    assert_eq!(asleep.status, StatusCode::NOT_FOUND, "{}", asleep.text());

    // Listing, renaming a paused one, pausing and deleting stay open.
    assert_eq!(listed(&marc, id).await["enabled"], false);
    let renamed = marc
        .patch(&format!("{HOOKS}/{id}"), json!({ "title": "Renommé" }))
        .await;
    assert_eq!(renamed.status, StatusCode::OK, "{}", renamed.text());
    let stopped = marc
        .patch(&format!("{HOOKS}/{running}"), json!({ "enabled": false }))
        .await;
    assert_eq!(stopped.status, StatusCode::OK, "{}", stopped.text());
    for hook in [id, running] {
        let deleted = marc.delete(&format!("{HOOKS}/{hook}")).await;
        assert_eq!(deleted.status, StatusCode::OK, "{}", deleted.text());
    }
    let restored = paul.delete(&policy).await;
    assert_eq!(restored.status, StatusCode::OK, "{}", restored.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_right_to_triggers_is_given_apart_from_conversing() {
    let api = TestApi::start().await;
    // An administrator holds it through « Administrateur technique ».
    let paul = api.sign_in(user::PAUL).await;
    let roles = paul.get("/admin/roles").await;
    assert_eq!(roles.status, StatusCode::OK, "{}", roles.text());
    let listed = roles.json();
    let admin = listed["roles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["key"] == "tenant_admin")
        .cloned()
        .unwrap();
    assert!(
        admin["permissions"]
            .as_array()
            .unwrap()
            .contains(&json!("hook:manage"))
    );
    let entry = listed["catalog"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["permission"] == "hook:manage")
        .cloned()
        .unwrap();
    assert_eq!(entry["label"], "Créer des déclencheurs");
    assert_eq!(entry["delegable"], false);
    // Conversing does not give it: a member who is not a technician has none.
    let claire = api.sign_in(user::CLAIRE).await;
    let made = claire
        .post(HOOKS, json!({ "title": "Essai", "instruction": "Résume" }))
        .await;
    assert_eq!(made.status, StatusCode::FORBIDDEN, "{}", made.text());
    assert_eq!(made.error_message(), NO_TRIGGERS);
}
