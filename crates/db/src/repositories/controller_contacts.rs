//! The controller's contact details of a company, as its operator records
//! them for its own register as processor (RGPD art. 30, 2, ADR-244): read
//! and written in the company's own transaction, under its row-level
//! security. No route of the application writes them; the company's own
//! register reads them (ADR-255).

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ControllerContactRow {
    pub legal_name: String,
    pub address: String,
    pub contact: String,
    pub representative: Option<String>,
    pub protection_officer: Option<String>,
    pub updated_at: DateTime<Utc>,
}

/// What the operator writes, checked by the caller.
pub struct NewControllerContact<'a> {
    pub legal_name: &'a str,
    pub address: &'a str,
    pub contact: &'a str,
    pub representative: Option<&'a str>,
    pub protection_officer: Option<&'a str>,
}

/// The company's contact details, if its operator recorded them.
pub async fn controller_contact(
    conn: &mut PgConnection,
) -> sqlx::Result<Option<ControllerContactRow>> {
    sqlx::query_as(
        "select legal_name, address, contact, representative, protection_officer, updated_at \
         from controller_contacts",
    )
    .fetch_optional(conn)
    .await
}

/// Records the company's contact details, replacing those it had: an
/// optional one left out is removed.
pub async fn put_controller_contact(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    contact: &NewControllerContact<'_>,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into controller_contacts \
           (tenant_id, legal_name, address, contact, representative, protection_officer) \
         values ($1, $2, $3, $4, $5, $6) \
         on conflict (tenant_id) do update set \
           legal_name = excluded.legal_name, address = excluded.address, \
           contact = excluded.contact, representative = excluded.representative, \
           protection_officer = excluded.protection_officer, updated_at = now()",
    )
    .bind(tenant_id)
    .bind(contact.legal_name)
    .bind(contact.address)
    .bind(contact.contact)
    .bind(contact.representative)
    .bind(contact.protection_officer)
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes the company's contact details; false if it had none.
pub async fn delete_controller_contact(conn: &mut PgConnection) -> sqlx::Result<bool> {
    let deleted = sqlx::query("delete from controller_contacts")
        .execute(conn)
        .await?;
    Ok(deleted.rows_affected() > 0)
}
