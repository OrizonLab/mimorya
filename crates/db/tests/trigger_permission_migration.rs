//! The migration that gives triggers a permission of their own (0101,
//! ADR-229), on companies that already exist: every technical administrator
//! role gets it; whoever owns a trigger without holding it through a role
//! gets it through « Déclencheurs existants », on their own resources; who
//! holds it already (`*`), who owns no trigger, and a company without
//! triggers get nothing more. Played on a database of its own, migrated up
//! to the one before, then to this one: a later migration may give the
//! same roles more (0109, `value:read`, ADR-246).

#[path = "migration_support/mod.rs"]
mod migration_support;

use migration_support::fresh_database;
use sqlx::PgPool;
use uuid::Uuid;

const BEFORE: i64 = 100;
const THIS: i64 = 101;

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

async fn person(pool: &PgPool, tenant: Uuid, name: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query("insert into users (id, tenant_id, email, display_name) values ($1, $2, $3, $4)")
        .bind(id)
        .bind(tenant)
        .bind(format!("{name}@exemple.invalid"))
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
    id
}

async fn role(pool: &PgPool, tenant: Uuid, key: &str, permissions: &[&str], system: bool) -> Uuid {
    sqlx::query_scalar(
        "insert into roles (tenant_id, key, name, permissions, is_system) \
         values ($1, $2, $2, $3, $4) returning id",
    )
    .bind(tenant)
    .bind(key)
    .bind(permissions)
    .bind(system)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// `user` holds `role` on the whole company, until `expired` says it ended.
async fn assign(pool: &PgPool, tenant: Uuid, user: Uuid, role: Uuid, expired: bool) {
    sqlx::query(
        "insert into role_assignments (tenant_id, user_id, role_id, scope_type, expires_at) \
         values ($1, $2, $3, 'tenant', case when $4 then now() - interval '1 day' end)",
    )
    .bind(tenant)
    .bind(user)
    .bind(role)
    .bind(expired)
    .execute(pool)
    .await
    .unwrap();
}

async fn trigger(pool: &PgPool, tenant: Uuid, user: Uuid) {
    sqlx::query(
        "insert into inbound_hooks (tenant_id, user_id, title, instruction, token_hash) \
         values ($1, $2, 'Relance', 'Relance le client', repeat('a', 64))",
    )
    .bind(tenant)
    .bind(user)
    .execute(pool)
    .await
    .unwrap();
}

async fn permissions(pool: &PgPool, tenant: Uuid, key: &str) -> Option<Vec<String>> {
    sqlx::query_scalar("select permissions from roles where tenant_id = $1 and key = $2")
        .bind(tenant)
        .bind(key)
        .fetch_optional(pool)
        .await
        .unwrap()
}

/// The people holding « Déclencheurs existants », and on what.
async fn keepers(pool: &PgPool, tenant: Uuid) -> Vec<(Uuid, String)> {
    let mut held: Vec<(Uuid, String)> = sqlx::query_as(
        "select a.user_id, a.scope_type from role_assignments a \
         join roles r on r.tenant_id = a.tenant_id and r.id = a.role_id \
         where a.tenant_id = $1 and r.key = 'trigger_keepers'",
    )
    .bind(tenant)
    .fetch_all(pool)
    .await
    .unwrap();
    held.sort();
    held
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn every_trigger_keeps_working_and_nothing_else_changes() {
    let database = fresh_database("trigger_permission_migration_test").await;
    database.migrate_up_to(BEFORE).await;
    let pool = database.pool.clone();

    let company = tenant(&pool, "atelier").await;
    let admin_role = role(&pool, company, "tenant_admin", &["user:manage"], true).await;
    let member = role(&pool, company, "member", &["agent:use"], true).await;
    let everything = role(&pool, company, "tout", &["*"], false).await;
    let admin = person(&pool, company, "admin").await;
    assign(&pool, company, admin, admin_role, false).await;
    // Owns a trigger, converses through a role without the permission.
    let keeper = person(&pool, company, "keeper").await;
    assign(&pool, company, keeper, member, false).await;
    trigger(&pool, company, keeper).await;
    // Owns one, and held every permission once: that role has ended.
    let former = person(&pool, company, "former").await;
    assign(&pool, company, former, everything, true).await;
    trigger(&pool, company, former).await;
    // Owns one, and holds every permission.
    let all = person(&pool, company, "all").await;
    assign(&pool, company, all, everything, false).await;
    trigger(&pool, company, all).await;
    // Owns no trigger.
    let other = person(&pool, company, "other").await;
    assign(&pool, company, other, member, false).await;
    // A company where nobody owns a trigger.
    let quiet = tenant(&pool, "calme").await;
    role(&pool, quiet, "tenant_admin", &["user:manage"], true).await;
    role(&pool, quiet, "member", &["agent:use"], true).await;

    database.migrate_up_to(THIS).await;

    let admin_now = Some(vec!["user:manage".to_string(), "hook:manage".to_string()]);
    assert_eq!(permissions(&pool, company, "tenant_admin").await, admin_now);
    assert_eq!(permissions(&pool, quiet, "tenant_admin").await, admin_now);
    // No other role changes.
    let member_now = Some(vec!["agent:use".to_string()]);
    assert_eq!(permissions(&pool, company, "member").await, member_now);
    assert_eq!(permissions(&pool, quiet, "member").await, member_now);
    assert_eq!(
        permissions(&pool, company, "trigger_keepers").await,
        Some(vec!["hook:manage".to_string()])
    );
    let mut expected = vec![(keeper, "self".to_string()), (former, "self".to_string())];
    expected.sort();
    assert_eq!(keepers(&pool, company).await, expected);
    assert_eq!(permissions(&pool, quiet, "trigger_keepers").await, None);
    assert!(keepers(&pool, quiet).await.is_empty());
    let _ = other;
    database.drop_database().await;
}
