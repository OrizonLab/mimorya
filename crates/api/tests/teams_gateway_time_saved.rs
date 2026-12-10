//! The question « Cette réponse vous a-t-elle fait gagner du temps ? » in
//! Teams (ADR-251): the answer to a request that came to its end is
//! followed in the personal conversation by the question, a message of its
//! own whose card shows its five answers as buttons, the one already given
//! in the application marked; pressed, the answer is recorded as the
//! person's, read back in the application, marked on its button, and
//! changed by pressing another. A question card Teams refuses has the
//! answer written once, recorded, and is not tried again; one Teams takes
//! without numbering it records nothing. A pause and a request with an
//! action refused ask nothing. Only a button pressed on the card of the
//! request it names counts: another request named on it, or the button
//! pressed on another of the bot's messages, or in another's conversation,
//! a temporary password still to replace, a paused gateway, a Teams person
//! not linked, or linked to another account than the request's, record
//! nothing.

use crate::support;

use axum::http::StatusCode;
use mimorya_agent::testing::ScriptedStep;
use mimorya_connectors::testing::{FakeTeams, TeamsSent};
use mimorya_core::demo::user;
use mimorya_core::gateways::teams::time_saved_card;
use serde_json::{Value, json};
use support::queue::as_owner;
use support::slack_conversations::answer;
use support::sso::SSO_DEPLOYMENT;
use support::teams::{LEA_TEAMS, MARC_TEAMS, link_code};
use support::teams_conversations::{
    TIME_SAVED, last_said, linked_teams, open_teams_conversation, said_to, talk, teams_replies,
    teams_runs,
};
use support::teams_validations::{asked, buttons, choice, latest_card, message, press};
use support::time_saved::feedback;
use support::{Client, TestApi, email};
use uuid::Uuid;

const STALE: &str = "Ce bouton n’est plus valable : rien n’a été enregistré\\.";
const TEMPORARY: &str = "update users set must_change_password = true where id = $1";

/// What the buttons of the question's card say.
fn labels(question: &TeamsSent) -> Vec<String> {
    let card = question.card.as_ref().expect("its card");
    buttons(card).into_iter().map(|(title, _)| title).collect()
}

/// What the button of the answer of `minutes` carries on `question`.
fn carried(question: &TeamsSent, minutes: &str) -> Value {
    let card = question.card.as_ref().expect("its card");
    (buttons(card).into_iter())
        .map(|(_, value)| value)
        .find(|value| value["minutes"] == minutes)
        .expect("its button")
}

/// What a button would carry for the answer of `minutes` to `run`.
fn naming(run: Uuid, minutes: i32) -> Value {
    json!({ "mimorya": "t", "minutes": minutes.to_string(), "run": run.to_string() })
}

