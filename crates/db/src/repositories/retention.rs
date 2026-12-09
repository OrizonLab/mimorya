//! Retention applied across the companies (DATA_MODEL §5, ADR-185), by
//! `system_*` functions whose horizons the database fixes: the sessions
//! ended thirty days ago; and past each company's own durations (ADR-195,
//! the platform's without its choice: a year, thirty days, twenty-four
//! months) the episodes and the memories past their own term, the personal
//! memories of an account disabled, the conversations idle, whole
//! (ADR-186), and what the conversations still active hold from before
//! (ADR-256); the consumption past the platform's five years, which no
//! company sets (ADR-197); and the request outcomes past twenty-five months
//! (ADR-245); and the files joined to no message a day after (ADR-262).
//! What each company lost is counted, never read.
//! The oldest places of each audit chain, five years old too, go by the
//! process that holds the chain's key (`audit_chain.rs`, ADR-198).

use sqlx::PgPool;
use uuid::Uuid;

/// The memories a company lost to a pass, by reason.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PurgedMemories {
    pub tenant_id: Uuid,
    /// Episodes past their company's duration, or memories past their own
    /// term.
    pub aged: i32,
    /// Personal memories of an account disabled past its company's
    /// duration.
    pub departed: i32,
}

/// The conversations a company lost to a pass, idle past its duration, and
/// the messages they held.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PurgedConversations {
    pub tenant_id: Uuid,
    pub conversations: i32,
    pub messages: i32,
}

/// What the conversations still active of a company lost to a statement
/// from before its duration (ADR-256): how many conversations, and the
/// messages, requests and missions they lost.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PurgedMessages {
    pub tenant_id: Uuid,
    pub conversations: i32,
    pub messages: i32,
    /// Requests ended before then, their sub-agents' runs with them.
    pub runs: i32,
    pub missions: i32,
}

/// The consumption records a company lost to a statement, older than five
/// years.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PurgedUsage {
    pub tenant_id: Uuid,
    pub records: i32,
}

/// The oldest places of its audit chain a company lost to a statement,
/// five years old, and the last of them (ADR-198).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgedAudit {
    pub tenant_id: Uuid,
    pub entries: i32,
    pub through_seq: i64,
}

/// Deletes the sessions ended thirty days ago; how many.
pub async fn purge_ended_sessions(pool: &PgPool) -> sqlx::Result<i32> {
    sqlx::query_scalar("select system_purge_ended_sessions()")
        .fetch_one(pool)
        .await
}

/// Deletes the files joined and never sent, twenty-four hours after
/// (ADR-262); how many.
pub async fn purge_unsent_attachments(pool: &PgPool) -> sqlx::Result<i32> {
    sqlx::query_scalar("select system_purge_unsent_attachments()")
        .fetch_one(pool)
        .await
}

/// Deletes the memories past their retention; what each company lost.
pub async fn purge_retained_memories(pool: &PgPool) -> sqlx::Result<Vec<PurgedMemories>> {
    sqlx::query_as("select tenant_id, aged, departed from system_purge_retained_memories()")
        .fetch_all(pool)
        .await
}

/// Deletes the conversations idle past their company's duration, with all
/// they hold, the oldest first, `batch` at most (the database keeps it from 1 to
/// 500); what each company lost.
pub async fn purge_idle_conversations(
    pool: &PgPool,
    batch: i32,
) -> sqlx::Result<Vec<PurgedConversations>> {
    sqlx::query_as(
        "select tenant_id, conversations, messages from system_purge_idle_conversations($1)",
    )
    .bind(batch)
    .fetch_all(pool)
    .await
}

/// Deletes what the conversations still active hold from before their
/// company's duration, the least recently active first, `batch`
/// conversations at most (the database keeps it from 1 to 500), and erases
/// the text of their summary that reflects it; what each company lost.
pub async fn purge_old_messages(pool: &PgPool, batch: i32) -> sqlx::Result<Vec<PurgedMessages>> {
    sqlx::query_as(
        "select tenant_id, conversations, messages, runs, missions \
         from system_purge_old_messages($1)",
    )
    .bind(batch)
    .fetch_all(pool)
    .await
}

/// The request outcomes a company lost to a statement, older than
/// twenty-five months (ADR-245).
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct PurgedOutcomes {
    pub tenant_id: Uuid,
    pub outcomes: i32,
}

/// Deletes the request outcomes older than twenty-five months, the oldest
/// of all the companies first, `batch` at most (the database keeps it from
/// 1 to 5000); what each company lost.
pub async fn purge_old_outcomes(pool: &PgPool, batch: i32) -> sqlx::Result<Vec<PurgedOutcomes>> {
    sqlx::query_as("select tenant_id, outcomes from system_purge_old_outcomes($1)")
        .bind(batch)
        .fetch_all(pool)
        .await
}

/// Deletes the consumption records older than five years, the oldest of
/// all the companies first, `batch` at most (the database keeps it from 1
/// to 5000); what each company lost.
pub async fn purge_old_usage(pool: &PgPool, batch: i32) -> sqlx::Result<Vec<PurgedUsage>> {
    sqlx::query_as("select tenant_id, records from system_purge_old_usage($1)")
        .bind(batch)
        .fetch_all(pool)
        .await
}
