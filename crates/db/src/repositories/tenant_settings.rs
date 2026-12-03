//! A company's own settings (`tenants.settings`), read and written one key
//! at a time in its transaction: the row-level security of `tenants` lets
//! it reach its own row only. The level its requests start at is one of
//! them (`defaultAutonomyLevel`, ADR-240).

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

/// The value of `key` among the company's settings, as stored.
pub async fn tenant_setting(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    key: &str,
) -> sqlx::Result<Option<Value>> {
    let value: Option<Option<Value>> =
        sqlx::query_scalar("select settings -> $2 from tenants where id = $1")
            .bind(tenant_id)
            .bind(key)
            .fetch_optional(conn)
            .await?;
    Ok(value.flatten())
}

/// Sets `key` among the company's settings, the others kept as they are.
/// A company the transaction does not reach is `RowNotFound`, never a
/// change written nowhere.
pub async fn set_tenant_setting(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    key: &str,
    value: &Value,
) -> sqlx::Result<()> {
    let written = sqlx::query(
        "update tenants set settings = jsonb_set(settings, array[$2], $3), \
         updated_at = now() where id = $1",
    )
    .bind(tenant_id)
    .bind(key)
    .bind(value)
    .execute(conn)
    .await?;
    if written.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(())
}
