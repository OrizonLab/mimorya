//! The e-mails each person chooses to receive (ADR-094); without a row,
//! all of them but the monthly report of the « Bilan », sent only to who
//! asks for it (ADR-247).

use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::FromRow)]
pub struct NotificationSettingsRow {
    /// The requests awaiting their validation, as a manager or standing in.
    pub approvals: bool,
    /// Their scheduled tasks' runs and missions' stages awaiting it.
    pub own_runs: bool,
    /// The end of their missions.
    pub mission_ends: bool,
    /// The monthly report of the « Bilan », for who holds `value:read` on
    /// the whole company (ADR-247).
    pub monthly_report: bool,
}

/// What a person receives until they choose otherwise: every e-mail but
/// the monthly report.
pub const DEFAULT_NOTICES: NotificationSettingsRow = NotificationSettingsRow {
    approvals: true,
    own_runs: true,
    mission_ends: true,
    monthly_report: false,
};

/// What `user_id` chose, in the company `conn` reads in.
pub async fn notification_settings(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<NotificationSettingsRow> {
    let chosen = sqlx::query_as(
        "select approvals, own_runs, mission_ends, monthly_report \
         from user_notification_settings where user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    Ok(chosen.unwrap_or(DEFAULT_NOTICES))
}

pub async fn set_notification_settings(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    user_id: Uuid,
    chosen: NotificationSettingsRow,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into user_notification_settings (user_id, tenant_id, approvals, own_runs, \
         mission_ends, monthly_report) values ($1, $2, $3, $4, $5, $6) \
         on conflict (user_id) do update set approvals = excluded.approvals, \
         own_runs = excluded.own_runs, mission_ends = excluded.mission_ends, \
         monthly_report = excluded.monthly_report, updated_at = now()",
    )
    .bind(user_id)
    .bind(tenant_id)
    .bind(chosen.approvals)
    .bind(chosen.own_runs)
    .bind(chosen.mission_ends)
    .bind(chosen.monthly_report)
    .execute(conn)
    .await?;
    Ok(())
}

/// The accounts of the company `conn` reads in that asked for the monthly
/// report (ADR-247), whatever they may read now.
pub async fn monthly_report_subscribers(conn: &mut PgConnection) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar("select user_id from user_notification_settings where monthly_report")
        .fetch_all(conn)
        .await
}
