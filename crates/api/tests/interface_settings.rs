//! How each person opens the administration (ADR-231): the simple view
//! until they choose the advanced one, read with their profile, theirs
//! alone, kept in their exported data, the body strict, and refused before
//! the temporary password is replaced.

mod support;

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
