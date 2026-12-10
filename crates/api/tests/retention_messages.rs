//! Retention applied message by message to the conversations still active
//! (ADR-256). A pass deletes what they hold from before their company's
//! duration: their messages, their requests ended before then with what
//! they leave, their missions ended before then; a summary whose text
//! reflects a message gone keeps its place, its text erased, and one
//! stopping at a message gone goes with it. The conversation's last
//! activity stays; its owner is told up to when. A conversation with a run
//! still awaiting a validation is left until it ends; a recent one has
//! nothing taken; an idle one goes whole, by the other purge. Each company
//! finds it in its own audit log, counted, never read, and its sealed chain
//! holds. Each company's own duration applies, a shortening once its week
//! has passed. They go a batch at a time, the least recently active first.

use crate::support;

use mimorya_api::plugins::retention::{Retained, apply_retention};
use mimorya_api::services::audit_chain::SealedHeads;
use mimorya_api::services::provisioning::CreatedCompany;
use mimorya_core::demo::{tenant, user};
use mimorya_core::retention::RetentionKind;
use mimorya_db::Database;
use mimorya_db::repositories::retention::{PurgedMessages, purge_old_messages};
use mimorya_db::repositories::retention_durations::set_retention_duration;
use serde_json::json;
use support::audit_chain::{chain, intact, seal, verify};
use support::idle_conversations::{audited_run, conversation, left_of_run, named_run, run};
use support::old_messages::{
    active_conversation, aged_run, horizon, left_of, message, mission, stored_summary, summary,
    written_by,
};
use support::queue::API;
use support::retention::{owner, purged_entries, retention_changed_days_ago};
use support::{TestApi, companies};
use uuid::Uuid;

const PURGED: &str = "conversation.messages_purged";

fn lost(tenant_id: Uuid, counts: [i32; 4]) -> PurgedMessages {
    let [conversations, messages, runs, missions] = counts;
    PurgedMessages {
        tenant_id,
        conversations,
        messages,
        runs,
        missions,
    }
}

