//! What the « Bilan » reads (ADR-246), in the company's transaction: the
//! requests the ledger recorded over a period (ADR-245), counted together
//! by day, unit, skill and what decides their estimate; the people a
//! request was handled for, by unit and by skill, those whose requests all
//! failed or were stopped not counted, since a line counts only handled
//! requests; what the model cost each day, the amount the company pays
//! (ADR-212); the names of the units and skills shown. A person's own reads
//! only their requests and calls. Never a word of what was asked or
//! answered.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

/// Requests of one day recorded alike.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OutcomeTallyRow {
    pub day: NaiveDate,
    pub org_unit_id: Option<Uuid>,
    pub skill_id: Option<Uuid>,
    pub completed: bool,
    /// An action of theirs was refused.
    pub refused: bool,
    pub feedback_minutes: Option<i32>,
    pub skill_minutes: Option<i32>,
    pub requests: i64,
    pub actions_approved: i64,
    pub actions_refused: i64,
}

/// The requests that ended from `start` to `end`, the days read in
/// `time_zone`; those `person` made, when named.
pub async fn outcome_tallies(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    time_zone: &str,
    person: Option<Uuid>,
) -> sqlx::Result<Vec<OutcomeTallyRow>> {
    sqlx::query_as(
        "select (finished_at at time zone $3)::date as day, org_unit_id, skill_id, \
         outcome = 'completed' as completed, actions_refused > 0 as refused, \
         feedback_minutes, skill_minutes, count(*) as requests, \
         coalesce(sum(actions_approved), 0)::bigint as actions_approved, \
         coalesce(sum(actions_refused), 0)::bigint as actions_refused \
         from request_outcomes \
         where finished_at >= $1 and finished_at < $2 \
         and ($4::uuid is null or user_id = $4) \
         group by 1, 2, 3, 4, 5, 6, 7",
    )
    .bind(start)
    .bind(end)
    .bind(time_zone)
    .bind(person)
    .fetch_all(conn)
    .await
}

/// The people a request ending from `start` to `end` was handled for, by
/// unit.
pub async fn unit_people(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> sqlx::Result<Vec<(Uuid, i64)>> {
    sqlx::query_as(
        "select org_unit_id, count(distinct user_id) from request_outcomes \
         where finished_at >= $1 and finished_at < $2 and outcome = 'completed' \
         and org_unit_id is not null \
         group by org_unit_id",
    )
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// The people whose handled requests from `start` to `end` a skill gave
/// its time to, by skill.
pub async fn skill_people(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> sqlx::Result<Vec<(Uuid, i64)>> {
    sqlx::query_as(
        "select skill_id, count(distinct user_id) from request_outcomes \
         where finished_at >= $1 and finished_at < $2 and outcome = 'completed' \
         and skill_id is not null \
         group by skill_id",
    )
    .bind(start)
    .bind(end)
    .fetch_all(conn)
    .await
}

/// The people a request ending from `start` to `end` was handled for
/// outside the units `shown`: in another unit, in none, or in one since
/// removed.
pub async fn people_outside(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    shown: &[Uuid],
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "select count(distinct user_id) from request_outcomes \
         where finished_at >= $1 and finished_at < $2 and outcome = 'completed' \
         and (org_unit_id is null or not (org_unit_id = any($3)))",
    )
    .bind(start)
    .bind(end)
    .bind(shown)
    .fetch_one(conn)
    .await
}

/// What the model cost the company each day from `start` to `end`, the
/// days read in `time_zone`, in millionths of a dollar: the amount
/// re-invoiced on the operator's key, the cost on its own (ADR-212); the
/// calls made for `person`, when named.
pub async fn daily_costs(
    conn: &mut PgConnection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    time_zone: &str,
    person: Option<Uuid>,
) -> sqlx::Result<Vec<(NaiveDate, i64)>> {
    sqlx::query_as(
        "select (created_at at time zone $3)::date as day, \
         coalesce(sum(coalesce(billed_micros, cost_micros)), 0)::bigint \
         from usage_records \
         where created_at >= $1 and created_at < $2 \
         and ($4::uuid is null or user_id = $4) \
         group by 1",
    )
    .bind(start)
    .bind(end)
    .bind(time_zone)
    .bind(person)
    .fetch_all(conn)
    .await
}

/// The names of the units `ids`.
pub async fn unit_names(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> sqlx::Result<Vec<(Uuid, String)>> {
    sqlx::query_as("select id, name from org_units where id = any($1)")
        .bind(ids)
        .fetch_all(conn)
        .await
}

/// The names of the skills `ids`.
pub async fn skill_names(
    conn: &mut PgConnection,
    ids: &[Uuid],
) -> sqlx::Result<Vec<(Uuid, String)>> {
    sqlx::query_as("select id, name from skills where id = any($1)")
        .bind(ids)
        .fetch_all(conn)
        .await
}
