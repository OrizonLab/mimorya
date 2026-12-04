//! The monthly report of the « Bilan » (ADR-247): the companies whose
//! report of a month has not left, and the last month each one's left for.

use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

/// The active companies, created before `ended`, whose report of the month
/// starting `reported` has not left.
pub async fn value_reports_due(
    pool: &PgPool,
    reported: NaiveDate,
    ended: DateTime<Utc>,
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar("select tenant_id from system_value_reports_due($1, $2)")
        .bind(reported)
        .bind(ended)
        .fetch_all(pool)
        .await
}

/// Records that the company's report of the month starting `reported` left,
/// never going back to an earlier month.
pub async fn record_value_report_mailing(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    reported: NaiveDate,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into tenant_value_report_mailings (tenant_id, month) values ($1, $2) \
         on conflict (tenant_id) do update \
         set month = greatest(tenant_value_report_mailings.month, excluded.month), \
         sent_at = now()",
    )
    .bind(tenant_id)
    .bind(reported)
    .execute(conn)
    .await?;
    Ok(())
}
