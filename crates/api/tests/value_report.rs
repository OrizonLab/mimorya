//! The « Bilan » (ADR-246) on known figures: the company's, by unit, to who
//! holds `value:read` company-wide, a unit of fewer than five people told
//! with the others, the others five people or none, a skill fewer than
//! five people used not listed, people counted (not requests, nor those
//! that failed), compared with the period before it; each
//! person's own, theirs alone; no route gives a person's figures to anyone
//! else, and no company's to another.

use crate::support;

use axum::http::StatusCode;
use chrono::{DateTime, Datelike, TimeDelta, Utc};
use mimorya_core::demo::{tenant, unit, user};
use mimorya_core::value_report::{ReportPeriod, spans};
use mimorya_db::testing::{OTHER_TENANT_ID, OTHER_USER_ID};
use serde_json::{Value, json};
use support::TestApi;
use support::accounts::{activate, create_partial_admin};
use support::time_saved::{remove, skill};
use support::value_report::{Request, cleared, recorded, spent};
use uuid::Uuid;

const REPORT: &str = "/value-report?period=previous_month";
const OWN: &str = "/account/value-report?period=previous_month";

/// A day into the previous month, and a day into the one before it.
fn moments() -> (DateTime<Utc>, DateTime<Utc>) {
    let spans = spans(ReportPeriod::PreviousMonth, Utc::now());
    let day = TimeDelta::days(1);
    (spans.current.start + day, spans.previous.start + day)
}

/// The north team's five people, the south team's two, Claire without a
/// unit, Isabelle and Paul elsewhere, each with a request handled; three
/// requests failed; two skills (the first the north team's five used, the
/// second Claire's alone); their requests and calls in the previous month,
/// one in the month before.
async fn known_figures(api: &TestApi, alpha: Uuid, beta: Uuid) {
    let (at, before) = moments();
    let neo = tenant::ID;
    let north = Some(unit::TEAM_NORTH);
    let south = Some(unit::TEAM_SOUTH);
    let requests = [
        // Answered: the answer wins over the skill.
        Request {
            answer: Some(30),
            skill: Some((alpha, 20)),
            ..Request::of(user::JULIEN, north)
        },
        Request {
            skill: Some((alpha, 20)),
            ..Request::of(user::LUCAS, north)
        },
        // « Non » answered: the answer wins over the skill.
        Request {
            answer: Some(0),
            skill: Some((alpha, 20)),
            ..Request::of(user::EMMA, north)
        },
        // Failed: not handled, no time.
        Request {
            completed: false,
            skill: Some((alpha, 20)),
            ..Request::of(user::NADIA, north)
        },
        Request {
            answer: Some(0),
            skill: Some((alpha, 20)),
            ..Request::of(user::NADIA, north)
        },
        // An action refused: handled, no time.
        Request {
            approved: 1,
            refused: 1,
            skill: Some((alpha, 20)),
            ..Request::of(user::HUGO, north)
        },
        Request::of(user::LEA, south),
        Request {
            answer: Some(60),
            ..Request::of(user::MARC, south)
        },
        Request {
            skill: Some((beta, 15)),
            ..Request::of(user::CLAIRE, None)
        },
        // Failed, outside the units shown: nothing counted.
        Request {
            completed: false,
            ..Request::of(user::ISABELLE, Some(unit::ADMIN))
        },
        Request {
            completed: false,
            ..Request::of(user::PAUL, None)
        },
        Request::of(user::ISABELLE, Some(unit::ADMIN)),
        Request::of(user::PAUL, None),
    ];
    for request in requests {
        recorded(api, neo, request, at).await;
    }
    recorded(
        api,
        neo,
        Request {
            answer: Some(15),
            ..Request::of(user::JULIEN, north)
        },
        before,
    )
    .await;
    spent(api, neo, user::JULIEN, 1_000_000, None, at).await;
    // On the operator's key: the amount re-invoiced, never its cost.
    spent(api, neo, user::MARC, 3_000_000, Some(5_000_000), at).await;
    spent(api, neo, user::MARC, 2_000_000, None, before).await;
}

