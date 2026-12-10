//! What each request came to (ADR-245): recorded when its run ends, with
//! the actions its sub-agents had validated or refused and the skill among
//! theirs estimated to save the most, its time kept as it was then; the
//! person it served answers « Cette réponse vous a-t-elle fait gagner du
//! temps ? » on it, theirs alone, on a request that came to its end without
//! a refusal. The ledger stays with its company and goes after twenty-five
//! months, each company told how many.

use crate::support;

use axum::http::StatusCode;
use mimorya_agent::testing::ScriptedStep;
use mimorya_api::plugins::retention::apply_retention;
use mimorya_core::demo::{tenant, user};
use mimorya_db::repositories::retention::purge_old_outcomes;
use mimorya_db::testing::{OTHER_TENANT_ID, OTHER_USER_ID};
use serde_json::{Value, json};
use support::TestApi;
use support::queue::API;
use support::time_saved::{
    answer, decided, end, execute, loaded, outcome, remove, running, skill, sub_run,
};
use uuid::Uuid;

/// The unit a person belongs to first.
async fn unit_of(api: &TestApi, person: Uuid) -> Option<Uuid> {
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let unit = sqlx::query_scalar(
        "select org_unit_id from org_memberships where user_id = $1 \
         order by is_primary desc, created_at, org_unit_id limit 1",
    )
    .bind(person)
    .fetch_optional(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    unit
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_request_records_what_it_and_its_sub_agents_came_to() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let quick = skill(&paul, "relance-rapide", Some(10)).await;
    let long = skill(&paul, "devis-complet", Some(25)).await;
    let neo = tenant::ID;

    let parent = running(&api, neo, user::MARC).await;
    let child = sub_run(&api, neo, user::MARC, parent).await;
    loaded(&api, neo, parent, "relance-rapide", "succeeded").await;
    loaded(&api, neo, child, "devis-complet", "succeeded").await;
    // A skill it failed to load is not one it used.
    loaded(&api, neo, parent, "inconnue", "failed").await;
    decided(&api, neo, parent, user::MARC, "approved").await;
    decided(&api, neo, child, user::MARC, "approved").await;
    decided(&api, neo, child, user::MARC, "expired").await;

    // A sub-agent's run is no request of its own.
    end(&api, neo, child, "completed").await;
    assert_eq!(outcome(&api, neo, child).await, None);
    assert_eq!(outcome(&api, neo, parent).await, None);
    end(&api, neo, parent, "completed").await;
    let recorded = outcome(&api, neo, parent).await.unwrap();
    assert_eq!(recorded.user_id, Some(user::MARC));
    assert_eq!(recorded.org_unit_id, unit_of(&api, user::MARC).await);
    assert!(recorded.org_unit_id.is_some());
    assert_eq!(recorded.outcome, "completed");
    assert_eq!(
        (recorded.actions_approved, recorded.actions_refused),
        (2, 0)
    );
    assert_eq!(recorded.skill_id, Some(long.parse().unwrap()));
    assert_eq!(recorded.skill_minutes, Some(25));
    assert_eq!(recorded.feedback_minutes, None);

    // A later estimate counts for the next requests, never for this one.
    let changed = paul
        .put(
            &format!("/admin/skills/{long}/time-saved"),
            json!({ "minutesSaved": 40 }),
        )
        .await;
    assert_eq!(changed.status, StatusCode::OK, "{}", changed.text());
    assert_eq!(
        outcome(&api, neo, parent).await.unwrap().skill_minutes,
        Some(25)
    );

    // A request that failed or was cancelled is recorded as such.
    for status in ["failed", "cancelled"] {
        let run = running(&api, neo, user::LEA).await;
        end(&api, neo, run, status).await;
        assert_eq!(outcome(&api, neo, run).await.unwrap().outcome, status);
    }
    // A run still under way, or paused, records nothing.
    let paused = running(&api, neo, user::LEA).await;
    end(&api, neo, paused, "awaiting_approval").await;
    assert_eq!(outcome(&api, neo, paused).await, None);

    remove(&paul, &quick).await;
    remove(&paul, &long).await;
    // The skill gone, the request keeps its time.
    let kept = outcome(&api, neo, parent).await.unwrap();
    assert_eq!((kept.skill_id, kept.skill_minutes), (None, Some(25)));
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_person_answers_on_their_own_request_that_came_to_its_end() {
    let api = TestApi::start().await;
    let marc = api.sign_in(user::MARC).await;
    let paul = api.sign_in(user::PAUL).await;
    api.script(vec![ScriptedStep::text("Voici le point de la semaine.")]);
    let conversation = marc.post("/conversations", json!({})).await.json();
    let id = conversation["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let started = marc
        .post(
            &format!("/conversations/{id}/messages"),
            json!({ "content": "Fais le point sur la semaine" }),
        )
        .await;
    assert_eq!(started.status, StatusCode::ACCEPTED, "{}", started.text());
    let run: Uuid = started.json()["runId"].as_str().unwrap().parse().unwrap();
    api.idle().await;

    let detail = marc.get(&format!("/conversations/{id}")).await.json();
    assert_eq!(
        detail["feedback"],
        json!([{ "runId": run, "minutes": null }])
    );

    // Someone else, even an administrator, answers nothing of his.
    let other = answer(&paul, run, 15).await;
    assert_eq!(other.status, StatusCode::NOT_FOUND, "{}", other.text());
    // An answer outside those offered is refused.
    let odd = answer(&marc, run, 7).await;
    assert_eq!(odd.status, StatusCode::BAD_REQUEST, "{}", odd.text());

    let given = answer(&marc, run, 15).await;
    assert_eq!(given.status, StatusCode::OK, "{}", given.text());
    assert_eq!(given.json(), json!({ "runId": run, "minutes": 15 }));
    // Changed, never added to.
    let changed = answer(&marc, run, 60).await;
    assert_eq!(changed.json(), json!({ "runId": run, "minutes": 60 }));
    let detail = marc.get(&format!("/conversations/{id}")).await.json();
    assert_eq!(detail["feedback"], json!([{ "runId": run, "minutes": 60 }]));
    let recorded = outcome(&api, tenant::ID, run).await.unwrap();
    assert_eq!(recorded.feedback_minutes, Some(60));
    assert!(recorded.feedback_at.is_some());

    // Failed, or with an action refused: no question, no answer.
    let neo = tenant::ID;
    let failed = running(&api, neo, user::MARC).await;
    end(&api, neo, failed, "failed").await;
    let refused = running(&api, neo, user::MARC).await;
    decided(&api, neo, refused, user::MARC, "rejected").await;
    end(&api, neo, refused, "completed").await;
    assert_eq!(
        outcome(&api, neo, refused).await.unwrap().actions_refused,
        1
    );
    for run in [failed, refused, Uuid::new_v4()] {
        let refusal = answer(&marc, run, 5).await;
        assert_eq!(refusal.status, StatusCode::NOT_FOUND, "{}", refusal.text());
    }
    assert_eq!(
        outcome(&api, neo, refused).await.unwrap().feedback_minutes,
        None
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_ledger_stays_with_its_company() {
    let api = TestApi::start().await;
    let marc = api.sign_in(user::MARC).await;
    let foreign = running(&api, OTHER_TENANT_ID, OTHER_USER_ID).await;
    end(&api, OTHER_TENANT_ID, foreign, "completed").await;
    assert!(outcome(&api, OTHER_TENANT_ID, foreign).await.is_some());

    // Néo's transaction neither reads nor writes it.
    assert_eq!(outcome(&api, tenant::ID, foreign).await, None);
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let written = sqlx::query(
        "update request_outcomes set feedback_minutes = 60, feedback_at = now() \
         where run_id = $1",
    )
    .bind(foreign)
    .execute(&mut *tx)
    .await
    .unwrap();
    assert_eq!(written.rows_affected(), 0);
    let forged = sqlx::query(
        "insert into request_outcomes (tenant_id, run_id, outcome, finished_at) \
         values ($1, $2, 'completed', now())",
    )
    .bind(OTHER_TENANT_ID)
    .bind(Uuid::new_v4())
    .execute(&mut *tx)
    .await;
    assert!(forged.is_err());
    drop(tx);

    // Nor does a person of Néo answer it.
    let refusal = answer(&marc, foreign, 30).await;
    assert_eq!(refusal.status, StatusCode::NOT_FOUND);
    assert_eq!(
        outcome(&api, OTHER_TENANT_ID, foreign)
            .await
            .unwrap()
            .feedback_minutes,
        None
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn outcomes_go_after_twenty_five_months_each_company_told_how_many() {
    // A process without maintenance: the test runs the pass itself.
    let api = TestApi::start_with(API).await;
    let db = &api.app.services.db;
    let neo = tenant::ID;
    let old = running(&api, neo, user::MARC).await;
    end(&api, neo, old, "completed").await;
    let recent = running(&api, neo, user::MARC).await;
    end(&api, neo, recent, "completed").await;
    execute(
        &api,
        neo,
        "update request_outcomes set finished_at = now() - interval '26 months' \
         where run_id = $1 and $2::uuid is null",
        old,
        None,
    )
    .await;

    // The hourly pass takes them, and says how many each company lost.
    let retained = apply_retention(db, None).await.unwrap().unwrap();
    let lost: Vec<(Uuid, i32)> = retained
        .outcomes
        .iter()
        .map(|p| (p.tenant_id, p.outcomes))
        .collect();
    assert_eq!(lost, [(neo, 1)]);
    assert_eq!(outcome(&api, neo, old).await, None);
    assert!(outcome(&api, neo, recent).await.is_some());

    let mut tx = db.begin(neo).await.unwrap();
    let told: Vec<Value> = sqlx::query_scalar(
        "select metadata from audit_log where action = 'request_outcome.purged' order by id",
    )
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(told, [json!({ "outcomes": 1 })]);
    assert!(purge_old_outcomes(db.pool(), 100).await.unwrap().is_empty());
}
