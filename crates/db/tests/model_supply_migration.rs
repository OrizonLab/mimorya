//! The migration that brings the model supply formulas (0095, ADR-208) on
//! companies that already exist: each one on the platform's model keeps it,
//! capped at 100 USD a month or at twice what it spent this month if more,
//! its past calls counted under the capped formula at their real cost, but
//! the reviews of a model it chose apart and its embeddings; a company with
//! its own provider stays on its own key. Played on a database of its own,
//! migrated up to the one before, then to the last.

#[path = "migration_support/mod.rs"]
mod migration_support;

use migration_support::fresh_database;
use sqlx::PgPool;
use uuid::Uuid;

const BEFORE: i64 = 94;

async fn tenant(pool: &PgPool, slug: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("insert into tenants (id, slug, name) values ($1, $2, $2)")
        .bind(id)
        .bind(slug)
        .execute(pool)
        .await
        .unwrap();
    id
}

async fn own_provider(pool: &PgPool, tenant: Uuid, purpose: &str) {
    sqlx::query(
        "insert into tenant_llm_settings (tenant_id, purpose, provider, model) \
         values ($1, $2, 'anthropic', 'claude-haiku-5-5')",
    )
    .bind(tenant)
    .bind(purpose)
    .execute(pool)
    .await
    .unwrap();
}

/// A call of this month that cost `cost_micros`.
async fn spent(pool: &PgPool, tenant: Uuid, kind: &str, role: &str, cost_micros: i64) {
    sqlx::query(
        "insert into usage_records (tenant_id, kind, role, provider, model, cost_micros) \
         values ($1, $2, $3, 'anthropic', 'claude-haiku-5-5', $4)",
    )
    .bind(tenant)
    .bind(kind)
    .bind(role)
    .bind(cost_micros)
    .execute(pool)
    .await
    .unwrap();
}

async fn supply(pool: &PgPool, tenant: Uuid) -> Option<(String, Option<i64>, bool)> {
    sqlx::query_as(
        "select formula, monthly_cap_micros, unlimited from tenant_model_supply \
         where tenant_id = $1",
    )
    .bind(tenant)
    .fetch_optional(pool)
    .await
    .unwrap()
}

/// What each call of `tenant` became: its role, kind, formula and amount
/// re-invoiced, beside its real cost.
async fn charged(pool: &PgPool, tenant: Uuid) -> Vec<(String, String, String, Option<i64>, i64)> {
    sqlx::query_as(
        "select role, kind, supply_formula, billed_micros, cost_micros from usage_records \
         where tenant_id = $1 order by id",
    )
    .bind(tenant)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn existing_companies_keep_their_access_capped_or_their_own_key() {
    let database = fresh_database("supply_migration_test").await;
    database.migrate_up_to(BEFORE).await;
    let pool = database.pool.clone();

    // On the platform's model, 80 USD spent this month, a review by a model
    // chosen apart and an embedding besides.
    let busy = tenant(&pool, "occupee").await;
    spent(&pool, busy, "llm", "main", 50_000_000).await;
    spent(&pool, busy, "llm", "main", 30_000_000).await;
    own_provider(&pool, busy, "verification").await;
    spent(&pool, busy, "llm", "review", 4_000_000).await;
    spent(&pool, busy, "embedding", "main", 1_000).await;
    // On the platform's model, nothing spent.
    let quiet = tenant(&pool, "calme").await;
    // On its own provider.
    let own = tenant(&pool, "autonome").await;
    own_provider(&pool, own, "conversations").await;
    spent(&pool, own, "llm", "main", 70_000_000).await;

    database.migrate_to_last().await;

    assert_eq!(
        supply(&pool, busy).await,
        Some(("capped".into(), Some(160_000_000), false))
    );
    assert_eq!(
        supply(&pool, quiet).await,
        Some(("capped".into(), Some(100_000_000), false))
    );
    assert_eq!(supply(&pool, own).await, None);
    let row = |role: &str, kind: &str, formula: &str, billed: Option<i64>, cost: i64| {
        (role.into(), kind.into(), formula.into(), billed, cost)
    };
    assert_eq!(
        charged(&pool, busy).await,
        [
            row("main", "llm", "capped", Some(50_000_000), 50_000_000),
            row("main", "llm", "capped", Some(30_000_000), 30_000_000),
            row("review", "llm", "client_key", None, 4_000_000),
            row("main", "embedding", "client_key", None, 1_000),
        ]
    );
    assert_eq!(
        charged(&pool, own).await,
        [row("main", "llm", "client_key", None, 70_000_000)]
    );
    database.drop_database().await;
}
