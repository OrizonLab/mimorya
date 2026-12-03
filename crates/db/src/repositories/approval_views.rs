//! Approvals as shown to people: with the names of whom the agent acts for
//! (and their primary unit, as their access reads it), of the manager who
//! decides (ADR-059) and of who decided, in one query.

use sqlx::PgConnection;
use uuid::Uuid;

use super::approvals::{APPROVAL_COLUMNS, ApprovalRow};
use super::org::PRIMARY_UNIT_FIRST;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ApprovalView {
    #[sqlx(flatten)]
    pub approval: ApprovalRow,
    pub requested_for_name: String,
    /// Their primary unit, where `approval:decide` is checked over them.
    pub requested_for_unit_id: Option<Uuid>,
    pub approver_name: Option<String>,
    pub decided_by_name: Option<String>,
}

/// The selected approvals (`filter`, on the `approvals` columns), named.
fn named(filter: &str) -> String {
    format!(
        "select a.*, r.display_name as requested_for_name, \
         (select org_unit_id from org_memberships where user_id = a.requested_for_user_id \
          order by {PRIMARY_UNIT_FIRST} limit 1) as requested_for_unit_id, \
         m.display_name as approver_name, d.display_name as decided_by_name \
         from (select {APPROVAL_COLUMNS} from approvals where {filter}) a \
         join users r on r.id = a.requested_for_user_id \
         left join users m on m.id = a.approver_user_id \
         left join users d on d.id = a.decided_by_user_id"
    )
}

/// Those the user asked for, must decide or decided, and the pending ones
/// of the managers they stand in for (ADR-071; never what these decided):
/// the pending ones first, so that none waiting for a decision is left out
/// for decided ones past `limit` (ADR-238), then the newest first: a page
/// of `limit` from `offset`, in an order that pages keep.
pub async fn list_approval_views_for_user(
    conn: &mut PgConnection,
    user_id: Uuid,
    standing_in_for: &[Uuid],
    statuses: &[&str],
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<ApprovalView>> {
    let query = named(
        "(requested_for_user_id = $1 or approver_user_id = $1 or decided_by_user_id = $1 \
         or (approver_user_id = any($3) and status = 'pending')) and status = any($2) \
         order by status = 'pending' desc, created_at desc, id limit $4 offset $5",
    );
    sqlx::query_as(&format!(
        "{query} order by a.status = 'pending' desc, a.created_at desc, a.id"
    ))
    .bind(user_id)
    .bind(statuses)
    .bind(standing_in_for)
    .bind(limit)
    .bind(offset)
    .fetch_all(conn)
    .await
}

pub async fn list_approval_views_for_run(
    conn: &mut PgConnection,
    run_id: Uuid,
) -> sqlx::Result<Vec<ApprovalView>> {
    let query = named("run_id = $1");
    sqlx::query_as(&format!("{query} order by a.created_at"))
        .bind(run_id)
        .fetch_all(conn)
        .await
}

pub async fn get_approval_view(
    conn: &mut PgConnection,
    id: Uuid,
) -> sqlx::Result<Option<ApprovalView>> {
    sqlx::query_as(&named("id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await
}
