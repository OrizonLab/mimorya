//! How each person opens the administration (ADR-231): the simple view
//! until they choose the advanced one, and its « Mise en route » until they
//! hide it (ADR-237), each choice read with their profile, theirs alone,
//! changed without the other, kept in their exported data, the body strict,
//! and refused before the temporary password is replaced.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use serde_json::json;
use support::TestApi;
use support::refusals::{entries_since, latest_entry};

const INTERFACE: &str = "/account/interface";

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn each_person_chooses_how_the_administration_opens_for_them_alone() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let lea = api.sign_in(user::LEA).await;
    assert_eq!(
        paul.get("/auth/me").await.json()["advancedAdministration"],
        false
    );
    let since = latest_entry(&api).await;

    let chosen = paul
        .put(INTERFACE, json!({ "advancedAdministration": true }))
        .await;
    assert_eq!(chosen.status, StatusCode::OK, "{}", chosen.text());
    assert_eq!(
        paul.get("/auth/me").await.json()["advancedAdministration"],
        true
    );
    // Another person's stays as it was.
    assert_eq!(
        lea.get("/auth/me").await.json()["advancedAdministration"],
        false
    );
    let export = paul.get("/account/export").await.json();
    assert_eq!(
        export["interface"]["advancedAdministration"], true,
        "{}",
        export["interface"]
    );
    let written = entries_since(&api, since).await;
    assert!(
        written.contains("account.interface_configured"),
        "{written}"
    );

    // A field it does not know, or someone else's account named: refused.
    for body in [
        json!({ "advancedAdministration": true, "userId": user::LEA.to_string() }),
        json!({ "advanced": true }),
    ] {
        let refused = lea.put(INTERFACE, body.clone()).await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{body}");
    }
    assert_eq!(
        paul.get("/auth/me").await.json()["advancedAdministration"],
        true
    );
    let back = paul
        .put(INTERFACE, json!({ "advancedAdministration": false }))
        .await;
    assert_eq!(back.status, StatusCode::OK);
    assert_eq!(
        paul.get("/auth/me").await.json()["advancedAdministration"],
        false
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn each_person_hides_the_getting_started_for_them_alone() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let lea = api.sign_in(user::LEA).await;
    assert_eq!(
        paul.get("/auth/me").await.json()["gettingStartedHidden"],
        false
    );
    // Away from its default, so that a choice reset would be seen.
    let advanced = paul
        .put(INTERFACE, json!({ "advancedAdministration": true }))
        .await;
    assert_eq!(advanced.status, StatusCode::OK);
    let since = latest_entry(&api).await;

    let hidden = paul
        .put(INTERFACE, json!({ "gettingStartedHidden": true }))
        .await;
    assert_eq!(hidden.status, StatusCode::OK, "{}", hidden.text());
    let me = paul.get("/auth/me").await.json();
    assert_eq!(me["gettingStartedHidden"], true);
    // The other choice is left as it was, either way.
    assert_eq!(me["advancedAdministration"], true);
    let simple = paul
        .put(INTERFACE, json!({ "advancedAdministration": false }))
        .await;
    assert_eq!(simple.status, StatusCode::OK);
    let me = paul.get("/auth/me").await.json();
    assert_eq!(me["advancedAdministration"], false);
    assert_eq!(me["gettingStartedHidden"], true);
    assert_eq!(
        lea.get("/auth/me").await.json()["gettingStartedHidden"],
        false
    );
    let export = paul.get("/account/export").await.json();
    assert_eq!(
        export["interface"]["gettingStartedHidden"], true,
        "{}",
        export["interface"]
    );
    let written = entries_since(&api, since).await;
    assert!(
        written.contains("\"gettingStartedHidden\":true"),
        "{written}"
    );

    // Nothing to change, or an unknown field beside: refused.
    for body in [
        json!({}),
        json!({ "gettingStartedHidden": true, "hidden": true }),
        json!({ "gettingStartedHidden": "oui" }),
    ] {
        let refused = lea.put(INTERFACE, body.clone()).await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{body}");
    }
    assert_eq!(
        lea.get("/auth/me").await.json()["gettingStartedHidden"],
        false
    );
    let shown = paul
        .put(INTERFACE, json!({ "gettingStartedHidden": false }))
        .await;
    assert_eq!(shown.status, StatusCode::OK);
    assert_eq!(
        paul.get("/auth/me").await.json()["gettingStartedHidden"],
        false
    );
}
