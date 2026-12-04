//! What each request came to (ADR-245), as the trigger on `agent_runs`
//! records it when the request's run ends: read for the person it served
//! (their answers, their export), and the person's own answer to « Cette
//! réponse vous a-t-elle fait gagner du temps ? » written on it, theirs
//! alone, on a request that came to its end. Read and written in the
//! company's transaction, under its row-level security.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

/// A request's outcome, as recorded.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct RequestOutcomeRow {
    pub run_id: Uuid,
    pub user_id: Option<Uuid>,
    pub org_unit_id: Option<Uuid>,
    pub outcome: String,
    pub actions_approved: i32,
    pub actions_refused: i32,
    pub skill_id: Option<Uuid>,
    pub skill_minutes: Option<i32>,
    pub feedback_minutes: Option<i32>,
    pub feedback_at: Option<DateTime<Utc>>,
    pub finished_at: DateTime<Utc>,
}

const COLUMNS: &str = "run_id, user_id, org_unit_id, outcome, actions_approved, actions_refused, \
     skill_id, skill_minutes, feedback_minutes, feedback_at, finished_at";

/// The outcome of the request `run_id`, if it ended.
pub async fn request_outcome(
    conn: &mut PgConnection,
    run_id: Uuid,
) -> sqlx::Result<Option<RequestOutcomeRow>> {
    sqlx::query_as(&format!(
        "select {COLUMNS} from request_outcomes where run_id = $1"
    ))
    .bind(run_id)
    .fetch_optional(conn)
    .await
}

/// Among `run_ids`, the requests that served `user_id` and came to their
/// end without an action refused, each with the person's answer if they
/// gave one: those a person may answer, the others counting no time.
pub async fn answerable(
    conn: &mut PgConnection,
    user_id: Uuid,
    run_ids: &[Uuid],
) -> sqlx::Result<Vec<(Uuid, Option<i32>)>> {
    sqlx::query_as(
        "select run_id, feedback_minutes from request_outcomes \
         where user_id = $1 and run_id = any($2) and outcome = 'completed' \
           and actions_refused = 0 \
         order by finished_at, run_id",
    )
    .bind(user_id)
    .bind(run_ids)
    .fetch_all(conn)
    .await
}

/// Records `user_id`'s answer on the request `run_id`, replacing the one
/// they gave; false when it is not a request of theirs that came to its
/// end without an action refused.
pub async fn answer(
    conn: &mut PgConnection,
    user_id: Uuid,
    run_id: Uuid,
    minutes: i32,
) -> sqlx::Result<bool> {
    let answered = sqlx::query(
        "update request_outcomes set feedback_minutes = $3, feedback_at = now() \
         where run_id = $1 and user_id = $2 and outcome = 'completed' \
           and actions_refused = 0",
    )
    .bind(run_id)
    .bind(user_id)
    .bind(minutes)
    .execute(conn)
    .await?;
    Ok(answered.rows_affected() > 0)
}

/// The outcomes of the requests that served `user_id`, oldest first: what
/// their export holds of them.
pub async fn exported_outcomes(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<Vec<RequestOutcomeRow>> {
    sqlx::query_as(&format!(
        "select {COLUMNS} from request_outcomes where user_id = $1 \
         order by finished_at, run_id"
    ))
    .bind(user_id)
    .fetch_all(conn)
    .await
}
