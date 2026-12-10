//! What the time saved is counted with (ADR-245): the time one use of each
//! skill saves, set by those who manage the skills, the catalogue's coming
//! with its skills; the company's hourly cost, set by those who manage its
//! settings; each change audited with what it replaced, a change to nothing
//! not at all. A person's export holds the outcomes of their requests,
//! never another's.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::{tenant, unit, user};
use mimorya_db::testing::OTHER_TENANT_ID;
use serde_json::{Value, json};
use support::TestApi;
use support::accounts::{activate, create_partial_admin, holder_of};
use support::time_saved::{SKILLS, end, remove, running, skill};
use uuid::Uuid;

const HOURLY_COST: &str = "/admin/hourly-cost";

/// The metadata of the audit entries `action` wrote, oldest first.
async fn audited(api: &TestApi, action: &str) -> Vec<Value> {
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let entries =
        sqlx::query_scalar("select metadata from audit_log where action = $1 order by id")
            .bind(action)
            .fetch_all(&mut *tx)
            .await
            .unwrap();
    tx.commit().await.unwrap();
    entries
}

/// A skill of another company, without a time.
async fn foreign_skill(api: &TestApi) -> Uuid {
    let mut tx = api.app.services.db.begin(OTHER_TENANT_ID).await.unwrap();
    let id = sqlx::query_scalar(
        "insert into skills (tenant_id, name, description) \
         values ($1, 'temps-ailleurs', 'Une procédure d’une autre entreprise') returning id",
    )
    .bind(OTHER_TENANT_ID)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    id
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_skill_s_time_is_set_by_those_who_manage_the_skills() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    // Written by the company: no time until one is set.
    let id = skill(&paul, "relance-estimee", None).await;
    let path = format!("{SKILLS}/{id}/time-saved");
    let shown = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(shown["skill"]["minutesSaved"], Value::Null);
    assert!(audited(&api, "skill.time_saved_set").await.is_empty());

    for refused in [0, 481] {
        let refusal = paul.put(&path, json!({ "minutesSaved": refused })).await;
        assert_eq!(
            refusal.status,
            StatusCode::BAD_REQUEST,
            "{}",
            refusal.text()
        );
        assert!(refusal.error_message().contains("de 1 à 480 minutes"));
    }
    let set = paul.put(&path, json!({ "minutesSaved": 20 })).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());
    // The same again changes nothing, and writes nothing.
    paul.put(&path, json!({ "minutesSaved": 20 })).await;
    let shown = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(shown["skill"]["minutesSaved"], 20);

    // Someone who does not manage the skills sets nothing, nor someone
    // who manages them for one team only.
    let mut partial = create_partial_admin(&api, &paul, "temps-partiel").await;
    let partial = activate(&api, &mut partial).await;
    for client in [&marc, &partial] {
        let refusal = client.put(&path, json!({ "minutesSaved": 480 })).await;
        assert_eq!(refusal.status, StatusCode::FORBIDDEN, "{}", refusal.text());
    }
    let shown = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(shown["skill"]["minutesSaved"], 20);
    // Another company's skill answers as one that exists nowhere, and
    // keeps its time.
    let foreign = foreign_skill(&api).await;
    let absent = paul
        .put(
            &format!("{SKILLS}/{foreign}/time-saved"),
            json!({ "minutesSaved": 5 }),
        )
        .await;
    assert_eq!(absent.status, StatusCode::NOT_FOUND, "{}", absent.text());
    let mut tx = api.app.services.db.begin(OTHER_TENANT_ID).await.unwrap();
    let kept: Option<i32> = sqlx::query_scalar("select minutes_saved from skills where id = $1")
        .bind(foreign)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    assert_eq!(kept, None);
    let cleared = paul.put(&path, json!({ "minutesSaved": null })).await;
    assert_eq!(cleared.status, StatusCode::OK, "{}", cleared.text());
    assert_eq!(
        audited(&api, "skill.time_saved_set").await,
        [
            json!({ "name": "relance-estimee", "minutesSaved": 20, "previousMinutesSaved": null }),
            json!({ "name": "relance-estimee", "minutesSaved": null, "previousMinutesSaved": 20 }),
        ]
    );
    remove(&paul, &id).await;
    let gone = paul.put(&path, json!({ "minutesSaved": 5 })).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND, "{}", gone.text());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_catalogue_skill_comes_with_its_time() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let catalog = paul.get("/admin/skill-catalog").await.json();
    let listed = catalog["packs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|p| p["skills"].as_array().unwrap().clone())
        .find(|s| s["name"] == "synthese-document")
        .unwrap();
    assert_eq!(listed["minutesSaved"], 15);

    let added = paul
        .post(
            "/admin/skill-catalog/additions",
            json!({ "pack": "tous-metiers", "skill": "synthese-document" }),
        )
        .await;
    assert_eq!(added.status, StatusCode::CREATED, "{}", added.text());
    let id = added.json()["id"].as_str().unwrap().to_owned();
    let shown = paul.get(&format!("{SKILLS}/{id}")).await.json();
    assert_eq!(shown["skill"]["minutesSaved"], 15);
    let entries = audited(&api, "skill.added_from_catalog").await;
    assert_eq!(entries.last().unwrap()["minutesSaved"], 15);
    remove(&paul, &id).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_hourly_cost_is_set_by_those_who_manage_the_settings() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let shown = paul.get(HOURLY_COST).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.text());
    assert_eq!(
        shown.json(),
        json!({ "euros": null, "min": 1, "max": 1000 })
    );

    for refused in [0, 1001] {
        let refusal = paul.put(HOURLY_COST, json!({ "euros": refused })).await;
        assert_eq!(
            refusal.status,
            StatusCode::BAD_REQUEST,
            "{}",
            refusal.text()
        );
        assert!(refusal.error_message().contains("de 1 à 1000 euros"));
    }
    let set = paul.put(HOURLY_COST, json!({ "euros": 45 })).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());
    paul.put(HOURLY_COST, json!({ "euros": 45 })).await;
    assert_eq!(paul.get(HOURLY_COST).await.json()["euros"], 45);

    // Neither read nor set by someone who does not manage the settings,
    // nor by someone who manages them for one team only.
    let mut partial = create_partial_admin(&api, &paul, "cout-partiel").await;
    let partial = activate(&api, &mut partial).await;
    for client in [&marc, &partial] {
        assert_eq!(client.get(HOURLY_COST).await.status, StatusCode::FORBIDDEN);
        let refusal = client.put(HOURLY_COST, json!({ "euros": 1 })).await;
        assert_eq!(refusal.status, StatusCode::FORBIDDEN, "{}", refusal.text());
    }
    assert_eq!(paul.get(HOURLY_COST).await.json()["euros"], 45);
    // The consumption tab offers it to who sets it, not to who reads the
    // consumption alone.
    let usage = paul.get("/admin/usage").await.json();
    assert_eq!(usage["setsHourlyCost"], true);
    let reader = holder_of(&api, &paul, "lecteur-consommation", &["usage:read"]).await;
    let usage = reader.get("/admin/usage").await;
    assert_eq!(usage.status, StatusCode::OK, "{}", usage.text());
    assert_eq!(usage.json()["setsHourlyCost"], false);

    let cleared = paul.put(HOURLY_COST, json!({ "euros": null })).await;
    assert_eq!(cleared.status, StatusCode::OK, "{}", cleared.text());
    assert_eq!(paul.get(HOURLY_COST).await.json()["euros"], Value::Null);
    assert_eq!(
        audited(&api, "hourly_cost.updated").await,
        [
            json!({ "hourlyCostEuros": 45, "previousHourlyCostEuros": null }),
            json!({ "hourlyCostEuros": null, "previousHourlyCostEuros": 45 }),
        ]
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_person_s_export_holds_the_outcomes_of_their_requests_alone() {
    let api = TestApi::start().await;
    let marc = api.sign_in(user::MARC).await;
    let neo = tenant::ID;
    let his = running(&api, neo, user::MARC).await;
    end(&api, neo, his, "completed").await;
    let hers = running(&api, neo, user::LEA).await;
    end(&api, neo, hers, "failed").await;

    let exported = marc.get("/account/export").await;
    assert_eq!(exported.status, StatusCode::OK, "{}", exported.text());
    let outcomes = exported.json()["requestOutcomes"].clone();
    let runs: Vec<&str> = outcomes
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["runId"].as_str().unwrap())
        .collect();
    assert!(runs.contains(&his.to_string().as_str()), "{outcomes}");
    assert!(!runs.contains(&hers.to_string().as_str()), "{outcomes}");
    let mine = outcomes
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["runId"] == json!(his))
        .unwrap();
    assert_eq!(mine["outcome"], "completed");
    assert_eq!(mine["timeSavedAnswer"], Value::Null);
    // What is kept on him: his unit then, and no skill loaded.
    assert_eq!(mine["orgUnitId"], json!(unit::TECHNICAL));
    assert_eq!(mine["skillId"], Value::Null);
}
