//! The question « Cette réponse vous a-t-elle fait gagner du temps ? » in
//! Slack (ADR-251): the answer to a request that came to its end is
//! followed in its thread by the question, its five answers as buttons,
//! the one already given in the application marked; pressed, the answer is
//! recorded as the person's, read back in the application, marked on its
//! button, and changed by pressing another. A question Slack refuses has
//! the answer written once, recorded, and is not tried again. A pause and
//! a request with an action refused ask nothing. A button its message does not show, another
//! workspace, an unsigned press, a press in another's conversation, a
//! temporary password still to replace, a Slack user not linked, or linked
//! to another account than the request's, record nothing.

mod support;

use axum::http::StatusCode;
use mimorya_agent::testing::ScriptedStep;
use mimorya_connectors::testing::{FakeSlack, OTHER_WORKSPACE, SlackPost, WORKSPACE};
use mimorya_core::demo::user;
use mimorya_core::gateways::slack::time_saved_blocks;
use serde_json::{Value, json};
use support::queue::as_owner;
use support::slack_conversations::{
    MARC_SLACK, answer, confirm, conversation_of, link_code, linked, replies_of, settle,
    slack_runs, write, written,
};
use support::slack_validations::{ASKED_IN, asked, moved_to, posts_in, press, pressed_by};
use support::sso::SSO_DEPLOYMENT;
use support::{Client, TestApi, email};
use uuid::Uuid;

const QUESTION: &str = "Cette réponse vous a-t-elle fait gagner du temps ?";
const LEA_SLACK: &str = "U0LEAFONT";
const TEMPORARY: &str = "update users set must_change_password = true where id = $1";

/// The answer on the request `run`, as the application shows it to
/// `client`; null when none, or when the request takes none.
async fn feedback(client: &Client<'_>, conversation: Uuid, run: Uuid) -> Value {
    let shown = client.get(&format!("/conversations/{conversation}")).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.text());
    let shown = shown.json();
    (shown["feedback"].as_array().expect("its answers").iter())
        .find(|f| f["runId"] == run.to_string())
        .map_or(Value::Null, |f| f["minutes"].clone())
}

/// What the buttons of the question's message `post` say.
fn labels(post: &SlackPost) -> Vec<String> {
    let blocks = post.blocks.as_ref().expect("its blocks");
    let buttons = blocks[1]["elements"].as_array().expect("its buttons");
    (buttons.iter())
        .map(|b| b["text"]["text"].as_str().unwrap().to_owned())
        .collect()
}

/// What Slack sends when `person` of `workspace` presses the answer of
/// `minutes` to the request `run` in `post`.
fn answered_with(
    workspace: &str,
    person: &str,
    post: &SlackPost,
    minutes: i32,
    run: Uuid,
) -> String {
    let payload = json!({
        "type": "block_actions",
        "team": { "id": workspace },
        "user": { "id": person },
        "container": {
            "type": "message",
            "channel_id": post.channel,
            "message_ts": post.ts,
            "thread_ts": post.thread_ts,
        },
        "message": { "blocks": post.blocks.clone().unwrap_or(Value::Null) },
        "actions": [{
            "action_id": format!("time_saved_{minutes}"),
            "value": run.to_string(),
            "block_id": format!("time_saved:{run}"),
        }],
    });
    let encoded: String =
        url::form_urlencoded::byte_serialize(payload.to_string().as_bytes()).collect();
    format!("payload={encoded}")
}

/// Marc's question answered in Slack, its answer written: its run, its
/// conversation, and the question's message.
async fn answered(api: &TestApi, slack: &FakeSlack, gateway: Uuid) -> (Uuid, Uuid, SlackPost) {
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    let message = written(MARC_SLACK, "Quelles visites demain ?", ASKED_IN, None);
    write(api, gateway, &message).await;
    let (run, _) = slack_runs(api).await.remove(0);
    assert_eq!(answer(api).await, 1);
    let conversation = conversation_of(api, ASKED_IN)
        .await
        .expect("its conversation");
    let question = posts_in(slack, ASKED_IN).pop().expect("the question");
    (run, conversation, question)
}

