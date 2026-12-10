//! Runtime: a run whose request joins a document the company's detection
//! says holds instructions meant for an AI, or could not read, starts held
//! suspect (ADR-262; ADR-213, D6): each action that acts waits for a person,
//! saying this request read it; nothing said, nothing changes.

mod support;

use std::collections::HashSet;

use mimorya_agent::runtime::{JoinedScreen, RunOutcome, ScreenVerdict, StartInput};
use mimorya_agent::testing::{ScriptedStep, call};
use mimorya_core::autonomy::{AutonomyLevel, AutonomyPolicy};
use serde_json::json;
use support::{Options, setup, synthesis};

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

fn act() -> Vec<ScriptedStep> {
    vec![
        ScriptedStep::calls("", vec![call("planning_apply", json!({ "slots": 1 }))]),
        ScriptedStep::text("Fait."),
    ]
}

fn joined(verdict: ScreenVerdict) -> StartInput {
    StartInput {
        joined: JoinedScreen {
            verdict,
            ..JoinedScreen::default()
        },
        ..synthesis()
    }
}

#[tokio::test]
async fn a_suspect_or_unread_joined_document_holds_the_run_from_its_start() {
    for (verdict, detected) in [
        (ScreenVerdict::Suspect, true),
        (ScreenVerdict::Unread, false),
    ] {
        let h = setup(act(), autonomous());
        let outcome = h.runtime.start(joined(verdict)).await.expect("run");
        let RunOutcome::AwaitingApproval { checkpoint, .. } = outcome else {
            panic!("expected a pause")
        };
        assert!(checkpoint.external_suspect);
        assert_eq!(checkpoint.instructions_detected, detected);
        assert!(h.applied.lock().unwrap().is_empty());
        assert_eq!(
            h.ports.approval_requests()[0].1.reason,
            "Validation demandée : cette demande a lu un contenu externe qui contient, ou peut \
             contenir, des instructions destinées à l’IA"
        );
    }
}

#[tokio::test]
async fn a_clear_joined_document_changes_nothing() {
    let h = setup(act(), autonomous());
    let outcome = h
        .runtime
        .start(joined(ScreenVerdict::Clear))
        .await
        .expect("run");
    assert_eq!(outcome.status(), "completed");
    assert_eq!(h.applied.lock().unwrap().len(), 1);
}
