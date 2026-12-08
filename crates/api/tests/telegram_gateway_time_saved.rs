//! The question « Cette réponse vous a-t-elle fait gagner du temps ? » in
//! Telegram (ADR-251): the answer to a request that came to its end asks
//! it, its five answers as buttons under it, the one already given in the
//! application marked; pressed, the answer is recorded as the person's,
//! read back in the application, marked on its button, and changed by
//! pressing another. A pause and a request with an action refused ask
//! nothing. A button no message shows, a press in another's chat, a
//! person who may not act yet, a Telegram account no longer linked, or
//! linked to another account than the request's, record nothing.

mod support;

use axum::http::StatusCode;
use mimorya_agent::testing::ScriptedStep;
use mimorya_connectors::testing::FakeTelegram;
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::slack_conversations::answer;
use support::sso::SSO_DEPLOYMENT;
use support::telegram::{LEA_TELEGRAM, LEA_USERNAME, MARC_TELEGRAM, MARC_USERNAME};
use support::telegram_conversations::{
    deliver, keyboard_of, last_brief, last_said, latest_number, link_to, linked_bot, talk,
    telegram_runs,
};
use support::telegram_validations::asked;
use support::{Client, TestApi, owner_url};
use uuid::Uuid;

const MARC: (i64, &str) = (MARC_TELEGRAM, MARC_USERNAME);
const LEA: (i64, &str) = (LEA_TELEGRAM, LEA_USERNAME);
const QUESTION: &str = "Cette réponse vous a-t-elle fait gagner du temps ?";

/// The answer on the request `run` of the conversation `conversation`, as
/// the application shows it to `client`; null when none, or when the
/// request takes none.
async fn feedback(client: &Client<'_>, conversation: Uuid, run: Uuid) -> Value {
    let shown = client.get(&format!("/conversations/{conversation}")).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.text());
    let shown = shown.json();
    (shown["feedback"].as_array().expect("its answers").iter())
        .find(|f| f["runId"] == run.to_string())
        .map_or(Value::Null, |f| f["minutes"].clone())
}

/// Runs `sql` on `id` and `value` as the database's owner.
async fn owned(sql: &str, id: Uuid, value: bool) {
    let owner = sqlx::PgPool::connect(owner_url()).await.unwrap();
    let query = sqlx::query(sql).bind(id).bind(value);
    query.execute(&owner).await.unwrap();
    owner.close().await;
}

/// What the buttons under the message numbered `number` say, row by row.
fn labels(telegram: &FakeTelegram, number: i64) -> Value {
    let keyboard = keyboard_of(telegram, number);
    let rows = keyboard["inline_keyboard"].as_array().expect("its buttons");
    (rows.iter())
        .map(|row| {
            let row = row.as_array().expect("a row");
            row.iter().map(|b| b["text"].clone()).collect::<Value>()
        })
        .collect()
}

