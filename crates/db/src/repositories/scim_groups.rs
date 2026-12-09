//! The company's groups as its identity provider sends them through SCIM
//! (ADR-258): a name, the company's alone, compared without case, the
//! provider's own identifier when it gives one, and members, accounts of
//! the company; read page by page in the order they were made, or one at a
//! time by its identifier, its name or the provider's identifier. Members
//! added and removed by the provider, every group an account belongs to
//! left when the provider removes the account; a member added holds the
//! roles the group gives (ADR-259), and loses them as it leaves.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

/// A group as SCIM shows it.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ScimGroupRow {
    pub id: Uuid,
    pub display_name: String,
    pub external_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A member of a group, as SCIM shows it.
#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ScimMemberRow {
    pub group_id: Uuid,
    pub user_id: Uuid,
    pub display_name: String,
}

const SELECT: &str = "select id, display_name::text as display_name, external_id, \
    created_at, updated_at from scim_groups";

/// How many groups the company holds.
pub async fn count_scim_groups(conn: &mut PgConnection) -> sqlx::Result<i64> {
    sqlx::query_scalar("select count(*) from scim_groups")
        .fetch_one(conn)
        .await
}

/// `limit` of the company's groups after the first `offset`, in the order
/// they were made.
pub async fn scim_groups_page(
    conn: &mut PgConnection,
    offset: i64,
    limit: i64,
) -> sqlx::Result<Vec<ScimGroupRow>> {
    sqlx::query_as(&format!(
        "{SELECT} order by created_at, id offset $1 limit $2"
    ))
    .bind(offset)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// The company's group `id`.
pub async fn scim_group(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<ScimGroupRow>> {
    sqlx::query_as(&format!("{SELECT} where id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// The company's group named `name`, compared without case.
pub async fn scim_group_by_name(
    conn: &mut PgConnection,
    name: &str,
) -> sqlx::Result<Option<ScimGroupRow>> {
    sqlx::query_as(&format!("{SELECT} where display_name = $1::citext"))
        .bind(name)
        .fetch_optional(conn)
        .await
}

/// The company's group the provider identifies as `external_id`, compared
/// exactly.
pub async fn scim_group_by_external_id(
    conn: &mut PgConnection,
    external_id: &str,
) -> sqlx::Result<Option<ScimGroupRow>> {
    sqlx::query_as(&format!("{SELECT} where external_id = $1"))
        .bind(external_id)
        .fetch_optional(conn)
        .await
}

/// A group the provider creates; `None` when its name or its identifier is
/// already another group's in the company.
pub async fn create_scim_group(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    display_name: &str,
    external_id: Option<&str>,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar(
        "insert into scim_groups (tenant_id, display_name, external_id) values ($1, $2, $3) \
         on conflict do nothing returning id",
    )
    .bind(tenant_id)
    .bind(display_name)
    .bind(external_id)
    .fetch_optional(conn)
    .await
}

/// Whether another group than `except` is named `name`, compared without
/// case.
pub async fn group_name_taken(
    conn: &mut PgConnection,
    except: Uuid,
    name: &str,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "select exists (select 1 from scim_groups where display_name = $2::citext and id <> $1)",
    )
    .bind(except)
    .bind(name)
    .fetch_one(conn)
    .await
}

/// Whether another group than `except` has the provider's identifier
/// `external_id`.
pub async fn group_external_id_taken(
    conn: &mut PgConnection,
    except: Uuid,
    external_id: &str,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "select exists (select 1 from scim_groups where external_id = $2 and id <> $1)",
    )
    .bind(except)
    .bind(external_id)
    .fetch_one(conn)
    .await
}

/// Renames the group `id` (`display_name`), gives or takes away the
/// provider's identifier (`external_id`), each when set, and notes it
/// changed: a change of its members too.
pub async fn update_scim_group(
    conn: &mut PgConnection,
    id: Uuid,
    display_name: Option<&str>,
    external_id: Option<Option<&str>>,
) -> sqlx::Result<()> {
    sqlx::query(
        "update scim_groups set display_name = coalesce($2, display_name), \
         external_id = case when $3 then $4 else external_id end, updated_at = now() \
         where id = $1",
    )
    .bind(id)
    .bind(display_name)
    .bind(external_id.is_some())
    .bind(external_id.flatten())
    .execute(conn)
    .await?;
    Ok(())
}

/// Deletes the group `id`, its members with it; whether it was there.
pub async fn delete_scim_group(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<bool> {
    let deleted = sqlx::query("delete from scim_groups where id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(deleted.rows_affected() == 1)
}

/// The members of the groups `group_ids`, by group, in the order they
/// joined.
pub async fn group_members(
    conn: &mut PgConnection,
    group_ids: &[Uuid],
) -> sqlx::Result<Vec<ScimMemberRow>> {
    sqlx::query_as(
        "select m.group_id, m.user_id, u.display_name from scim_group_members m \
         join users u on u.tenant_id = m.tenant_id and u.id = m.user_id \
         where m.group_id = any($1) order by m.group_id, m.created_at, m.user_id",
    )
    .bind(group_ids)
    .fetch_all(conn)
    .await
}

/// The members of the group `group_id`.
pub async fn group_member_ids(conn: &mut PgConnection, group_id: Uuid) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar("select user_id from scim_group_members where group_id = $1")
        .bind(group_id)
        .fetch_all(conn)
        .await
}

/// Makes the accounts `user_ids` members of the group `group_id`, put
/// there by the token of the account `added_by`: those among `given_to`
/// hold the roles the group gives, the others none (ADR-259, ADR-261). How
/// many assignments that makes.
pub async fn add_group_members(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    group_id: Uuid,
    user_ids: &[Uuid],
    given_to: &[Uuid],
    added_by: Option<Uuid>,
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "with added as ( \
           insert into scim_group_members (tenant_id, group_id, user_id, added_by) \
           select $1, $2, unnest($3::uuid[]), $4 on conflict do nothing returning user_id), \
         given as ( \
           insert into role_assignments (tenant_id, user_id, role_id, scope_type, \
             scope_org_unit_id, include_descendants, scim_group_id, scim_group_role_id) \
           select $1, d.user_id, a.role_id, a.scope_type, a.scope_org_unit_id, \
             a.include_descendants, a.group_id, a.id \
           from added d cross join scim_group_roles a \
           where a.group_id = $2 and d.user_id = any($5::uuid[]) \
           returning 1) \
         select count(*) from given",
    )
    .bind(tenant_id)
    .bind(group_id)
    .bind(user_ids)
    .bind(added_by)
    .bind(given_to)
    .fetch_one(conn)
    .await
}

/// The accounts `user_ids` no longer members of the group `group_id`.
pub async fn remove_group_members(
    conn: &mut PgConnection,
    group_id: Uuid,
    user_ids: &[Uuid],
) -> sqlx::Result<()> {
    sqlx::query("delete from scim_group_members where group_id = $1 and user_id = any($2)")
        .bind(group_id)
        .bind(user_ids)
        .execute(conn)
        .await?;
    Ok(())
}

/// The account `user_id` a member of no group: the provider removed it.
/// Each group it leaves is changed then; how many it left.
pub async fn leave_scim_groups(conn: &mut PgConnection, user_id: Uuid) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "with left_groups as (delete from scim_group_members where user_id = $1 \
         returning group_id), \
         changed as (update scim_groups set updated_at = now() \
         where id in (select group_id from left_groups)) \
         select count(*) from left_groups",
    )
    .bind(user_id)
    .fetch_one(conn)
    .await
}
