//! The migration that says « l’assistant » to people (0102, ADR-229), on
//! companies that already exist: the platform's « Collaborateur » role takes
//! the template's description where the company left the platform's; one it
//! rewrote, and a role of its own, keep theirs; what each grants is left as
//! it was. The reason a run's end gives its sub-agents still running is
//! tested where the platform reads it (`crates/api/tests/sub_agents.rs`).

#[path = "migration_support/mod.rs"]
mod migration_support;

use migration_support::fresh_database;
use mimorya_core::roles::role_template;
use sqlx::PgPool;
use uuid::Uuid;

const BEFORE: i64 = 101;
/// The description migration 0039 gave the platform's « Collaborateur ».
const FORMER: &str = "Accès de base : converser avec l’agent, consulter l’organisation, la mémoire et les documents.";

async fn company_with(
    pool: &PgPool,
    slug: &str,
    key: &str,
    system: bool,
    description: &str,
) -> Uuid {
    let tenant = Uuid::new_v4();
    sqlx::query("insert into tenants (id, slug, name) values ($1, $2, $2)")
        .bind(tenant)
        .bind(slug)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "insert into roles (tenant_id, key, name, description, permissions, is_system) \
         values ($1, $2, $2, $3, $4, $5)",
    )
    .bind(tenant)
    .bind(key)
    .bind(description)
    .bind(["agent:use", "memory:read"])
    .bind(system)
    .execute(pool)
    .await
    .unwrap();
    tenant
}

async fn role_of(pool: &PgPool, tenant: Uuid, key: &str) -> (String, Vec<String>) {
    sqlx::query_as("select description, permissions from roles where tenant_id = $1 and key = $2")
        .bind(tenant)
        .bind(key)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_collaborator_role_says_the_assistant_where_the_company_left_its_words() {
    let database = fresh_database("assistant_wording_migration_test").await;
    database.migrate_up_to(BEFORE).await;
    let pool = database.pool.clone();

    let left = company_with(&pool, "laissee", "member", true, FORMER).await;
    let rewritten = "Nos collaborateurs : converser avec l’agent maison.";
    let own_words = company_with(&pool, "reecrite", "member", true, rewritten).await;
    let own_role = company_with(&pool, "propre", "member", false, FORMER).await;

    database.migrate_to_last().await;

    let granted = vec!["agent:use".to_string(), "memory:read".into()];
    let template = role_template("member").expect("a template").description;
    assert_eq!(
        role_of(&pool, left, "member").await,
        (template.to_string(), granted.clone())
    );
    assert_eq!(
        role_of(&pool, own_words, "member").await,
        (rewritten.to_string(), granted.clone())
    );
    // A role the company made, though its key and words are the platform's.
    assert_eq!(
        role_of(&pool, own_role, "member").await,
        (FORMER.to_string(), granted)
    );
    database.drop_database().await;
}
