//! The roles a group the identity provider sends through SCIM gives its
//! members (ADR-259): a group associated with a role on a scope, and, for
//! each member, an assignment of that role on that scope. The assignments
//! are made with the association, for the members the group holds then
//! that a token put there with the power of its maker, and with each member
//! added afterwards (`add_group_members`); the keys of the schema take them
//! away with the member's place in the group, the association, the group,
//! the role or the unit.

use chrono::{DateTime, Utc};
use mimorya_core::authz::AssignmentScope;
use sqlx::PgConnection;
use uuid::Uuid;

use super::org::to_scope;
use super::role_assignments::scope_columns;

/// A group of the company, as its administration lists it.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ListedGroupRow {
    pub id: Uuid,
    pub display_name: String,
    pub members: i64,
    pub created_at: DateTime<Utc>,
}

/// A group associated with a role on a scope, and how many hold the role
/// through it.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GroupRoleRow {
    pub id: Uuid,
    pub group_id: Uuid,
    pub role_id: Uuid,
    pub role_key: String,
    pub role_name: String,
    pub scope_type: String,
    pub scope_org_unit_id: Option<Uuid>,
    pub include_descendants: bool,
    pub holders: i64,
}

impl GroupRoleRow {
    pub fn scope(&self) -> AssignmentScope {
        to_scope(
            &self.scope_type,
            self.scope_org_unit_id,
            self.include_descendants,
        )
    }
}

/// The company's `limit` most recent groups, newest first, with how many
/// members each holds.
pub async fn listed_groups(
    conn: &mut PgConnection,
    limit: i64,
) -> sqlx::Result<Vec<ListedGroupRow>> {
    sqlx::query_as(
        "select g.id, g.display_name::text as display_name, g.created_at, \
         (select count(*) from scim_group_members m where m.group_id = g.id) as members \
         from scim_groups g order by g.created_at desc, g.id desc limit $1",
    )
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// A member of a group, as its administration lists it, with the
/// associations whose role it holds through the group.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ListedMemberRow {
    pub user_id: Uuid,
    pub display_name: String,
    pub email: String,
    pub status: String,
    pub roles: Vec<Uuid>,
}

/// The `limit` members most recently put in the group `group_id`, newest
/// first.
pub async fn listed_members(
    conn: &mut PgConnection,
    group_id: Uuid,
    limit: i64,
) -> sqlx::Result<Vec<ListedMemberRow>> {
    sqlx::query_as(
        "select u.id as user_id, u.display_name, u.email::text as email, u.status, \
         array(select h.scim_group_role_id from role_assignments h \
           where h.scim_group_id = m.group_id and h.user_id = m.user_id \
           and h.scim_group_role_id is not null order by h.scim_group_role_id) as roles \
         from scim_group_members m join users u on u.id = m.user_id \
         where m.group_id = $1 order by m.created_at desc, m.user_id desc limit $2",
    )
    .bind(group_id)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// Which of the groups `group_ids` the account `user_id` is a member of.
pub async fn groups_including(
    conn: &mut PgConnection,
    user_id: Uuid,
    group_ids: &[Uuid],
) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar(
        "select group_id from scim_group_members where user_id = $1 and group_id = any($2)",
    )
    .bind(user_id)
    .bind(group_ids)
    .fetch_all(conn)
    .await
}

const SELECT: &str = "select a.id, a.group_id, a.role_id, r.key as role_key, \
    r.name as role_name, a.scope_type, a.scope_org_unit_id, a.include_descendants, \
    (select count(*) from role_assignments h where h.scim_group_role_id = a.id) as holders \
    from scim_group_roles a join roles r on r.id = a.role_id";

/// The associations of the groups `group_ids`, by group, in the order they
/// were made.
pub async fn group_roles(
    conn: &mut PgConnection,
    group_ids: &[Uuid],
) -> sqlx::Result<Vec<GroupRoleRow>> {
    sqlx::query_as(&format!(
        "{SELECT} where a.group_id = any($1) order by a.group_id, a.created_at, a.id"
    ))
    .bind(group_ids)
    .fetch_all(conn)
    .await
}