/// Marc's question answered in Telegram, its answer written there: its
/// run, its conversation and the number of the answer's message.
async fn answered(api: &TestApi, telegram: &FakeTelegram, id: Uuid) -> (Uuid, Uuid, i64) {
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    talk(api, telegram, id, 10, MARC, "Quelles visites demain ?").await;
    let (run, conversation, _) = telegram_runs(api).await.remove(0);
    assert_eq!(answer(api).await, 1);
    (run, conversation, latest_number(telegram))
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_answer_asks_and_the_button_pressed_records_his() {
    let telegram = FakeTelegram::start().await;
    let api = TestApi::start_with_telegram(&SSO_DEPLOYMENT, &telegram.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_bot(&api, &telegram, (&paul, &marc), MARC).await;
    let (run, conversation, number) = answered(&api, &telegram, id).await;

    // Asked after the answer and where it is, its five answers below.
    let said = last_said(&telegram, MARC_TELEGRAM);
    assert!(said.html);
    assert!(
        said.text.ends_with(&format!(".</i>\n\n{QUESTION}")),
        "{}",
        said.text
    );
    assert_eq!(
        labels(&telegram, number),
        json!([["Non", "~5 min", "~15 min"], ["~30 min", "1 h ou plus"]])
    );
    assert_eq!(
        keyboard_of(&telegram, number)["inline_keyboard"][0][2]["callback_data"],
        format!("t:15:{run}")
    );
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);

    // Pressed: recorded as his, read back in the application, marked.
    let press = telegram.press(11, MARC, number, &format!("t:15:{run}"));
    deliver(&api, &telegram, id, &press).await;
    assert_eq!(last_brief(&telegram), "Réponse enregistrée, merci.");
    assert_eq!(feedback(&marc, conversation, run).await, 15);
    assert_eq!(
        labels(&telegram, number),
        json!([["Non", "~5 min", "✓ ~15 min"], ["~30 min", "1 h ou plus"]])
    );

    // Another pressed instead: his answer changed.
    let press = telegram.press(12, MARC, number, &format!("t:60:{run}"));
    deliver(&api, &telegram, id, &press).await;
    assert_eq!(feedback(&marc, conversation, run).await, 60);
    assert_eq!(
        labels(&telegram, number),
        json!([["Non", "~5 min", "~15 min"], ["~30 min", "✓ 1 h ou plus"]])
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn an_answer_given_in_the_application_is_marked() {
    let telegram = FakeTelegram::start().await;
    let api = TestApi::start_with_telegram(&SSO_DEPLOYMENT, &telegram.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_bot(&api, &telegram, (&paul, &marc), MARC).await;
    api.script(vec![ScriptedStep::text("Trois visites demain à Lyon.")]);
    talk(&api, &telegram, id, 10, MARC, "Quelles visites demain ?").await;
    let (run, _, _) = telegram_runs(&api).await.remove(0);

    // Answered in the application before its answer is written here.
    let given = (marc.put(&format!("/runs/{run}/time-saved"), json!({ "minutes": 5 }))).await;
    assert_eq!(given.status, StatusCode::OK, "{}", given.text());
    assert_eq!(answer(&api).await, 1);
    assert_eq!(
        labels(&telegram, latest_number(&telegram)),
        json!([["Non", "✓ ~5 min", "~15 min"], ["~30 min", "1 h ou plus"]])
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn neither_a_pause_nor_a_request_with_an_action_refused_asks() {
    let telegram = FakeTelegram::start().await;
    let api = TestApi::start_with_telegram(&SSO_DEPLOYMENT, &telegram.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let id = linked_bot(&api, &telegram, (&paul, &marc), MARC).await;
    let end = "Rien n’a été appliqué.";
    let (run, approval) = asked(&api, &telegram, (id, MARC), end).await;

    // The pause: its action's buttons only.
    assert_eq!(answer(&api).await, 1);
    let number = latest_number(&telegram);
    assert!(!last_said(&telegram, MARC_TELEGRAM).text.contains(QUESTION));
    assert_eq!(labels(&telegram, number), json!([["Valider", "Refuser"]]));

    // Refused, then come to its end: nothing asked.
    let press = telegram.press(11, MARC, number, &format!("r:{approval}"));
    deliver(&api, &telegram, id, &press).await;
    assert_eq!(answer(&api).await, 1);
    let ended = last_said(&telegram, MARC_TELEGRAM);
    assert!(ended.text.starts_with(end), "{}", ended.text);
    assert!(!ended.text.contains(QUESTION), "{}", ended.text);
    assert_eq!(ended.keyboard, None);
    let (_, conversation, status) = telegram_runs(&api).await.remove(0);
    assert_eq!(status, "completed");
    let run = Uuid::parse_str(&run).unwrap();
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_his_own_press_of_a_button_shown_records_his_answer() {
    let telegram = FakeTelegram::start().await;
    let api = TestApi::start_with_telegram(&SSO_DEPLOYMENT, &telegram.url).await;
    let (paul, marc) = (api.sign_in(user::PAUL).await, api.sign_in(user::MARC).await);
    let lea = api.sign_in(user::LEA).await;
    let id = linked_bot(&api, &telegram, (&paul, &marc), MARC).await;
    let (run, conversation, number) = answered(&api, &telegram, id).await;

    // A button no message shows: no longer valid, nothing recorded.
    let other = Uuid::new_v4();
    let claimed = telegram.press(11, MARC, number, &format!("t:30:{other}"));
    deliver(&api, &telegram, id, &claimed).await;
    assert_eq!(last_brief(&telegram), "Ce bouton n’est plus valable.");
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);

    // Pressed by someone else under his message: not their chat, ignored.
    let answers = telegram.answers().len();
    let theirs = telegram.press(12, LEA, number, &format!("t:30:{run}"));
    deliver(&api, &telegram, id, &theirs).await;
    assert_eq!(telegram.answers().len(), answers);
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);

    // His temporary password still to replace: told so, nothing recorded.
    let temporary = "update users set must_change_password = $2 where id = $1";
    owned(temporary, user::MARC, true).await;
    let early = telegram.press(30, MARC, number, &format!("t:30:{run}"));
    deliver(&api, &telegram, id, &early).await;
    owned(temporary, user::MARC, false).await;
    assert_eq!(last_brief(&telegram), "Rien n’a été enregistré.");
    let said = last_said(&telegram, MARC_TELEGRAM).text;
    assert!(said.contains("mot de passe provisoire"), "{said}");
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);

    // His Telegram account no longer linked: told so, nothing recorded.
    let removed = marc.delete(&format!("/account/gateways/{id}")).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
    let unlinked = telegram.press(13, MARC, number, &format!("t:30:{run}"));
    deliver(&api, &telegram, id, &unlinked).await;
    assert_eq!(last_brief(&telegram), "Rien n’a été enregistré.");
    let said = last_said(&telegram, MARC_TELEGRAM);
    assert_eq!(said.reply_to, Some(number));
    assert!(
        said.text.contains("reliez d’abord votre compte Telegram"),
        "{}",
        said.text
    );
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);

    // Linked to Léa's account now: his request is not hers to answer.
    link_to(&api, &telegram, (id, 20), &lea, MARC).await;
    let hers = telegram.press(22, MARC, number, &format!("t:30:{run}"));
    deliver(&api, &telegram, id, &hers).await;
    assert_eq!(last_brief(&telegram), "Rien n’a été enregistré.");
    assert_eq!(
        last_said(&telegram, MARC_TELEGRAM).text,
        "Cette demande n’attend pas de réponse de votre compte : rien n’a été enregistré."
    );
    assert_eq!(feedback(&marc, conversation, run).await, Value::Null);
    // Its buttons as they were: nothing marked.
    assert_eq!(
        labels(&telegram, number),
        json!([["Non", "~5 min", "~15 min"], ["~30 min", "1 h ou plus"]])
    );
}
