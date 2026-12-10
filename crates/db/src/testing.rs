//! Helpers for integration tests that need a real PostgreSQL database. The
//! test database is dropped and copied afresh from a template migrated and
//! seeded once (`template.rs`, ADR-263) by `reset_test_database()`.

mod template;

use std::str::FromStr;
use std::time::Duration;

use mimorya_core::model_supply::DEFAULT_MONTHLY_CAP_MICROS;
use serde_json::json;
use sqlx::postgres::PgConnectOptions;
use sqlx::{ConnectOptions, Connection, PgConnection};
use uuid::Uuid;

use crate::client::Database;
use crate::seed::{SeedOptions, seed_demo_tenant};

#[derive(Debug, Clone)]
pub struct TestDatabaseUrls {
    /// Owner role (migrations, seed).
    pub owner: String,
    /// Application role (row-level security applies).
    pub app: String,
    pub database: String,
}

pub fn test_database_urls() -> TestDatabaseUrls {
    let owner = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://mimorya:mimorya@localhost:5432/mimorya_test".into());
    let app = std::env::var("TEST_DATABASE_APP_URL").unwrap_or_else(|_| {
        "postgres://mimorya_app:mimorya_app@localhost:5432/mimorya_test".into()
    });
    let options = PgConnectOptions::from_str(&owner).expect("valid TEST_DATABASE_URL");
    let database = options.get_database().unwrap_or_default().to_string();
    assert!(
        database.ends_with("_test"),
        "Refusing to reset \"{database}\": test database names must end with _test"
    );
    TestDatabaseUrls {
        owner,
        app,
        database,
    }
}

/// How long to wait for the sessions of a previous test binary to end.
const DROP_ATTEMPTS: u32 = 100;
const DROP_RETRY_DELAY: Duration = Duration::from_millis(100);

/// Drops the test database. `WITH (FORCE)` cannot terminate the sessions of
/// another role unless the owner is a superuser (or has `pg_signal_backend`):
/// the sessions a finished test binary left behind are then waited for.
async fn drop_database(conn: &mut PgConnection, database: &str) -> anyhow::Result<()> {
    let statement = format!("drop database if exists \"{database}\" with (force)");
    let mut attempt = 1;
    loop {
        match sqlx::query(&statement).execute(&mut *conn).await {
            Ok(_) => return Ok(()),
            Err(_) if attempt < DROP_ATTEMPTS => {
                attempt += 1;
                tokio::time::sleep(DROP_RETRY_DELAY).await;
            }
            Err(error) => return Err(error.into()),
        }
    }
}

/// A second, unrelated tenant used by isolation tests.
pub const OTHER_TENANT_ID: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_000f_0001);
pub const OTHER_USER_ID: Uuid = Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_000f_0002);

/// Drops the test database and copies it afresh from the template: the
/// migrations applied, the demonstration company seeded, and another one
/// beside it for the isolation tests. Its accounts hold `password_hash`.
pub async fn reset_test_database(
    password_hash: Option<String>,
) -> anyhow::Result<TestDatabaseUrls> {
    let urls = test_database_urls();
    let admin = PgConnectOptions::from_str(&urls.owner)?.database("postgres");
    let mut conn = admin.connect().await?;
    template::lock(&mut conn).await?;
    let copied = copy_template(&mut conn, &urls).await;
    let released = template::release(&mut conn).await;
    conn.close().await?;
    copied?;
    released?;
    set_password_hash(&urls, password_hash).await?;
    Ok(urls)
}

async fn copy_template(conn: &mut PgConnection, urls: &TestDatabaseUrls) -> anyhow::Result<()> {
    let template = template::ready(conn, urls).await?;
    drop_database(conn, &urls.database).await?;
    sqlx::query(&format!(
        "create database \"{}\" template \"{template}\"",
        urls.database
    ))
    .execute(conn)
    .await?;
    Ok(())
}

/// Gives the accounts the template seeded `password_hash`, where the seed
/// would have put it.
async fn set_password_hash(
    urls: &TestDatabaseUrls,
    password_hash: Option<String>,
) -> anyhow::Result<()> {
    let mut conn = PgConnectOptions::from_str(&urls.owner)?.connect().await?;
    let set = sqlx::query("update users set password_hash = $1 where password_hash = $2")
        .bind(password_hash)
        .bind(template::PASSWORD_HASH)
        .execute(&mut conn)
        .await?;
    conn.close().await?;
    anyhow::ensure!(
        set.rows_affected() > 0,
        "no seeded account took the password"
    );
    Ok(())
}

/// What a test database holds once migrated: the demonstration company and
/// another one, their accounts holding `password_hash`.
async fn seed_test_companies(db: &Database, password_hash: Option<String>) -> anyhow::Result<()> {
    seed_demo_tenant(
        db,
        &SeedOptions {
            password_hash: password_hash.clone(),
            reset: false,
        },
    )
    .await?;

    let mut tx = db.begin(OTHER_TENANT_ID).await?;
    sqlx::query(
        "insert into tenants (id, slug, name) values ($1, 'autre-entreprise', 'Autre entreprise')",
    )
    .bind(OTHER_TENANT_ID)
    .execute(&mut *tx)
    .await?;
    // On the platform's model, as the companies the migration kept on it
    // (ADR-208).
    sqlx::query(
        "insert into tenant_model_supply (tenant_id, formula, monthly_cap_micros) \
         values ($1, 'capped', $2)",
    )
    .bind(OTHER_TENANT_ID)
    .bind(DEFAULT_MONTHLY_CAP_MICROS)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "insert into users (id, tenant_id, email, display_name, password_hash) \
         values ($1, $2, 'contact@autre-entreprise.example', 'Contact Autre', $3)",
    )
    .bind(OTHER_USER_ID)
    .bind(OTHER_TENANT_ID)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "insert into memory_items (tenant_id, scope, kind, title, content, source) \
         values ($1, 'tenant', 'fact', 'Secret commercial', $2, $3)",
    )
    .bind(OTHER_TENANT_ID)
    .bind("Tarif confidentiel négocié avec le client Alpha : 42 € / heure.")
    .bind(json!({ "type": "manual" }))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// `url` naming `database` instead: the path of a PostgreSQL URL is its
/// database.
fn with_database(url: &str, database: &str) -> anyhow::Result<String> {
    let (base, query) = match url.split_once('?') {
        Some((base, query)) => (base, Some(query)),
        None => (url, None),
    };
    let authority = base.find("://").map(|at| at + 3);
    let path = authority.and_then(|from| base[from..].find('/').map(|at| from + at));
    let path = path.ok_or_else(|| anyhow::anyhow!("a PostgreSQL URL naming its database"))?;
    let mut named = format!("{}/{database}", &base[..path]);
    if let Some(query) = query {
        named.push('?');
        named.push_str(query);
    }
    Ok(named)
}

#[cfg(test)]
mod tests {
    use super::with_database;

    #[test]
    fn a_url_names_another_database() {
        assert_eq!(
            with_database("postgres://u:p@localhost:5432/mimorya_test", "other").unwrap(),
            "postgres://u:p@localhost:5432/other"
        );
        assert_eq!(
            with_database("postgres://u:p@db/mimorya_test?sslmode=disable", "other").unwrap(),
            "postgres://u:p@db/other?sslmode=disable"
        );
        assert!(with_database("not a url", "other").is_err());
    }
}