/// Marc's question answered in Teams, its answer written: its run, its
/// conversation, and what was written then, the answer and its question.
async fn answered(
    api: &TestApi,
    teams: &FakeTeams,
    (id, marc): (Uuid, &Client<'_>),
) -> (Uuid, Uuid, Vec<TeamsSent>) {
    let before = said_to(teams, MARC_TEAMS.0).len();
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    talk(
        api,
        teams,
        id,
        "a-1",
        MARC_TEAMS,
        "Quelles visites demain ?",
    )
    .await;
    let run = teams_runs(api).await.remove(0).0;
    assert_eq!(answer(api).await, 1);
    let conversation = open_teams_conversation(api, id, MARC_TEAMS.0, user::MARC)
        .await
        .expect("its conversation");
    assert_eq!(feedback(marc, conversation, run).await, Value::Null);
    let written = said_to(teams, MARC_TEAMS.0).split_off(before);
    (run, conversation, written)
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_answer_asks_and_the_button_pressed_records_his() {
    let teams = FakeTeams::start().await;
    let api = TestApi::start_with_teams(&SSO_DEPLOYMENT, &teams.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_teams(&api, &teams, (&paul, &marc), MARC_TEAMS, user::MARC).await;
    let (run, conversation, written) = answered(&api, &teams, (id, &marc)).await;

    // Asked in a message of its own, right under the answer.
    assert_eq!(written.len(), 2, "{written:?}");
    let question = written[1].clone();
    assert!(
        written[0]
            .text
            .starts_with("Trois visites demain à Lyon\\.")
    );
    assert_eq!(written[0].card, None);
    assert_eq!(question.text, TIME_SAVED);
    assert_eq!(question.card, Some(time_saved_card(run, None)));
    assert_eq!(
        labels(&question),
        ["Non", "~5 min", "~15 min", "~30 min", "1 h ou plus"]
    );

    // Pressed: recorded as his, read back in the application, marked.
    let pressed = (id, question.id.as_str());
    press(
        &api,
        &teams,
        pressed,
        ("a-2", MARC_TEAMS),
        carried(&question, "15"),
    )
    .await;
    assert_eq!(feedback(&marc, conversation, run).await, 15);
    let marked = message(&teams, &question.id);
    assert_eq!(marked.rewritten, 1);
    assert_eq!(marked.text, TIME_SAVED);
    assert_eq!(
        labels(&marked),
        ["Non", "~5 min", "✓ ~15 min", "~30 min", "1 h ou plus"]
    );

    // Another pressed instead: his answer changed.
    press(
        &api,
        &teams,
        pressed,
        ("a-3", MARC_TEAMS),
        carried(&marked, "60"),
    )
    .await;
    assert_eq!(feedback(&marc, conversation, run).await, 60);
    assert_eq!(
        labels(&message(&teams, &question.id)),
        ["Non", "~5 min", "~15 min", "~30 min", "✓ 1 h ou plus"]
    );
    // Nothing else said in the conversation.
    assert_eq!(
        said_to(&teams, MARC_TEAMS.0).last(),
        Some(&message(&teams, &question.id))
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_answer_given_in_the_application_is_marked() {
    let teams = FakeTeams::start().await;
    let api = TestApi::start_with_teams(&SSO_DEPLOYMENT, &teams.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_teams(&api, &teams, (&paul, &marc), MARC_TEAMS, user::MARC).await;
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    talk(
        &api,
        &teams,
        id,
        "a-1",
        MARC_TEAMS,
        "Quelles visites demain ?",
    )
    .await;
    let run = teams_runs(&api).await.remove(0).0;

    // Answered in the application before its answer is written there.
    let given = (marc.put(&format!("/runs/{run}/time-saved"), json!({ "minutes": 5 }))).await;
    assert_eq!(given.status, StatusCode::OK, "{}", given.text());
    assert_eq!(answer(&api).await, 1);
    let question = latest_card(&teams, MARC_TEAMS.0);
    assert_eq!(question.text, TIME_SAVED);
    assert_eq!(
        labels(&question),
        ["Non", "✓ ~5 min", "~15 min", "~30 min", "1 h ou plus"]
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_question_teams_refuses_never_has_the_answer_written_again() {
    let teams = FakeTeams::start().await;
    let api = TestApi::start_with_teams(&SSO_DEPLOYMENT, &teams.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_teams(&api, &teams, (&paul, &marc), MARC_TEAMS, user::MARC).await;

    // Teams takes the answer, not the question's card.
    teams.refuse_cards(true);
    let before = said_to(&teams, MARC_TEAMS.0).len();
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    talk(
        &api,
        &teams,
        id,
        "a-1",
        MARC_TEAMS,
        "Quelles visites demain ?",
    )
    .await;
    let attempts = teams.send_attempts();
    assert_eq!(answer(&api).await, 1);
    assert_eq!(
        teams.send_attempts(),
        attempts + 2,
        "the answer, then its question"
    );
    let written = said_to(&teams, MARC_TEAMS.0).split_off(before);
    assert_eq!(written.len(), 1, "{written:?}");
    assert!(
        written[0]
            .text
            .starts_with("Trois visites demain à Lyon\\.")
    );
    assert_eq!(
        teams_replies(&api, MARC_TEAMS.0).await,
        [(Some("sent".into()), 1)]
    );

    // Teams taking them again: neither the answer nor its question tried
    // again.
    teams.refuse_cards(false);
    assert_eq!(answer(&api).await, 0);
    assert_eq!(teams.send_attempts(), attempts + 2);
    assert_eq!(said_to(&teams, MARC_TEAMS.0).len(), before + 1);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_question_teams_does_not_number_records_nothing() {
    let teams = FakeTeams::start().await;
    let api = TestApi::start_with_teams(&SSO_DEPLOYMENT, &teams.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_teams(&api, &teams, (&paul, &marc), MARC_TEAMS, user::MARC).await;

    // Taken, its card shown, but its activity not said: nothing kept.
    teams.leave_unnumbered(true);
    let (run, conversation, written) = answered(&api, &teams, (id, &marc)).await;
    teams.leave_unnumbered(false);
    assert_eq!(written.len(), 2, "{written:?}");
    let question = &written[1];
    assert_eq!(question.text, TIME_SAVED);

    // Its button pressed: no longer valid, nothing recorded, nothing marked.
    let pressed = (id, question.id.as_str());
    press(
        &api,
        &teams,
        pressed,
        ("a-2", MARC_TEAMS),
        carried(question, "15"),
    )
    .await;
    assert_eq!(last_said(&teams, MARC_TEAMS.0), STALE);
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);
    assert_eq!(message(&teams, &question.id).rewritten, 0);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn neither_a_pause_nor_a_request_with_an_action_refused_asks() {
    let teams = FakeTeams::start().await;
    let api = TestApi::start_with_teams(&SSO_DEPLOYMENT, &teams.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_teams(&api, &teams, (&paul, &marc), MARC_TEAMS, user::MARC).await;
    let (run, approval) = asked(&api, &teams, (id, MARC_TEAMS), "Planning inchangé.").await;

    // The pause: its action's card only.
    assert_eq!(answer(&api).await, 1);
    let pause = latest_card(&teams, MARC_TEAMS.0);
    assert_ne!(pause.text, TIME_SAVED);

    // Refused, then come to its end: nothing asked.
    let pressed = (id, pause.id.as_str());
    press(
        &api,
        &teams,
        pressed,
        ("a-11", MARC_TEAMS),
        choice(approval, false),
    )
    .await;
    assert_eq!(answer(&api).await, 1);
    let said = last_said(&teams, MARC_TEAMS.0);
    assert!(said.starts_with("Planning inchangé\\."), "{said}");
    assert!(
        said_to(&teams, MARC_TEAMS.0)
            .iter()
            .all(|m| m.text != TIME_SAVED)
    );
    assert_eq!(teams_runs(&api).await.remove(0).2, "completed");
    let conversation = open_teams_conversation(&api, id, MARC_TEAMS.0, user::MARC)
        .await
        .unwrap();
    let run = Uuid::parse_str(&run).unwrap();
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_his_own_press_on_the_question_s_card_records_his_answer() {
    let teams = FakeTeams::start().await;
    let api = TestApi::start_with_teams(&SSO_DEPLOYMENT, &teams.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_teams(&api, &teams, (&paul, &marc), MARC_TEAMS, user::MARC).await;
    let (run, conversation, written) = answered(&api, &teams, (id, &marc)).await;
    let (reply, question) = (&written[0], &written[1]);
    let on_card = (id, question.id.as_str());
    let unanswered = || async { feedback(&marc, conversation, run).await == Value::Null };

    // Another request named on its card, or its button pressed on the
    // answer: no longer valid, said so.
    press(
        &api,
        &teams,
        on_card,
        ("a-2", MARC_TEAMS),
        naming(Uuid::new_v4(), 30),
    )
    .await;
    assert_eq!(last_said(&teams, MARC_TEAMS.0), STALE);
    let on_reply = (id, reply.id.as_str());
    press(&api, &teams, on_reply, ("a-3", MARC_TEAMS), naming(run, 30)).await;
    assert_eq!(last_said(&teams, MARC_TEAMS.0), STALE);
    assert!(unanswered().await);

    // The gateway paused: nothing, and nothing said.
    let before = teams.sent().len();
    let path = format!("/admin/gateways/{id}");
    let paused = paul.patch(&path, json!({ "enabled": false })).await;
    assert_eq!(paused.status, StatusCode::OK, "{}", paused.text());
    press(&api, &teams, on_card, ("a-4", MARC_TEAMS), naming(run, 30)).await;
    let resumed = paul.patch(&path, json!({ "enabled": true })).await;
    assert_eq!(resumed.status, StatusCode::OK, "{}", resumed.text());
    assert_eq!(teams.sent().len(), before, "nothing said");
    assert!(unanswered().await);

    // His temporary password still to replace: told so, nothing recorded.
    as_owner(TEMPORARY, user::MARC).await;
    press(&api, &teams, on_card, ("a-5", MARC_TEAMS), naming(run, 30)).await;
    as_owner(&TEMPORARY.replace("true", "false"), user::MARC).await;
    let said = last_said(&teams, MARC_TEAMS.0);
    assert!(said.contains("mot de passe provisoire"), "{said}");
    assert!(unanswered().await);

    // Léa, linked, with his card's activity, in her own conversation: not
    // a card of hers.
    let lea = api.sign_in(user::LEA).await;
    teams.add_person(LEA_TEAMS.0, LEA_TEAMS.1, &email(user::LEA));
    let code = link_code(&api, &teams, id, "l-1", LEA_TEAMS).await;
    let linked = (lea.post("/account/gateways/link", json!({ "code": code }))).await;
    assert_eq!(linked.status, StatusCode::OK, "{}", linked.text());
    press(&api, &teams, on_card, ("l-2", LEA_TEAMS), naming(run, 30)).await;
    assert_eq!(last_said(&teams, LEA_TEAMS.0), STALE);
    assert!(unanswered().await);

    // A Teams person not linked: offered a link, nothing recorded.
    let unknown = ("7c3d4e5f-6a7b-4c8d-9e0f-1a2b3c4d5e6f", "Inconnu");
    press(&api, &teams, on_card, ("u-1", unknown), naming(run, 30)).await;
    let said = last_said(&teams, unknown.0);
    assert!(said.contains("[relier mon compte]("), "{said}");
    assert!(unanswered().await);

    // His Teams account linked since to Léa: his request is not hers to
    // answer.
    let removed = marc.delete(&format!("/account/gateways/{id}")).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
    teams.add_person(MARC_TEAMS.0, MARC_TEAMS.1, &email(user::LEA));
    let removed = lea.delete(&format!("/account/gateways/{id}")).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
    let code = link_code(&api, &teams, id, "a-6", MARC_TEAMS).await;
    let linked = (lea.post("/account/gateways/link", json!({ "code": code }))).await;
    assert_eq!(linked.status, StatusCode::OK, "{}", linked.text());
    press(&api, &teams, on_card, ("a-7", MARC_TEAMS), naming(run, 30)).await;
    assert_eq!(
        last_said(&teams, MARC_TEAMS.0),
        "Cette demande n’attend pas de réponse de votre compte : rien n’a été enregistré\\."
    );
    assert!(unanswered().await);
    // Its buttons as they were: nothing marked.
    assert_eq!(message(&teams, &question.id).rewritten, 0);
}