fn names(units: &Value) -> Vec<Value> {
    units
        .as_array()
        .unwrap()
        .iter()
        .map(|u| json!([u["name"], u["people"], u["requests"], u["minutesSaved"]]))
        .collect()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_company_s_figures_are_told_by_unit_and_compared() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    cleared(tenant::ID).await;
    let alpha = skill(&paul, "bilan-alpha", Some(20)).await;
    let beta = skill(&paul, "bilan-beta", Some(15)).await;
    known_figures(&api, alpha.parse().unwrap(), beta.parse().unwrap()).await;
    let set = paul.put("/admin/hourly-cost", json!({ "euros": 40 })).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());

    let shown = paul.get(REPORT).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.text());
    let report = shown.json();
    let (at, _) = moments();
    let spans = spans(ReportPeriod::PreviousMonth, Utc::now());
    assert_eq!(report["period"], "previous_month");
    assert_eq!(report["firstDay"], spans.current.first_day.to_string());
    assert_eq!(report["hourlyCostEuros"], 40);
    assert_eq!(
        report["current"],
        json!({
            "requests": 10,
            "minutesSaved": 125,
            // 125 minutes at 40 euros an hour.
            "valueEuros": 83,
            "costMicros": 6_000_000,
            "costPerHourMicros": 2_880_000,
            "estimatedByAnswer": 4,
            "estimatedBySkill": 2,
            "answerable": 9,
            "answered": 4,
            "actionsApproved": 1,
            "actionsRefused": 1,
        })
    );
    assert_eq!(report["previous"]["requests"], 1);
    assert_eq!(report["previous"]["minutesSaved"], 15);
    assert_eq!(report["previous"]["costMicros"], 2_000_000);

    // Five people in the north team; the south team's two with Claire,
    // Isabelle and Paul.
    assert_eq!(report["minUnitPeople"], 5);
    assert_eq!(
        names(&report["units"]),
        [json!(["Équipe Nord", 5, 5, 50]), json!([null, 5, 5, 75]),]
    );
    assert!(!report.to_string().contains("Équipe Sud"));
    assert_eq!(report["units"][0]["id"], unit::TEAM_NORTH.to_string());
    assert_eq!(report["units"][1]["id"], Value::Null);

    // Each request counted under the skill that gave it its time; the one
    // Claire alone used is not listed, its request still in the totals.
    assert_eq!(
        report["skills"],
        json!([{ "name": "bilan-alpha", "requests": 5, "minutesSaved": 50 }])
    );
    assert!(!report.to_string().contains("bilan-beta"));
    // Hers in her own.
    let claire = api.sign_in(user::CLAIRE).await.get(OWN).await.json();
    assert_eq!(
        claire["skills"],
        json!([{ "name": "bilan-beta", "requests": 1, "minutesSaved": 15 }])
    );
    // Every day of the month, the requests on theirs.
    let series = report["series"].as_array().unwrap();
    assert_eq!(series.len(), spans.current.last_day.day0() as usize + 1);
    let day = at
        .with_timezone(&mimorya_core::time_zone::PLATFORM_TIME_ZONE)
        .date_naive()
        .to_string();
    let point = series.iter().find(|p| p["start"] == day).unwrap();
    assert_eq!(
        (
            &point["requests"],
            &point["minutesSaved"],
            &point["costMicros"]
        ),
        (&json!(10), &json!(125), &json!(6_000_000))
    );

    // Without an hourly cost, hours alone.
    paul.put("/admin/hourly-cost", json!({ "euros": null }))
        .await;
    let report = paul.get(REPORT).await.json();
    assert_eq!(report["hourlyCostEuros"], Value::Null);
    assert_eq!(report["current"]["valueEuros"], Value::Null);
    remove(&paul, &alpha).await;
    remove(&paul, &beta).await;
    // A skill removed leaves the list; its requests stay counted.
    let report = paul.get(REPORT).await.json();
    assert_eq!(report["skills"], json!([]));
    assert_eq!(report["current"]["minutesSaved"], 125);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_others_are_five_people_or_none() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    cleared(tenant::ID).await;
    let (at, _) = moments();
    let north = Some(unit::TEAM_NORTH);
    for person in [
        user::JULIEN,
        user::LUCAS,
        user::EMMA,
        user::NADIA,
        user::HUGO,
    ] {
        recorded(&api, tenant::ID, Request::of(person, north), at).await;
    }
    // A request that failed elsewhere: no one, and no line.
    let failed = Request {
        completed: false,
        ..Request::of(user::ISABELLE, Some(unit::ADMIN))
    };
    recorded(&api, tenant::ID, failed, at).await;
    // The north team alone: shown apart, no one else.
    let report = paul.get(REPORT).await.json();
    assert_eq!(names(&report["units"]), [json!(["Équipe Nord", 5, 5, 0])]);

    // Claire alone outside it would be the total less the north team:
    // the north team joins her.
    recorded(&api, tenant::ID, Request::of(user::CLAIRE, None), at).await;
    let report = paul.get(REPORT).await.json();
    assert_eq!(names(&report["units"]), [json!([null, 6, 6, 0])]);
    assert!(!report.to_string().contains("Équipe Nord"));
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn people_are_counted_not_requests_nor_those_that_failed() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    cleared(tenant::ID).await;
    let solo = skill(&paul, "bilan-solo", Some(10)).await;
    let with_solo = Some((solo.parse().unwrap(), 10));
    let (at, _) = moments();
    let north = Some(unit::TEAM_NORTH);
    // Julien alone, five times, with the skill.
    for _ in 0..5 {
        let request = Request {
            skill: with_solo,
            ..Request::of(user::JULIEN, north)
        };
        recorded(&api, tenant::ID, request, at).await;
    }
    // The four others of his team with it too, and failed: the line would
    // still be his.
    for person in [user::LUCAS, user::EMMA, user::NADIA, user::HUGO] {
        let failed = Request {
            completed: false,
            skill: with_solo,
            ..Request::of(person, north)
        };
        recorded(&api, tenant::ID, failed, at).await;
    }
    let report = paul.get(REPORT).await.json();
    // Neither his team nor the skill apart: only the company's total.
    assert_eq!(names(&report["units"]), [json!([null, 1, 5, 50])]);
    assert_eq!(report["skills"], json!([]));
    assert!(!report.to_string().contains("Équipe Nord"));
    remove(&paul, &solo).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn each_person_reads_their_own_and_no_one_else_s() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    cleared(tenant::ID).await;
    let alpha = skill(&paul, "bilan-propre", Some(20)).await;
    known_figures(&api, alpha.parse().unwrap(), alpha.parse().unwrap()).await;
    paul.put("/admin/hourly-cost", json!({ "euros": 40 })).await;

    let marc = api.sign_in(user::MARC).await;
    let own = marc.get(OWN).await;
    assert_eq!(own.status, StatusCode::OK, "{}", own.text());
    let own = own.json();
    assert_eq!(own["current"]["requests"], 1);
    assert_eq!(own["current"]["minutesSaved"], 60);
    assert_eq!(own["current"]["costMicros"], 5_000_000);
    assert_eq!(own["previous"]["costMicros"], 2_000_000);
    // In hours: the company's hourly cost is not his to read.
    assert_eq!(own["hourlyCostEuros"], Value::Null);
    assert_eq!(own["current"]["valueEuros"], Value::Null);
    assert_eq!(own["units"], Value::Null);
    let julien = api.sign_in(user::JULIEN).await.get(OWN).await.json();
    assert_eq!(julien["current"]["minutesSaved"], 30);
    assert_eq!(julien["previous"]["minutesSaved"], 15);

    // No one asks for another's: no route takes a person.
    let named = marc.get(&format!("{OWN}&userId={}", user::JULIEN)).await;
    assert_eq!(named.status, StatusCode::BAD_REQUEST, "{}", named.text());
    // The company's is for who holds value:read on all of it.
    let refused = marc.get(REPORT).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
    let mut partial = create_partial_admin(&api, &paul, "bilan.partiel").await;
    let partial = activate(&api, &mut partial).await;
    let refused = partial.get(REPORT).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN, "{}", refused.text());
    // An unknown period is refused, not guessed.
    let odd = paul.get("/value-report?period=year").await;
    assert_eq!(odd.status, StatusCode::BAD_REQUEST, "{}", odd.text());
    paul.put("/admin/hourly-cost", json!({ "euros": null }))
        .await;
    remove(&paul, &alpha).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_company_s_report_holds_nothing_of_another() {
    let api = TestApi::start().await;
    let paul = api.sign_in(user::PAUL).await;
    cleared(tenant::ID).await;
    cleared(OTHER_TENANT_ID).await;
    let (at, _) = moments();
    recorded(&api, tenant::ID, Request::of(user::MARC, None), at).await;
    for _ in 0..6 {
        recorded(&api, OTHER_TENANT_ID, Request::of(OTHER_USER_ID, None), at).await;
    }
    spent(&api, OTHER_TENANT_ID, OTHER_USER_ID, 9_000_000, None, at).await;

    let report = paul.get(REPORT).await.json();
    assert_eq!(report["current"]["requests"], 1);
    assert_eq!(report["current"]["costMicros"], 0);
    assert_eq!(names(&report["units"]), [json!([null, 1, 1, 0])]);

    // Néo's transaction reads none of the other's ledger, nor writes it.
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let foreign: i64 =
        sqlx::query_scalar("select count(*) from request_outcomes where tenant_id = $1")
            .bind(OTHER_TENANT_ID)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    assert_eq!(foreign, 0);
    let forged = sqlx::query(
        "insert into request_outcomes (tenant_id, run_id, outcome, finished_at) \
         values ($1, gen_random_uuid(), 'completed', now())",
    )
    .bind(OTHER_TENANT_ID)
    .execute(&mut *tx)
    .await;
    assert!(forged.is_err());
    drop(tx);
    cleared(OTHER_TENANT_ID).await;
}