/// The company's association `id`.
pub async fn group_role(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<GroupRoleRow>> {
    sqlx::query_as(&format!("{SELECT} where a.id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await
}

/// Whether the group `group_id` already gives the role `role_id` on
/// exactly `scope`.
pub async fn group_role_taken(
    conn: &mut PgConnection,
    group_id: Uuid,
    role_id: Uuid,
    scope: &AssignmentScope,
) -> sqlx::Result<bool> {
    let (scope_type, unit, descendants) = scope_columns(scope);
    sqlx::query_scalar(
        "select exists (select 1 from scim_group_roles where group_id = $1 and role_id = $2 \
         and scope_type = $3 and scope_org_unit_id is not distinct from $4 \
         and include_descendants = $5)",
    )
    .bind(group_id)
    .bind(role_id)
    .bind(scope_type)
    .bind(unit)
    .bind(descendants)
    .fetch_one(conn)
    .await
}

/// The members of the group `group_id`, each with the account whose token
/// put it there, when known.
pub async fn member_makers(
    conn: &mut PgConnection,
    group_id: Uuid,
) -> sqlx::Result<Vec<(Uuid, Option<Uuid>)>> {
    sqlx::query_as("select user_id, added_by from scim_group_members where group_id = $1")
        .bind(group_id)
        .fetch_all(conn)
        .await
}

/// Associates the group `group_id` with the role `role_id` on `scope`: its
/// members `holders` hold the role there. The association, and how many
/// hold the role through it.
pub async fn create_group_role(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    group_id: Uuid,
    role_id: Uuid,
    scope: &AssignmentScope,
    holders: &[Uuid],
) -> sqlx::Result<(Uuid, i64)> {
    let (scope_type, unit, descendants) = scope_columns(scope);
    sqlx::query_as(
        "with association as ( \
           insert into scim_group_roles (tenant_id, group_id, role_id, scope_type, \
             scope_org_unit_id, include_descendants) \
           values ($1, $2, $3, $4, $5, $6) returning id), \
         given as ( \
           insert into role_assignments (tenant_id, user_id, role_id, scope_type, \
             scope_org_unit_id, include_descendants, scim_group_id, scim_group_role_id) \
           select $1, m.user_id, $3, $4, $5, $6, $2, a.id \
           from association a cross join scim_group_members m \
           where m.group_id = $2 and m.user_id = any($7) \
           returning 1) \
         select a.id, (select count(*) from given) from association a",
    )
    .bind(tenant_id)
    .bind(group_id)
    .bind(role_id)
    .bind(scope_type)
    .bind(unit)
    .bind(descendants)
    .bind(holders)
    .fetch_one(conn)
    .await
}

/// Deletes the association `id`: its members no longer hold the role
/// through it.
pub async fn delete_group_role(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<bool> {
    let deleted = sqlx::query("delete from scim_group_roles where id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(deleted.rows_affected() > 0)
}

/// The permissions of each role the group `group_id` gives: what a member
/// added holds through it.
pub async fn given_permissions(
    conn: &mut PgConnection,
    group_id: Uuid,
) -> sqlx::Result<Vec<Vec<String>>> {
    sqlx::query_scalar(
        "select r.permissions from scim_group_roles a \
         join roles r on r.tenant_id = a.tenant_id and r.id = a.role_id \
         where a.group_id = $1",
    )
    .bind(group_id)
    .fetch_all(conn)
    .await
}

/// How many assignments its groups give the account `user_id`: those it
/// loses when it leaves them all.
pub async fn account_given_assignments(
    conn: &mut PgConnection,
    user_id: Uuid,
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "select count(*) from role_assignments where user_id = $1 and scim_group_id is not null",
    )
    .bind(user_id)
    .fetch_one(conn)
    .await
}

/// Whether the account `user_id` is a member of the group `group_id`.
pub async fn is_group_member(
    conn: &mut PgConnection,
    group_id: Uuid,
    user_id: Uuid,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "select exists (select 1 from scim_group_members where group_id = $1 and user_id = $2)",
    )
    .bind(group_id)
    .bind(user_id)
    .fetch_one(conn)
    .await
}

/// How many assignments the group `group_id` gives the accounts `user_ids`:
/// those they lose when they leave it.
pub async fn given_assignments(
    conn: &mut PgConnection,
    group_id: Uuid,
    user_ids: &[Uuid],
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "select count(*) from role_assignments where scim_group_id = $1 and user_id = any($2)",
    )
    .bind(group_id)
    .bind(user_ids)
    .fetch_one(conn)
    .await
}
