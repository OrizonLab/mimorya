//! The answers in Slack, in Telegram (ADR-135) or in Teams (ADR-140), to
//! the runs a person started there (ADR-127): each end or pause of such a
//! run (its `run_finished` event) is answered once, where its conversation
//! is held, by the periodic pass, within a while of it. What became of each
//! is kept, never what was written: that is in the conversation. In Teams,
//! the activity of the question whether the request saved time asked under
//! an answer is kept with it, so that only a button of that question's card
//! records an answer to its request (ADR-251).

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// An end or pause of a run, in some company, to answer where it started.
#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct UnrepliedEvent {
    pub tenant_id: Uuid,
    pub event_id: i64,
}

/// Every company's ends and pauses since `since`, in threads active since
/// `active_since`, still to answer at `now` (a thread's in order), oldest
/// first, at most `limit`, through a narrowly scoped database function:
/// each is then answered in its own company.
pub async fn unreplied_gateway_events(
    pool: &PgPool,
    active_since: DateTime<Utc>,
    since: DateTime<Utc>,
    now: DateTime<Utc>,
    limit: i32,
) -> sqlx::Result<Vec<UnrepliedEvent>> {
    sqlx::query_as(
        "select tenant_id, event_id from system_unreplied_gateway_events($1, $2, $3, $4)",
    )
    .bind(active_since)
    .bind(since)
    .bind(now)
    .bind(limit)
    .fetch_all(pool)
    .await
}

/// What answering an end or pause needs.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReplyTarget {
    pub event_id: i64,
    pub run_id: Uuid,
    /// How the run ended, or `awaiting_approval`.
    pub status: String,
    pub conversation_id: Uuid,
    pub thread_id: Uuid,
    pub gateway_id: Uuid,
    /// The gateway's service: `slack`, `telegram` or `teams`.
    pub kind: String,
    pub channel_id: String,
    pub thread_ts: String,
    /// The Teams service the conversation's latest message came from
    /// (Teams only).
    pub service_url: Option<String>,
    pub gateway_enabled: bool,
    /// The gateway's bot user (Slack), bot (Telegram) or application
    /// (Teams), and its workspace or directory: a Teams bot answers as its
    /// application, of its directory.
    pub bot_user_id: String,
    pub workspace_id: String,
    /// Whether who wrote is still the person's identity there.
    pub still_linked: bool,
    /// The run's latest message in the conversation, written by then.
    pub answer: Option<String>,
    /// Whether the run is a request of the conversation's person that came
    /// to its end without an action refused: one the question « Cette
    /// réponse vous a-t-elle fait gagner du temps ? » is asked of (ADR-245,
    /// ADR-251).
    pub answerable: bool,
    /// The person's answer to it, if they gave one (in the application).
    pub feedback_minutes: Option<i32>,
    /// The attempts made so far.
    pub attempts: i32,
}

/// The end or pause `event_id`, if it is one of a run started from a
/// gateway, in a conversation held in a thread.
pub async fn gateway_reply_target(
    conn: &mut PgConnection,
    event_id: i64,
) -> sqlx::Result<Option<ReplyTarget>> {
    sqlx::query_as(
        "select e.id as event_id, e.run_id, coalesce(e.data->>'status', '') as status, \
         t.conversation_id, t.id as thread_id, t.gateway_id, t.kind, t.channel_id, t.thread_ts, \
         t.service_url, \
         g.enabled as gateway_enabled, g.bot_user_id, g.workspace_id, \
         exists (select 1 from gateway_identities i where i.gateway_id = t.gateway_id \
           and i.user_id = t.user_id and i.external_id = t.external_id) as still_linked, \
         (select m.content from messages m where m.conversation_id = t.conversation_id \
           and m.run_id = e.run_id and m.role = 'assistant' and m.created_at <= e.created_at \
           order by m.created_at desc limit 1) as answer, \
         o.run_id is not null as answerable, o.feedback_minutes, \
         coalesce(rep.attempts, 0) as attempts \
         from run_events e \
         join agent_runs r on r.id = e.run_id \
         join gateway_threads t on t.conversation_id = r.conversation_id \
         join gateways g on g.id = t.gateway_id \
         left join gateway_replies rep on rep.event_id = e.id \
         left join request_outcomes o on o.run_id = e.run_id and o.user_id = t.user_id \
           and o.outcome = 'completed' and o.actions_refused = 0 \
         where e.id = $1 and e.type = 'run_finished' and r.channel = t.kind",
    )
    .bind(event_id)
    .fetch_optional(conn)
    .await
}

/// What became of an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplyRecord {
    /// `sent`, `refused`, `failed` or `skipped`: never tried again.
    Done(&'static str),
    /// To try again from then.
    Retry(DateTime<Utc>),
}

/// Records what became of the answer to `event_id`, one attempt more; its
/// thread is active now.
pub async fn record_gateway_reply(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    event_id: i64,
    thread_id: Uuid,
    record: ReplyRecord,
) -> sqlx::Result<()> {
    let (outcome, retry_after) = match record {
        ReplyRecord::Done(outcome) => (Some(outcome), None),
        ReplyRecord::Retry(at) => (None, Some(at)),
    };
    sqlx::query(
        "insert into gateway_replies (event_id, tenant_id, thread_id, outcome, retry_after) \
         values ($1, $2, $3, $4, $5) on conflict (event_id) do update \
         set outcome = excluded.outcome, retry_after = excluded.retry_after, \
         attempts = gateway_replies.attempts + 1, updated_at = now()",
    )
    .bind(event_id)
    .bind(tenant_id)
    .bind(thread_id)
    .bind(outcome)
    .bind(retry_after)
    .execute(&mut *conn)
    .await?;
    sqlx::query("update gateway_threads set active_at = now() where id = $1")
        .bind(thread_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// Keeps that the question whether the request saved time asked under the
/// answer `event_id` is the Teams bot's activity `activity_id` (ADR-251).
pub async fn record_time_saved_question(
    conn: &mut PgConnection,
    event_id: i64,
    activity_id: &str,
) -> sqlx::Result<()> {
    sqlx::query("update gateway_replies set question_activity_id = $2 where event_id = $1")
        .bind(event_id)
        .bind(activity_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// The request whose question is the activity `activity_id` of the Teams
/// bot `gateway_id` in its conversation `chat`, if it is one (ADR-251).
pub async fn time_saved_question_run(
    conn: &mut PgConnection,
    gateway_id: Uuid,
    chat: &str,
    activity_id: &str,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "select e.run_id from gateway_replies rep \
         join gateway_threads t on t.id = rep.thread_id \
         join run_events e on e.id = rep.event_id \
         where t.gateway_id = $1 and t.channel_id = $2 and rep.question_activity_id = $3 \
         limit 1",
    )
    .bind(gateway_id)
    .bind(chat)
    .bind(activity_id)
    .fetch_optional(conn)
    .await
}
