//! What the guided start of a company reads of it (ADR-237): how many units,
//! accounts not disabled, active skills and enabled connectors it has. Who
//! administers its accounts is told by the administrators' rules.

use sqlx::PgConnection;

/// The company's counts, as the steps of its start read them.
#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub struct CompanyCounts {
    pub units: i64,
    pub accounts: i64,
    pub active_skills: i64,
    pub enabled_connectors: i64,
}

/// The counts of the company `conn` reads in.
pub async fn company_counts(conn: &mut PgConnection) -> sqlx::Result<CompanyCounts> {
    sqlx::query_as(
        "select (select count(*) from org_units) as units, \
         (select count(*) from users where status <> 'disabled') as accounts, \
         (select count(*) from skills where status = 'active') as active_skills, \
         (select count(*) from connector_instances where enabled) as enabled_connectors",
    )
    .fetch_one(conn)
    .await
}
