//! A conversation's summary whose text the retention erased with the older
//! messages it reflected (ADR-256): it keeps its place, the messages it
//! covered are no longer reread, and the next turns start from the
//! messages after it. Grown again, the conversation's next pass writes a
//! text afresh from those, never folding into the one erased; what its
//! owner reads says which messages each reflects. An export leaves an
//! erased text out.

use crate::support;

use chrono::{DateTime, Utc};
use mimorya_agent::testing::ScriptedStep;
use mimorya_api::plugins::retention::apply_retention;
use mimorya_core::demo::{tenant, user};
use mimorya_db::repositories::retention::PurgedMessages;
use serde_json::Value;
use support::TestApi;
use support::old_messages::stored_summary;
use support::retention::owner;
use support::summaries::{SUMMARY, conversation, exchanges, given, turn};
use uuid::Uuid;

fn answer(n: usize) -> ScriptedStep {
    ScriptedStep::text(format!("Réponse {n}"))
}

/// The messages `texts` of `conversation`, the first its summary reflects
/// and the conversation itself, written `months` earlier than they were.
async fn written_earlier(conversation: Uuid, texts: &[&str], months: i32) {
    let owner = owner().await;
    sqlx::query(
        "update messages set created_at = created_at - make_interval(months => $3) \
         where conversation_id = $1 and content = any($2)",
    )
    .bind(conversation)
    .bind(texts)
    .bind(months)
    .execute(&owner)
    .await
    .unwrap();
    for statement in [
        "update conversation_summaries \
         set reflects_since = reflects_since - make_interval(months => $2) \
         where conversation_id = $1",
        "update conversations set created_at = created_at - make_interval(months => $2) \
         where id = $1",
    ] {
        sqlx::query(statement)
            .bind(conversation)
            .bind(months)
            .execute(&owner)
            .await
            .unwrap();
    }
    owner.close().await;
}

/// When the message `text` of `conversation` was written.
async fn written_at(conversation: Uuid, text: &str) -> DateTime<Utc> {
    let owner = owner().await;
    let at = sqlx::query_scalar(
        "select created_at from messages where conversation_id = $1 and content = $2",
    )
    .bind(conversation)
    .bind(text)
    .fetch_one(&owner)
    .await
    .unwrap();
    owner.close().await;
    at
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_summary_erased_by_the_retention_is_written_afresh_from_after_it() {
    let api = TestApi::start().await;
    let db = &api.app.services.db;
    let marc = api.sign_in(user::MARC).await;
    let c = conversation(&marc).await;
    exchanges(c, 1, 8).await;
    let summary = ScriptedStep::text(SUMMARY);
    turn(&api, &marc, c, "Question 9", vec![answer(9), summary]).await;
    let (_, through, folded, _) = stored_summary(c).await.unwrap();
    assert_eq!(folded, 12);

    // Its first two exchanges, which its summary reflects, are 26 months old.
    let old = ["Question 1", "Réponse 1", "Question 2", "Réponse 2"];
    written_earlier(c, &old, 26).await;
    let retained = apply_retention(db, None).await.unwrap().unwrap();
    assert_eq!(
        retained.messages,
        [PurgedMessages {
            tenant_id: tenant::ID,
            conversations: 1,
            messages: 4,
            runs: 0,
            missions: 0,
        }]
    );

    // Its text erased, its place kept; its owner told of both.
    assert_eq!(stored_summary(c).await, Some((None, through, 0, None)));
    let shown = marc.get(&format!("/conversations/{c}")).await.json();
    let held = &shown["historySummary"];
    assert_eq!(held["summary"], Value::Null);
    assert_eq!(held["foldedMessages"], 0);
    // Question 3 to Réponse 6.
    assert_eq!(held["notReflected"], 8);
    assert!(shown["messagesPurgedBefore"].is_string(), "{shown}");
    let export = marc.get("/account/export").await.json();
    let exported = export["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|held| held["id"] == c.to_string())
        .unwrap();
    assert_eq!(exported["summary"], Value::Null);

    // The next turn starts from the messages after it alone.
    turn(&api, &marc, c, "Question 10", vec![answer(10)]).await;
    let history = given(&api);
    assert_eq!(history.len(), 7, "{history:?}");
    assert_eq!(history[0], "Question 7");
    assert!(history[6].contains("Question 10"));
    assert!(
        !history
            .join("\n")
            .contains("Résumé, établi par la plateforme")
    );

    // Grown again: written afresh from the message after it, never folded
    // into the text erased.
    exchanges(c, 11, 5).await;
    let afresh = ScriptedStep::text("Semaine 43 préparée ; INT-2050 en cours.");
    turn(&api, &marc, c, "Question 16", vec![answer(16), afresh]).await;
    let reread = given(&api).join("\n");
    assert!(!reread.contains("resume_precedent"), "{reread}");
    assert!(reread.contains(">\nQuestion 7\n"), "{reread}");
    assert!(!reread.contains("Question 6"), "{reread}");
    let (text, _, folded, since) = stored_summary(c).await.unwrap();
    assert!(text.unwrap().starts_with("Semaine 43 préparée"));
    // Question 7 to Réponse 13, reflected since the first of them.
    assert_eq!(folded, 14);
    assert_eq!(since, Some(written_at(c, "Question 7").await));
    let shown = marc.get(&format!("/conversations/{c}")).await.json();
    let held = &shown["historySummary"];
    assert_eq!(held["foldedMessages"], 14);
    assert_eq!(held["notReflected"], 8);
}
