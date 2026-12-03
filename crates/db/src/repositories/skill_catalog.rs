//! What a company has of the platform's catalogue of skills (ADR-233): the
//! skills it holds, by name, to tell the catalogue's apart from its own,
//! and the mark a skill added from the catalogue carries.

use sqlx::PgConnection;
use uuid::Uuid;

/// A skill of the company, as the catalogue reads it.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct HeldSkill {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    /// The pack it was added from; none for a skill written by hand.
    pub catalog_pack: Option<String>,
}

/// Every skill of the company, by name.
pub async fn held_skills(conn: &mut PgConnection) -> sqlx::Result<Vec<HeldSkill>> {
    sqlx::query_as("select id, name, status, catalog_pack from skills order by name")
        .fetch_all(conn)
        .await
}

/// Marks `skill_id` as added from `pack`, its `version` as written from the
/// catalogue's `catalog_version`.
pub async fn mark_from_catalog(
    conn: &mut PgConnection,
    skill_id: Uuid,
    pack: &str,
    version: i32,
    catalog_version: i32,
) -> sqlx::Result<()> {
    sqlx::query("update skills set catalog_pack = $2 where id = $1")
        .bind(skill_id)
        .bind(pack)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "update skill_versions set catalog_version = $3 where skill_id = $1 and version = $2",
    )
    .bind(skill_id)
    .bind(version)
    .bind(catalog_version)
    .execute(conn)
    .await?;
    Ok(())
}
