//! Requests and model calls of known figures for the « Bilan » (ADR-246):
//! written straight into the ledger (ADR-245) and the consumption as the
//! platform records them, once the company's own are cleared.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::TestApi;
use super::owner::owner_runs;

/// A request as the ledger records it when it ends.
#[derive(Clone, Copy)]
pub struct Request {
    pub user: Uuid,
    pub unit: Option<Uuid>,
    pub completed: bool,
    pub approved: i32,
    pub refused: i32,
    pub answer: Option<i32>,
    /// The skill it loaded, and its time then.
    pub skill: Option<(Uuid, i32)>,
}

impl Request {
    /// A request of `user` in `unit` that came to its end, nothing more.
    pub fn of(user: Uuid, unit: Option<Uuid>) -> Self {
        Self {
            user,
            unit,
            completed: true,
            approved: 0,
            refused: 0,
            answer: None,
            skill: None,
        }
    }
}

/// Clears the company's ledger and consumption, as its operator could.
pub async fn cleared(tenant_id: Uuid) {
    owner_runs(
        "delete from request_outcomes where tenant_id = $1",
        &[tenant_id],
    )
    .await;
    owner_runs(
        "delete from usage_records where tenant_id = $1",
        &[tenant_id],
    )
    .await;
}

/// Records `request` of the company `tenant_id`, ended `at`.
pub async fn recorded(api: &TestApi, tenant_id: Uuid, request: Request, at: DateTime<Utc>) {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    sqlx::query(
        "insert into request_outcomes (tenant_id, run_id, user_id, org_unit_id, outcome, \
         actions_approved, actions_refused, skill_id, skill_minutes, feedback_minutes, \
         feedback_at, finished_at) \
         values ($1, gen_random_uuid(), $2, $3, $4, $5, $6, $7, $8, $9, \
         case when $9::integer is null then null else $10 end, $10)",
    )
    .bind(tenant_id)
    .bind(request.user)
    .bind(request.unit)
    .bind(if request.completed {
        "completed"
    } else {
        "failed"
    })
    .bind(request.approved)
    .bind(request.refused)
    .bind(request.skill.map(|(id, _)| id))
    .bind(request.skill.map(|(_, minutes)| minutes))
    .bind(request.answer)
    .bind(at)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

/// A model call made for `user` at `at`, costing `cost_micros`, and
/// re-invoiced `billed_micros` when on the operator's key.
pub async fn spent(
    api: &TestApi,
    tenant_id: Uuid,
    user: Uuid,
    cost_micros: i64,
    billed_micros: Option<i64>,
    at: DateTime<Utc>,
) {
    let mut tx = api.app.services.db.begin(tenant_id).await.unwrap();
    sqlx::query(
        "insert into usage_records (tenant_id, user_id, kind, role, provider, model, \
         input_tokens, output_tokens, cost_micros, supply_formula, billed_micros, created_at) \
         values ($1, $2, 'llm', 'main', 'anthropic', 'claude-test', 10, 5, $3, \
         case when $4::bigint is null then 'client_key' else 'capped' end, $4, $5)",
    )
    .bind(tenant_id)
    .bind(user)
    .bind(cost_micros)
    .bind(billed_micros)
    .bind(at)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}
