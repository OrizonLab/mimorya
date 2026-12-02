//! How each person's interface opens (ADR-231): the administration in its
//! simple view, or its advanced one; the simple view without a row.

use sqlx::PgConnection;
use uuid::Uuid;

/// Whether `user_id` opens the advanced administration, in the company
/// `conn` reads in.
pub async fn advanced_administration(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<bool> {
    let chosen: Option<bool> = sqlx::query_scalar(
        "select advanced_administration from user_interface_settings where user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    Ok(chosen.unwrap_or(false))
}

pub async fn set_advanced_administration(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    user_id: Uuid,
    advanced: bool,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into user_interface_settings (tenant_id, user_id, advanced_administration) \
         values ($1, $2, $3) on conflict (tenant_id, user_id) do update \
         set advanced_administration = excluded.advanced_administration, updated_at = now()",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(advanced)
    .execute(conn)
    .await?;
    Ok(())
}