/// The question's message as it stands now.
fn question_now(slack: &FakeSlack, question: &SlackPost) -> SlackPost {
    let posts = posts_in(slack, ASKED_IN);
    posts
        .into_iter()
        .find(|p| p.ts == question.ts)
        .expect("still there")
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_answer_asks_and_the_button_pressed_records_his() {
    let slack = FakeSlack::start().await;
    let api = TestApi::start_with_slack(&SSO_DEPLOYMENT, &slack.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let address = email(user::MARC);
    let gateway = linked(&api, &slack, &paul, &marc, (MARC_SLACK, &address)).await;
    let (run, conversation, question) = answered(&api, &slack, gateway).await;

    // Asked in a message of its own, right under the answer.
    let posts = posts_in(&slack, ASKED_IN);
    assert_eq!(posts.len(), 2);
    assert!(posts[0].text.starts_with("Trois visites demain à Lyon."));
    assert_eq!(posts[0].blocks, None);
    assert_eq!(question.text, QUESTION);
    assert_eq!(question.blocks, Some(json!(time_saved_blocks(run, None))));
    assert_eq!(
        labels(&question),
        ["Non", "~5 min", "~15 min", "~30 min", "1 h ou plus"]
    );
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);

    // Pressed: recorded as his, read back in the application, marked.
    let sent = answered_with(WORKSPACE, MARC_SLACK, &question, 15, run);
    assert_eq!(
        press(&api, gateway, &sent, false).await.status,
        StatusCode::OK
    );
    settle(&api).await;
    assert_eq!(feedback(&marc, conversation, run).await, 15);
    let marked = question_now(&slack, &question);
    assert_eq!(marked.updates, 1);
    assert_eq!(
        labels(&marked),
        ["Non", "~5 min", "✓ ~15 min", "~30 min", "1 h ou plus"]
    );

    // Another pressed instead: his answer changed.
    let sent = answered_with(WORKSPACE, MARC_SLACK, &marked, 60, run);
    press(&api, gateway, &sent, false).await;
    settle(&api).await;
    assert_eq!(feedback(&marc, conversation, run).await, 60);
    assert_eq!(
        labels(&question_now(&slack, &question)),
        ["Non", "~5 min", "~15 min", "~30 min", "✓ 1 h ou plus"]
    );
    // Nothing else said in the thread.
    assert_eq!(posts_in(&slack, ASKED_IN).len(), 2);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_answer_given_in_the_application_is_marked() {
    let slack = FakeSlack::start().await;
    let api = TestApi::start_with_slack(&SSO_DEPLOYMENT, &slack.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let address = email(user::MARC);
    let gateway = linked(&api, &slack, &paul, &marc, (MARC_SLACK, &address)).await;
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    let message = written(MARC_SLACK, "Quelles visites demain ?", ASKED_IN, None);
    write(&api, gateway, &message).await;
    let (run, _) = slack_runs(&api).await.remove(0);

    // Answered in the application before its answer is written here.
    let given = (marc.put(&format!("/runs/{run}/time-saved"), json!({ "minutes": 5 }))).await;
    assert_eq!(given.status, StatusCode::OK, "{}", given.text());
    assert_eq!(answer(&api).await, 1);
    let question = posts_in(&slack, ASKED_IN).pop().unwrap();
    assert_eq!(
        labels(&question),
        ["Non", "✓ ~5 min", "~15 min", "~30 min", "1 h ou plus"]
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_question_slack_refuses_never_has_the_answer_written_again() {
    let slack = FakeSlack::start().await;
    let api = TestApi::start_with_slack(&SSO_DEPLOYMENT, &slack.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let address = email(user::MARC);
    let gateway = linked(&api, &slack, &paul, &marc, (MARC_SLACK, &address)).await;

    // Slack takes the answer, not the question's buttons.
    slack.refuse_blocks(true);
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    let message = written(MARC_SLACK, "Quelles visites demain ?", ASKED_IN, None);
    write(&api, gateway, &message).await;
    let before = slack.post_attempts();
    assert_eq!(answer(&api).await, 1);
    assert_eq!(
        slack.post_attempts(),
        before + 2,
        "the answer, then its question"
    );
    let posts = posts_in(&slack, ASKED_IN);
    assert_eq!(posts.len(), 1, "{posts:?}");
    assert!(posts[0].text.starts_with("Trois visites demain à Lyon."));
    assert_eq!(replies_of(&api, ASKED_IN).await, [(Some("sent".into()), 1)]);

    // Slack taking them again: neither the answer nor its question tried
    // again.
    slack.refuse_blocks(false);
    assert_eq!(answer(&api).await, 0);
    assert_eq!(slack.post_attempts(), before + 2);
    assert_eq!(posts_in(&slack, ASKED_IN).len(), 1);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn neither_a_pause_nor_a_request_with_an_action_refused_asks() {
    let slack = FakeSlack::start().await;
    let api = TestApi::start_with_slack(&SSO_DEPLOYMENT, &slack.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let address = email(user::MARC);
    let gateway = linked(&api, &slack, &paul, &marc, (MARC_SLACK, &address)).await;
    let end = "Planning inchangé.";
    let run = asked(&api, (gateway, MARC_SLACK), end).await;

    // The pause: its action's buttons only.
    assert_eq!(answer(&api).await, 1);
    let pause = posts_in(&slack, ASKED_IN).remove(0);
    assert!(!pause.text.contains(QUESTION), "{}", pause.text);

    // Refused, then come to its end: nothing asked.
    press(&api, gateway, &pressed_by(MARC_SLACK, &pause, false), false).await;
    settle(&api).await;
    assert_eq!(answer(&api).await, 1);
    let posts = posts_in(&slack, ASKED_IN);
    assert_eq!(posts.len(), 2);
    assert!(posts[1].text.starts_with(end), "{}", posts[1].text);
    assert!(posts.iter().all(|p| p.text != QUESTION));
    let (_, status) = slack_runs(&api).await.remove(0);
    assert_eq!(status, "completed");
    let conversation = conversation_of(&api, ASKED_IN).await.unwrap();
    let run = Uuid::parse_str(&run).unwrap();
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_his_own_press_of_a_button_shown_records_his_answer() {
    let slack = FakeSlack::start().await;
    let api = TestApi::start_with_slack(&SSO_DEPLOYMENT, &slack.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let address = email(user::MARC);
    let gateway = linked(&api, &slack, &paul, &marc, (MARC_SLACK, &address)).await;
    let (run, conversation, question) = answered(&api, &slack, gateway).await;
    let said = |slack: &FakeSlack| slack.posts().last().unwrap().text.clone();
    let unanswered = || async { feedback(&marc, conversation, run).await == Value::Null };
    let before = slack.posts().len();

    // A request its message does not show, another workspace, unsigned,
    // or the gateway paused: nothing, and nothing said.
    let other = Uuid::new_v4();
    let claimed = answered_with(WORKSPACE, MARC_SLACK, &question, 30, other);
    press(&api, gateway, &claimed, false).await;
    let foreign = answered_with(OTHER_WORKSPACE, MARC_SLACK, &question, 30, run);
    press(&api, gateway, &foreign, false).await;
    let body = answered_with(WORKSPACE, MARC_SLACK, &question, 30, run);
    let unsigned = press(&api, gateway, &body, true).await;
    assert_eq!(unsigned.status, StatusCode::NOT_FOUND);
    let path = format!("/admin/gateways/{gateway}");
    let paused = paul.patch(&path, json!({ "enabled": false })).await;
    assert_eq!(paused.status, StatusCode::OK);
    press(&api, gateway, &body, false).await;
    let resumed = paul.patch(&path, json!({ "enabled": true })).await;
    assert_eq!(resumed.status, StatusCode::OK);
    settle(&api).await;
    assert!(unanswered().await);
    assert_eq!(slack.posts().len(), before, "nothing said");

    // His temporary password still to replace: told so, nothing recorded.
    as_owner(TEMPORARY, user::MARC).await;
    press(&api, gateway, &body, false).await;
    settle(&api).await;
    as_owner(&TEMPORARY.replace("true", "false"), user::MARC).await;
    assert!(
        said(&slack).contains("mot de passe provisoire"),
        "{}",
        said(&slack)
    );
    assert!(
        said(&slack).ends_with("rien n’a été enregistré."),
        "{}",
        said(&slack)
    );
    assert!(unanswered().await);

    // Léa, linked, in his conversation: nothing said there (ADR-131).
    let lea = api.sign_in(user::LEA).await;
    slack.add_person(LEA_SLACK, &email(user::LEA));
    let code = link_code(&api, &slack, gateway, LEA_SLACK).await;
    confirm(&lea, &code).await;
    let before = slack.posts().len();
    let theirs = answered_with(WORKSPACE, LEA_SLACK, &question, 30, run);
    press(&api, gateway, &theirs, false).await;
    settle(&api).await;
    assert_eq!(slack.posts().len(), before, "nothing said");
    assert!(unanswered().await);
    // In hers: his request is not hers to answer.
    let hers = moved_to(&question, LEA_SLACK);
    let sent = answered_with(WORKSPACE, LEA_SLACK, &hers, 30, run);
    press(&api, gateway, &sent, false).await;
    settle(&api).await;
    assert_eq!(
        said(&slack),
        "Cette demande n’attend pas de réponse de votre compte : rien n’a été enregistré."
    );
    assert!(unanswered().await);

    // A Slack user not linked, in their own: told so, and offered a link.
    slack.add_person("U0INCONNU", "inconnu@neo-maintenance.example");
    let unknown = moved_to(&question, "U0INCONNU");
    let sent = answered_with(WORKSPACE, "U0INCONNU", &unknown, 30, run);
    let before = slack.posts().len();
    press(&api, gateway, &sent, false).await;
    settle(&api).await;
    let told: Vec<String> = slack.posts()[before..]
        .iter()
        .map(|p| p.text.clone())
        .collect();
    assert_eq!(
        told.first().map(String::as_str),
        Some("Ce compte Slack n’est pas relié à votre compte : rien n’a été enregistré."),
        "{told:?}"
    );
    assert!(unanswered().await);
    // Its buttons as they were: nothing marked.
    assert_eq!(question_now(&slack, &question).updates, 0);
}
