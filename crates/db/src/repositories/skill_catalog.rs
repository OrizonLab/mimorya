//! What a company has of the platform's catalogue of skills (ADR-233): the
//! skills it holds, by name, to tell the catalogue's apart from its own,
//! the catalogue's version each took last, against which a newer one is
//! offered (ADR-235), the mark a skill or a version written from the
//! catalogue carries, and the active skills whose request the welcome
//! suggests (ADR-236).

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
    /// The newest version of the catalogue one of its versions was written
    /// from (ADR-235).
    pub catalog_version: Option<i32>,
    /// The skill's own version written from it, the latest one if several.
    pub taken_version: Option<i32>,
    /// That version's status: `draft` while prepared and never activated.
    pub taken_status: Option<String>,
    /// Its active version was written by the company, not the catalogue.
    pub changed_active: bool,
}

const HELD: &str = "select s.id, s.name, s.status, s.catalog_pack, \
     taken.catalog_version, taken.version as taken_version, taken.status as taken_status, \
     (active.id is not null and active.catalog_version is null) as changed_active \
     from skills s \
     left join skill_versions active on active.id = s.active_version_id \
     left join lateral (select v.catalog_version, v.version, v.status from skill_versions v \
       where v.skill_id = s.id and v.catalog_version is not null \
       order by v.catalog_version desc, v.version desc limit 1) taken on true";

/// Every skill of the company, by name.
pub async fn held_skills(conn: &mut PgConnection) -> sqlx::Result<Vec<HeldSkill>> {
    sqlx::query_as(&format!("{HELD} order by s.name"))
        .fetch_all(conn)
        .await
}

/// The company's active skills added from the catalogue, each by its pack
/// and its name (ADR-236).
pub async fn active_catalog_skills(conn: &mut PgConnection) -> sqlx::Result<Vec<(String, String)>> {
    sqlx::query_as(
        "select catalog_pack, name from skills \
         where status = 'active' and catalog_pack is not null order by name",
    )
    .fetch_all(conn)
    .await
}

/// The company's skill `name`, when it has one.
pub async fn held_skill(conn: &mut PgConnection, name: &str) -> sqlx::Result<Option<HeldSkill>> {
    sqlx::query_as(&format!("{HELD} where s.name = $1"))
        .bind(name)
        .fetch_optional(conn)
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
    mark_catalog_version(conn, skill_id, version, catalog_version).await
}

/// Marks the `version` of `skill_id` as written from the catalogue's
/// `catalog_version`.
pub async fn mark_catalog_version(
    conn: &mut PgConnection,
    skill_id: Uuid,
    version: i32,
    catalog_version: i32,
) -> sqlx::Result<()> {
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