/// What the company `tenant_id` lost of its active conversations.
fn lost_by(retained: &Retained, tenant_id: Uuid) -> Option<PurgedMessages> {
    (retained.messages.iter())
        .find(|lost| lost.tenant_id == tenant_id)
        .cloned()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn what_active_conversations_hold_from_before_goes_each_company_told() {
    let api = TestApi::start_with(API).await;
    let db = &api.app.services.db;
    let neo = tenant::ID;

    // Active, holding messages, a request (which wrote one of them) and a
    // mission from 26 months ago, and a summary reflecting them up to a
    // recent message.
    let active = active_conversation(neo, user::MARC, "rétention messages active").await;
    message(active, "question ancienne", 26).await;
    let old_answer = message(active, "réponse ancienne", 26).await;
    message(active, "question récente", 1).await;
    let through = message(active, "réponse récente", 1).await;
    message(active, "question du jour", 0).await;
    summary(active, through, 4, 26).await;
    let old_run = run(neo, active, user::MARC, "completed").await;
    aged_run(old_run, 26).await;
    written_by(old_answer, old_run).await;
    let recent_run = run(neo, active, user::MARC, "completed").await;
    aged_run(recent_run, 1).await;
    mission(active, user::MARC, "done", 26).await;
    let (_, _, active_since, _) = left_of(active).await;

    // A summary stopping at a message that goes: gone with it.
    let cascaded = active_conversation(neo, user::MARC, "rétention messages résumé").await;
    let old_through = message(cascaded, "message ancien", 25).await;
    message(cascaded, "message récent", 0).await;
    summary(cascaded, old_through, 1, 25).await;

    // A run still awaiting a validation: left whole until it ends.
    let living = active_conversation(neo, user::MARC, "rétention messages en attente").await;
    message(living, "message ancien", 26).await;
    let living_run = run(neo, living, user::MARC, "awaiting_approval").await;

    // Recent only: nothing taken (a conversation holds one mission at
    // most). Idle: the other purge's, whole.
    let recent = active_conversation(neo, user::MARC, "rétention messages récente").await;
    message(recent, "message de 23 mois", 23).await;
    mission(recent, user::MARC, "done", 1).await;
    conversation(neo, user::MARC, "rétention messages inactive", 25).await;

    let acme = companies::create(&api, "acme-messages", "admin@acme-messages.example").await;
    let acme_active =
        active_conversation(acme.tenant_id, acme.admin_id, "rétention messages Acme").await;
    message(acme_active, "message ancien", 30).await;
    message(acme_active, "message récent", 0).await;

    // The old request named in the company's audit log, and the chain sealed.
    let entry = audited_run(db, neo, old_run).await;
    let heads = SealedHeads::default();
    seal(db, &heads, neo).await.unwrap();
    let sealed = chain(db, neo).await.len() as i64;

    let before = horizon(24).await;
    let retained = apply_retention(db, None).await.unwrap().unwrap();
    let after = horizon(24).await;
    assert_eq!(lost_by(&retained, neo), Some(lost(neo, [2, 3, 1, 1])));
    let acme_lost = lost(acme.tenant_id, [1, 1, 0, 0]);
    assert_eq!(lost_by(&retained, acme.tenant_id), Some(acme_lost));
    // The idle one went whole, by the other purge, and only there.
    let idle: Vec<_> = retained.conversations.iter().map(|l| l.tenant_id).collect();
    assert_eq!(idle, [neo]);

    // What is from before goes; the rest stays, its last activity unmoved,
    // its owner told up to when.
    let (messages, missions, updated_at, purged_before) = left_of(active).await;
    assert_eq!(
        messages,
        ["question récente", "réponse récente", "question du jour"]
    );
    assert_eq!(missions, 0);
    assert_eq!(updated_at, active_since);
    let purged_before = purged_before.expect("told up to when");
    assert!(before <= purged_before && purged_before <= after);
    assert_eq!(left_of_run(old_run).await, 0);
    assert_eq!(left_of_run(recent_run).await, 5);
    // Its summary keeps its place, its text erased.
    assert_eq!(stored_summary(active).await, Some((None, through, 0, None)));
    // One stopping at a message gone goes with it.
    assert_eq!(left_of(cascaded).await.0, ["message récent"]);
    assert_eq!(stored_summary(cascaded).await, None);

    // Left whole: the one a run lives in, and the recent one.
    let (messages, _, _, purged_before) = left_of(living).await;
    assert_eq!(
        (messages, purged_before),
        (vec!["message ancien".to_owned()], None)
    );
    assert_eq!(left_of_run(living_run).await, 5);
    let (messages, missions, _, purged_before) = left_of(recent).await;
    assert_eq!(
        (messages, missions, purged_before),
        (vec!["message de 23 mois".to_owned()], 1, None)
    );
    assert_eq!(left_of(acme_active).await.0, ["message récent"]);

    // The entry still names the request that was; the sealed chain holds,
    // and takes in the platform's entry.
    assert_eq!(named_run(entry).await, Some(old_run));
    intact(&verify(db, neo).await, sealed);
    seal(db, &heads, neo).await.unwrap();
    intact(&verify(db, neo).await, chain(db, neo).await.len() as i64);

    // Each company told in its own log, of its counts alone.
    let counts = |c: i32, m: i32, r: i32, n: i32| json!({ "conversations": c, "messages": m, "runs": r, "missions": n });
    assert_eq!(purged_entries(neo, PURGED).await, [counts(2, 3, 1, 1)]);
    assert_eq!(
        purged_entries(acme.tenant_id, PURGED).await,
        [counts(1, 1, 0, 0)]
    );

    // Nothing more to take: nothing more told.
    let again = apply_retention(db, None).await.unwrap().unwrap();
    assert!(again.messages.is_empty(), "{again:?}");
    assert_eq!(purged_entries(neo, PURGED).await.len(), 1);

    // Its run ended, the one left is taken at the next pass.
    let owner = owner().await;
    sqlx::query("update agent_runs set status = 'completed', finished_at = now() where id = $1")
        .bind(living_run)
        .execute(&owner)
        .await
        .unwrap();
    owner.close().await;
    let later = apply_retention(db, None).await.unwrap().unwrap();
    assert_eq!(later.messages, [lost(neo, [1, 1, 0, 0])]);
    assert!(left_of(living).await.0.is_empty());
    assert_eq!(left_of_run(living_run).await, 5);
}

/// The company's conversations kept `months`, as its administrator sets it.
async fn keep(db: &Database, company: &CreatedCompany, months: i32) {
    let mut tx = db.begin(company.tenant_id).await.unwrap();
    let kind = RetentionKind::Conversations.key();
    set_retention_duration(&mut tx, company.tenant_id, kind, months, company.admin_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn each_company_s_own_duration_applies_a_shortening_once_its_week_has_passed() {
    let api = TestApi::start_with(API).await;
    let db = &api.app.services.db;
    let long = companies::create(&api, "longue-messages", "admin@longue-messages.example").await;
    let short = companies::create(&api, "courte-messages", "admin@courte-messages.example").await;
    let mut held = Vec::new();
    for company in [&long, &short] {
        let c =
            active_conversation(company.tenant_id, company.admin_id, "durée des messages").await;
        message(c, "message de 30 mois", 30).await;
        message(c, "message de 8 mois", 8).await;
        message(c, "message du jour", 0).await;
        held.push(c);
    }
    let all = ["message de 30 mois", "message de 8 mois", "message du jour"];

    // Kept 60 months by one, at once; 24 by the other, the platform's.
    keep(db, &long, 60).await;
    let retained = apply_retention(db, None).await.unwrap().unwrap();
    assert_eq!(lost_by(&retained, long.tenant_id), None);
    assert_eq!(
        lost_by(&retained, short.tenant_id),
        Some(lost(short.tenant_id, [1, 1, 0, 0]))
    );
    assert_eq!(left_of(held[0]).await.0, all);
    assert_eq!(left_of(held[1]).await.0, &all[1..]);

    // Shortened to 6 months: the longer still applies for a week.
    keep(db, &short, 6).await;
    let retained = apply_retention(db, None).await.unwrap().unwrap();
    assert_eq!(lost_by(&retained, short.tenant_id), None);
    assert_eq!(left_of(held[1]).await.0, &all[1..]);

    // Its week passed, the shorter, to that company's alone.
    retention_changed_days_ago(short.tenant_id, "conversations", 8).await;
    let retained = apply_retention(db, None).await.unwrap().unwrap();
    assert_eq!(
        lost_by(&retained, short.tenant_id),
        Some(lost(short.tenant_id, [1, 1, 0, 0]))
    );
    assert_eq!(lost_by(&retained, long.tenant_id), None);
    assert_eq!(left_of(held[1]).await.0, ["message du jour"]);
    assert_eq!(left_of(held[0]).await.0, all);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn active_conversations_go_a_batch_at_a_time_the_least_recently_active_first() {
    let api = TestApi::start_with(API).await;
    let db = &api.app.services.db;
    let company = companies::create(&api, "lots-messages", "admin@lots-messages.example").await;
    let mut held = Vec::new();
    for rank in 1..=3 {
        let title = format!("rétention messages lot {rank}");
        let c = active_conversation(company.tenant_id, company.admin_id, &title).await;
        message(c, "message ancien", 30).await;
        message(c, "message récent", 0).await;
        held.push(c);
    }
    let one = vec![lost(company.tenant_id, [1, 1, 0, 0])];

    // A batch is one conversation at least: the least recently active.
    assert_eq!(purge_old_messages(db.pool(), 0).await.unwrap(), one);
    assert_eq!(left_of(held[0]).await.0, ["message récent"]);
    assert_eq!(left_of(held[1]).await.0.len(), 2);
    assert_eq!(purge_old_messages(db.pool(), 1).await.unwrap(), one);
    assert_eq!(left_of(held[1]).await.0, ["message récent"]);
    // The database bounds a larger one; what is left comes back short.
    assert_eq!(purge_old_messages(db.pool(), 600).await.unwrap(), one);
    assert_eq!(left_of(held[2]).await.0, ["message récent"]);
    assert!(purge_old_messages(db.pool(), 10).await.unwrap().is_empty());
    // Each statement its own entry.
    assert_eq!(purged_entries(company.tenant_id, PURGED).await.len(), 3);
}
