//! Runtime: a run that starts where an earlier turn of its conversation, or
//! an earlier stage of its mission, read a suspect external content starts
//! held so (ADR-257): each action that acts waits for a person, saying where
//! the content was read, even with nothing suspect read since. It stays so
//! once resumed, lifts no refusal and lets reads run. A content it reads
//! itself says so instead.

mod support;

use std::collections::{HashMap, HashSet};

use mimorya_agent::runtime::{
    ApprovalDecision, EarlierSuspect, RunCheckpoint, RunOutcome, ScreenVerdict, StartInput,
};
use mimorya_agent::testing::{ScriptedStep, call};
use mimorya_core::autonomy::{AutonomyLevel, AutonomyPolicy};
use serde_json::json;
use support::{Harness, Options, setup};

/// A company that lets `planning_apply` run without validation.
fn autonomous() -> Options {
    Options {
        autonomy: Some(AutonomyPolicy {
            level: AutonomyLevel::AutonomousLimited,
            autonomous_tools: HashSet::from(["planning_apply".to_string()]),
        }),
        ..Options::default()
    }
}

/// Reads, then acts.
fn read_then_act() -> Vec<ScriptedStep> {
    vec![
        ScriptedStep::calls("", vec![call("jobs_search", json!({ "query": "x" }))]),
        ScriptedStep::calls("", vec![call("planning_apply", json!({ "slots": 1 }))]),
        ScriptedStep::text("Fait."),
    ]
}

/// Starts `h`'s run where an earlier one read a suspect content, if any.
async fn start(h: &Harness, earlier_suspect: Option<EarlierSuspect>) -> RunOutcome {
    let input = StartInput {
        system: "SYSTEM".into(),
        history: Vec::new(),
        user_turn: "Fais la synthèse".into(),
        user_images: Vec::new(),
        unavailable: Default::default(),
        evidence: Vec::new(),
        decided: Vec::new(),
        skills_shown: Vec::new(),
        earlier_suspect,
        joined: Default::default(),
    };
    h.runtime.start(input).await.expect("run")
}

fn first_reason(h: &Harness) -> String {
    h.ports.approval_requests()[0].1.reason.clone()
}

#[tokio::test]
async fn an_action_after_a_suspect_turn_waits_saying_where_it_was_read() {
    for (earlier, reader) in [
        (
            EarlierSuspect::Conversation,
            "cette conversation a lu plus tôt",
        ),
        (EarlierSuspect::Mission, "cette mission a lu plus tôt"),
    ] {
        let h = setup(read_then_act(), autonomous());
        let RunOutcome::AwaitingApproval { checkpoint, .. } = start(&h, Some(earlier)).await else {
            panic!("expected a pause")
        };
        // Nothing read now is suspect: the run is held to what was read
        // before it, and its read ran.
        assert!(!checkpoint.external_suspect);
        assert_eq!(checkpoint.earlier_suspect, Some(earlier));
        assert_eq!(h.ports.screened(), ["jobs_search"]);
        assert!(h.applied.lock().unwrap().is_empty());
        assert_eq!(
            first_reason(&h),
            format!(
                "Validation demandée : {reader} un contenu externe qui contient, ou peut \
                 contenir, des instructions destinées à l’IA"
            )
        );
    }
}

#[tokio::test]
async fn an_action_already_awaiting_a_validation_says_why_too() {
    for (earlier, said) in [
        (
            EarlierSuspect::Conversation,
            "Contenu externe suspect lu plus tôt dans cette conversation",
        ),
        (
            EarlierSuspect::Mission,
            "Contenu externe suspect lu plus tôt dans cette mission",
        ),
    ] {
        let h = setup(read_then_act(), Options::default());
        assert_eq!(start(&h, Some(earlier)).await.status(), "awaiting_approval");
        assert_eq!(
            first_reason(&h),
            format!("Action modifiant des données · {said}")
        );
    }
}

#[tokio::test]
async fn a_content_the_run_reads_itself_says_so_first() {
    let h = setup(read_then_act(), Options::default());
    h.ports.screen_says(ScreenVerdict::Suspect);
    let outcome = start(&h, Some(EarlierSuspect::Conversation)).await;
    assert_eq!(outcome.status(), "awaiting_approval");
    assert_eq!(
        first_reason(&h),
        "Action modifiant des données · Contenu externe suspect lu pendant cette demande"
    );
}

#[tokio::test]
async fn without_an_earlier_suspect_turn_nothing_changes() {
    let h = setup(read_then_act(), autonomous());
    assert_eq!(start(&h, None).await.status(), "completed");
    assert_eq!(*h.applied.lock().unwrap(), vec![json!({ "slots": 1 })]);
}

#[tokio::test]
async fn it_stays_held_once_resumed_and_lifts_no_refusal() {
    let mut options = Options {
        autonomy: Some(AutonomyPolicy {
            level: AutonomyLevel::AutonomousLimited,
            autonomous_tools: HashSet::from([
                "planning_apply".to_string(),
                "users_disable".to_string(),
            ]),
        }),
        ..Options::default()
    };
    // It may not disable accounts, which it would do alone.
    options.allowed_permissions = Some(HashSet::from(["intervention:read".to_string()]));
    let steps = vec![
        ScriptedStep::calls("", vec![call("planning_apply", json!({ "slots": 1 }))]),
        // Resumed: a refusal stays one, the next action waits again.
        ScriptedStep::calls(
            "",
            vec![
                call("users_disable", json!({ "userId": "u-1" })),
                call("planning_apply", json!({ "slots": 2 })),
            ],
        ),
    ];
    let h = setup(steps, options);
    let RunOutcome::AwaitingApproval {
        approvals,
        checkpoint,
    } = start(&h, Some(EarlierSuspect::Mission)).await
    else {
        panic!("expected a pause")
    };
    // Kept through its stored form, under the name the platform looks for.
    let stored = serde_json::to_value(&checkpoint).unwrap();
    assert_eq!(stored["earlierSuspect"], "mission");
    let checkpoint: RunCheckpoint = serde_json::from_value(stored).unwrap();
    let decisions = HashMap::from([(approvals[0].approval_id, ApprovalDecision::approved())]);
    let resumed = h.runtime.resume(checkpoint, &decisions).await.unwrap();
    assert_eq!(resumed.status(), "awaiting_approval");
    assert_eq!(*h.applied.lock().unwrap(), vec![json!({ "slots": 1 })]);
    let requests = h.ports.approval_requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].1.tool_name, "planning_apply");
    assert!(
        requests[1].1.reason.contains("cette mission a lu plus tôt"),
        "{}",
        requests[1].1.reason
    );
    let denied = (h.ports.tool_records().into_iter())
        .find(|r| r.tool_name == "users_disable")
        .unwrap();
    assert_eq!(denied.decision, "deny");
}
