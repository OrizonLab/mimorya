//! A suspect external content read by a turn of a conversation, or a stage
//! of a mission (ADR-213, D6), holds the turns and stages after it
//! (ADR-257), on the API: each later validation says where it was read,
//! even once the company's detection is off; another conversation is not
//! held. (An action allowed alone, put to validation, and a resumed run
//! held still, are tested on the engine:
//! `crates/agent/tests/runtime_suspicion_carried.rs`.)

use crate::support;

use axum::http::StatusCode;
use mimorya_agent::runtime::{
    SUSPECT_CONTENT_READ, SUSPECT_CONTENT_READ_EARLIER, SUSPECT_CONTENT_READ_EARLIER_IN_MISSION,
};
use mimorya_agent::testing::ScriptedStep;
use mimorya_connectors::testing::{FakeJev, JEV_KEY};
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::decisions::{set, settings};
use support::missions::{entrust, executing, spending_stage, stages, stop};
use support::owner::owner_runs;
use support::planning::{apply_proposal, propose};
use support::queue::take_queued;
use support::{Client, TestApi};
use uuid::Uuid;

/// The detection set to `mode` at 0.5, Jev the engine.
fn detecting(mode: &str) -> Value {
    let mut body = settings("jev", Some(JEV_KEY));
    body["usages"][5] = json!({ "key": "injectionDetection", "mode": mode, "threshold": 0.5 });
    body
}

async fn opened(marc: &Client<'_>) -> String {
    let conversation = marc.post("/conversations", json!({})).await.json();
    conversation["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

/// The reason of the validation `run_id` awaits.
async fn reason_of(marc: &Client<'_>, run_id: &str) -> (String, String) {
    let approvals = marc.get("/approvals").await.json();
    let approval = approvals["approvals"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["runId"] == run_id)
        .expect("validation requested")
        .clone();
    let id = approval["id"].as_str().unwrap().to_string();
    (id, approval["reason"].as_str().unwrap().to_string())
}

/// Asks in `conversation` to plan `intervention` at `start_time`, then
/// refuses the validation the run awaits, which ends it: its reason.
async fn refused(
    api: &TestApi,
    marc: &Client<'_>,
    conversation: &str,
    (intervention, start_time): (&str, &str),
) -> String {
    api.script(vec![
        propose(intervention, start_time),
        apply_proposal(""),
        ScriptedStep::text("Rien n’est appliqué."),
    ]);
    let started = marc
        .post(
            &format!("/conversations/{conversation}/messages"),
            json!({ "content": format!("Planifie {intervention}") }),
        )
        .await;
    assert_eq!(started.status, StatusCode::ACCEPTED, "{}", started.text());
    let run_id = started.json()["runId"].as_str().unwrap().to_string();
    api.idle().await;
    let (approval, reason) = reason_of(marc, &run_id).await;
    let decision = format!("/approvals/{approval}/decision");
    let decided = marc.post(&decision, json!({ "approved": false })).await;
    assert_eq!(decided.status, StatusCode::OK, "{}", decided.text());
    api.idle().await;
    assert_eq!(api.model.as_ref().unwrap().remaining(), 0, "steps left");
    reason
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_turn_after_a_suspect_one_waits_saying_so_even_once_the_detection_is_off() {
    let jev = FakeJev::serve().await;
    let api = TestApi::start_with_jev(&jev, true).await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;

    // Off, in a conversation of its own: the policy's reason alone.
    set(&paul, detecting("off")).await;
    let other = opened(&marc).await;
    let policy = refused(&api, &marc, &other, ("INT-2049", "09:00")).await;
    assert!(!policy.contains("Contenu externe"), "{policy}");

    // Active: Jev says yes, the turn read a suspect content.
    set(&paul, detecting("active")).await;
    let held = opened(&marc).await;
    let reason = refused(&api, &marc, &held, ("INT-2049", "10:00")).await;
    assert_eq!(reason, format!("{policy} · {SUSPECT_CONTENT_READ}"));

    // Off again: nothing asked, yet the conversation's next turn is held to
    // what its earlier one read.
    set(&paul, detecting("off")).await;
    let asked = jev.asked().len();
    let reason = refused(&api, &marc, &held, ("INT-2052", "11:00")).await;
    assert_eq!(reason, format!("{policy} · {SUSPECT_CONTENT_READ_EARLIER}"));
    // And so is the one after it, through the turn it follows alone: the
    // turn that read it no longer says so, as once the retention has
    // deleted it (ADR-256).
    let conversation = Uuid::parse_str(&held).unwrap();
    owner_runs(
        "update agent_runs set state = state - 'externalSuspect' \
         where conversation_id = $1 and state->>'externalSuspect' = 'true'",
        &[conversation],
    )
    .await;
    let reason = refused(&api, &marc, &held, ("INT-2052", "12:00")).await;
    assert!(reason.ends_with(SUSPECT_CONTENT_READ_EARLIER), "{reason}");
    assert_eq!(jev.asked().len(), asked);

    // Another conversation is not held.
    let reason = refused(&api, &marc, &other, ("INT-2049", "13:00")).await;
    assert_eq!(reason, policy);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_mission_stage_after_a_suspect_one_waits_saying_so() {
    let jev = FakeJev::serve().await;
    // Unpriced: its first stage hands over once its steps are spent.
    let api = TestApi::start_with_jev_unpriced(&jev).await;
    executing(&api);
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    set(&paul, detecting("off")).await;
    let alone = opened(&marc).await;
    let policy = refused(&api, &marc, &alone, ("INT-2049", "09:00")).await;

    // Its first stage reads the interventions, said suspect, until its
    // budget is spent: it hands over.
    set(&paul, detecting("active")).await;
    let id = entrust(&marc, "Suivi de la semaine").await;
    api.script(spending_stage(
        "Fait : INT-2049 relue. Reste : proposer son suivi.",
    ));
    assert_eq!(take_queued(&api).await, 1);
    assert_eq!(api.model.as_ref().unwrap().remaining(), 0, "steps left");

    // The next stage, the detection off, asks to apply: held to what the
    // first one read.
    set(&paul, detecting("off")).await;
    api.script(vec![propose("INT-2052", "15:00"), apply_proposal("")]);
    assert_eq!(take_queued(&api).await, 1);
    let both = stages(id).await;
    assert_eq!(both.len(), 2, "{both:?}");
    let (_, reason) = reason_of(&marc, &both[1].0.to_string()).await;
    assert_eq!(
        reason,
        format!("{policy} · {SUSPECT_CONTENT_READ_EARLIER_IN_MISSION}")
    );
    assert_eq!(stop(&marc, id).await, StatusCode::OK);
}
