//! The connectors a company added from the catalogue of connectors
//! (ADR-248): each MCP server marked with the application it came from, one
//! per application, so that the catalogue says which are added already.

use sqlx::PgConnection;
use uuid::Uuid;

/// A connector added from the catalogue.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct CatalogConnectorRow {
    pub catalog_key: String,
    pub id: Uuid,
}

/// Marks the connector `id` as added from the application `key`; fails on
/// the company's other connector of that application.
pub async fn mark_catalog_connector(
    conn: &mut PgConnection,
    id: Uuid,
    key: &str,
) -> sqlx::Result<bool> {
    let result = sqlx::query("update connector_instances set catalog_key = $2 where id = $1")
        .bind(id)
        .bind(key)
        .execute(conn)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// The company's connectors added from the catalogue, by application.
pub async fn catalog_connectors(conn: &mut PgConnection) -> sqlx::Result<Vec<CatalogConnectorRow>> {
    sqlx::query_as(
        "select catalog_key, id from connector_instances \
         where catalog_key is not null order by catalog_key",
    )
    .fetch_all(conn)
    .await
}

/// The application the connector `id` was added from, if it was.
pub async fn catalog_key_of(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("select catalog_key from connector_instances where id = $1")
        .bind(id)
        .fetch_optional(conn)
        .await
        .map(Option::flatten)
}
