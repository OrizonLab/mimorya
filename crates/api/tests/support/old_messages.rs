//! The message retention tests' data (ADR-256), written as an operator
//! writes it: conversations still active holding messages, requests and
//! missions from any time, a summary reflecting messages from any time,
//! and what is left of them read back.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::retention::owner;

/// A conversation of `person` in the company `tenant_id`, titled `title`,
/// begun thirty months ago and active now.
pub async fn active_conversation(tenant_id: Uuid, person: Uuid, title: &str) -> Uuid {
    let owner = owner().await;
    let id = sqlx::query_scalar(
        "insert into conversations (tenant_id, owner_user_id, title, created_at, updated_at) \
         values ($1, $2, $3, now() - interval '30 months', now()) returning id",
    )
    .bind(tenant_id)
    .bind(person)
    .bind(title)
    .fetch_one(&owner)
    .await
    .unwrap();
    owner.close().await;
    id
}

/// A message `content` of the conversation `conversation_id`, written
/// `months` ago; its id.
pub async fn message(conversation_id: Uuid, content: &str, months: i32) -> Uuid {
    let owner = owner().await;
    let id = sqlx::query_scalar(
        "insert into messages (tenant_id, conversation_id, role, content, created_at) \
         select tenant_id, id, 'user', $2, \
                now() - make_interval(months => $3) + (clock_timestamp() - now()) \
           from conversations where id = $1 returning id",
    )
    .bind(conversation_id)
    .bind(content)
    .bind(months)
    .fetch_one(&owner)
    .await
    .unwrap();
    owner.close().await;
    id
}

/// The message `message_id` written by the run `run_id`.
pub async fn written_by(message_id: Uuid, run_id: Uuid) {
    let owner = owner().await;
    sqlx::query("update messages set run_id = $2 where id = $1")
        .bind(message_id)
        .bind(run_id)
        .execute(&owner)
        .await
        .unwrap();
    owner.close().await;
}

/// The run `run_id` and its sub-agents' runs begun, and ended unless still
/// living, `months` ago.
pub async fn aged_run(run_id: Uuid, months: i32) {
    let owner = owner().await;
    sqlx::query(
        "update agent_runs set created_at = now() - make_interval(months => $2), \
         updated_at = now() - make_interval(months => $2), \
         finished_at = case when status in ('completed', 'failed', 'cancelled') \
           then now() - make_interval(months => $2) end \
         where id = $1 or parent_run_id = $1",
    )
    .bind(run_id)
    .bind(months)
    .execute(&owner)
    .await
    .unwrap();
    owner.close().await;
}

/// A mission of `person` held in the conversation `conversation_id`, in
/// `status`, ended `months` ago.
pub async fn mission(conversation_id: Uuid, person: Uuid, status: &str, months: i32) -> Uuid {
    let owner = owner().await;
    let id = sqlx::query_scalar(
        "insert into missions (tenant_id, owner_user_id, title, description, status, \
         conversation_id, limits, created_at, updated_at, finished_at) \
         select tenant_id, $2, 'Mission de la rétention', 'Préparer la semaine', $3, id, '{}', \
                now() - make_interval(months => $4), now() - make_interval(months => $4), \
                now() - make_interval(months => $4) \
           from conversations where id = $1 returning id",
    )
    .bind(conversation_id)
    .bind(person)
    .bind(status)
    .bind(months)
    .fetch_one(&owner)
    .await
    .unwrap();
    owner.close().await;
    id
}

/// The summary of the conversation `conversation_id` up to `through`, its
/// text reflecting `folded` messages from `months` ago.
pub async fn summary(conversation_id: Uuid, through: Uuid, folded: i32, months: i32) {
    let owner = owner().await;
    sqlx::query(
        "insert into conversation_summaries (conversation_id, tenant_id, content, \
         through_message_id, folded_messages, reflects_since) \
         select id, tenant_id, 'Résumé de la rétention', $2, $3, \
                now() - make_interval(months => $4) \
           from conversations where id = $1",
    )
    .bind(conversation_id)
    .bind(through)
    .bind(folded)
    .bind(months)
    .execute(&owner)
    .await
    .unwrap();
    owner.close().await;
}

/// The summary of the conversation `conversation_id` as stored: its text,
/// the message it stops at, the messages it reflects and since when.
pub async fn stored_summary(
    conversation_id: Uuid,
) -> Option<(Option<String>, Uuid, i32, Option<DateTime<Utc>>)> {
    let owner = owner().await;
    let row = sqlx::query_as(
        "select content, through_message_id, folded_messages, reflects_since \
         from conversation_summaries where conversation_id = $1",
    )
    .bind(conversation_id)
    .fetch_optional(&owner)
    .await
    .unwrap();
    owner.close().await;
    row
}

/// What is left of the conversation `conversation_id`: its messages'
/// contents in their order, its missions, its last activity and up to when
/// its messages were deleted.
pub async fn left_of(
    conversation_id: Uuid,
) -> (Vec<String>, i64, DateTime<Utc>, Option<DateTime<Utc>>) {
    let owner = owner().await;
    let messages = sqlx::query_scalar(
        "select content from messages where conversation_id = $1 order by created_at, id",
    )
    .bind(conversation_id)
    .fetch_all(&owner)
    .await
    .unwrap();
    let missions = sqlx::query_scalar("select count(*) from missions where conversation_id = $1")
        .bind(conversation_id)
        .fetch_one(&owner)
        .await
        .unwrap();
    let (updated_at, purged_before) = sqlx::query_as(
        "select updated_at, messages_purged_before from conversations where id = $1",
    )
    .bind(conversation_id)
    .fetch_one(&owner)
    .await
    .unwrap();
    owner.close().await;
    (messages, missions, updated_at, purged_before)
}

/// `months` before now, as the database counts them: a company's horizon.
pub async fn horizon(months: i32) -> DateTime<Utc> {
    let owner = owner().await;
    let at = sqlx::query_scalar("select now() - make_interval(months => $1)")
        .bind(months)
        .fetch_one(&owner)
        .await
        .unwrap();
    owner.close().await;
    at
}
