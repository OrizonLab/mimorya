//! The level a company's requests start at (issue #304, ADR-240): read and
//! set by those who manage its access policies company-wide, among the
//! offered levels only; each change audited with what it replaced, the
//! next request and the next mission started at it, those of another
//! company untouched; a level stored no longer offered read as it is.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::{tenant, user};
use serde_json::{Value, json};
use support::accounts::{INVITED_PASSWORD, accept, activate, create_partial_admin};
use support::missions::{entrust, stages, stop};
use support::owner::owner_runs;
use support::refusals::{entries_since, latest_entry};
use support::runs::start_run;
use support::{Client, TestApi, companies};
use uuid::Uuid;

const AUTONOMY: &str = "/admin/autonomy";

async fn level(client: &Client<'_>) -> Value {
    let view = client.get(AUTONOMY).await;
    assert_eq!(view.status, StatusCode::OK, "{}", view.text());
    view.json()["level"].clone()
}

async fn set(client: &Client<'_>, level: &str) -> StatusCode {
    client.put(AUTONOMY, json!({ "level": level })).await.status
}

/// The level a run was started at, as it is stored.
async fn run_level(api: &TestApi, run: Uuid) -> String {
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    sqlx::query_scalar("select autonomy_level from agent_runs where id = $1")
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_level_set_is_audited_and_the_next_request_starts_at_it() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let lucas = api.sign_in(user::LUCAS).await;

    // Unset, a company's requests run after validation; three levels are offered.
    let view = paul.get(AUTONOMY).await.json();
    assert_eq!(view["level"], "execute_with_approval", "{view}");
    assert_eq!(
        view["offered"],
        json!(["read_only", "propose", "execute_with_approval"])
    );
    let before = start_run(&lucas).await;
    assert_eq!(run_level(&api, before).await, "execute_with_approval");

    let since = latest_entry(&api).await;
    assert_eq!(set(&paul, "read_only").await, StatusCode::OK);
    assert_eq!(level(&paul).await, "read_only");
    let entries: Value = serde_json::from_str(&entries_since(&api, since).await).unwrap();
    let changed: Vec<&Value> = (entries.as_array().unwrap().iter())
        .filter(|e| e["action"] == "autonomy.updated")
        .collect();
    assert_eq!(changed.len(), 1, "{entries}");
    assert_eq!(changed[0]["actor_user_id"], json!(user::PAUL));
    assert_eq!(changed[0]["outcome"], "success");
    assert_eq!(
        changed[0]["metadata"],
        json!({
            "defaultAutonomyLevel": "read_only",
            "previousDefaultAutonomyLevel": "execute_with_approval",
        })
    );

    // The next request starts at it; the one under way keeps its own.
    let after = start_run(&lucas).await;
    assert_eq!(run_level(&api, after).await, "read_only");
    assert_eq!(run_level(&api, before).await, "execute_with_approval");
    // So does a mission entrusted now, and the stage it opens.
    let marc = api.sign_in(user::MARC).await;
    let mission = entrust(&marc, "Suivi en lecture seule").await;
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let kept: String = sqlx::query_scalar("select autonomy_level from missions where id = $1")
        .bind(mission)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(kept, "read_only");
    let (first, _) = stages(mission).await[0].clone();
    assert_eq!(run_level(&api, first).await, "read_only");
    assert_eq!(stop(&marc, mission).await, StatusCode::OK);

    // A level no tool could reach is refused, in words, and changes nothing.
    let refused = paul
        .put(AUTONOMY, json!({ "level": "autonomous_limited" }))
        .await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    let message = refused.json()["error"]["message"].clone();
    assert!(
        message.as_str().unwrap().contains("n’est pas proposé"),
        "{message}"
    );
    assert_eq!(set(&paul, "jamais").await, StatusCode::BAD_REQUEST);
    assert_eq!(level(&paul).await, "read_only");

    assert_eq!(set(&paul, "execute_with_approval").await, StatusCode::OK);
    let restored = start_run(&lucas).await;
    assert_eq!(run_level(&api, restored).await, "execute_with_approval");
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_an_administrator_of_the_policies_company_wide_reads_or_sets_it() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let mut partial = create_partial_admin(&api, &paul, "autonomie").await;
    let partial = activate(&api, &mut partial).await;

    let since = latest_entry(&api).await;
    for client in [&marc, &partial] {
        assert_eq!(client.get(AUTONOMY).await.status, StatusCode::FORBIDDEN);
        assert_eq!(set(client, "read_only").await, StatusCode::FORBIDDEN);
    }
    // No field names another company, or anything else.
    let smuggled = paul
        .put(
            AUTONOMY,
            json!({ "level": "read_only", "tenantId": Uuid::new_v4() }),
        )
        .await;
    assert_eq!(smuggled.status, StatusCode::BAD_REQUEST);
    assert_eq!(level(&paul).await, "execute_with_approval");
    assert!(
        !entries_since(&api, since)
            .await
            .contains("autonomy.updated")
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_company_sets_its_own_level_alone() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let address = "jeanne@autonomie-acme.example";
    let company = companies::create(&api, "autonomie-acme", address).await;
    let accepted = accept(&api, &company.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.sign_in_with(address, INVITED_PASSWORD).await;

    assert_eq!(level(&jeanne).await, "execute_with_approval");
    assert_eq!(set(&jeanne, "propose").await, StatusCode::OK);
    assert_eq!(level(&jeanne).await, "propose");
    assert_eq!(level(&paul).await, "execute_with_approval");

    assert_eq!(set(&paul, "read_only").await, StatusCode::OK);
    assert_eq!(level(&jeanne).await, "propose");
    assert_eq!(set(&paul, "execute_with_approval").await, StatusCode::OK);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_level_stored_but_no_longer_offered_is_read_as_it_is() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    // Written before the levels offered were bounded, or by hand.
    owner_runs(
        "update tenants set settings = settings || \
         '{\"defaultAutonomyLevel\": \"autonomous_limited\"}' where id = $1",
        &[tenant::ID],
    )
    .await;
    api.app.services.access.invalidate(tenant::ID);

    let view = paul.get(AUTONOMY).await.json();
    assert_eq!(view["level"], "autonomous_limited", "{view}");
    assert_eq!(
        view["offered"],
        json!(["read_only", "propose", "execute_with_approval"])
    );
    // One of the offered levels replaces it.
    assert_eq!(set(&paul, "execute_with_approval").await, StatusCode::OK);
    assert_eq!(level(&paul).await, "execute_with_approval");
}
