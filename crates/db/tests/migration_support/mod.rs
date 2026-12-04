//! What a test of a migration on data that already exists needs: a database
//! of its own, beside the shared one, migrated up to the migration before
//! the one it plays, then to the last (or to its own, when a later one
//! changes what it checks), and dropped once the test is over.

use std::borrow::Cow;
use std::str::FromStr;

use mimorya_db::migrate::MIGRATOR;
use mimorya_db::testing::test_database_urls;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgConnectOptions;
use sqlx::{ConnectOptions, Connection, PgPool};

/// The test's own database: its pool, and its name to drop it.
pub struct OwnDatabase {
    pub pool: PgPool,
    name: String,
}

/// Runs each statement on the server's `postgres` database.
async fn on_server(statements: &[String]) {
    let options = PgConnectOptions::from_str(&test_database_urls().owner).unwrap();
    let mut admin = options.database("postgres").connect().await.unwrap();
    for statement in statements {
        sqlx::query(statement).execute(&mut admin).await.unwrap();
    }
    admin.close().await.unwrap();
}

/// The test's own database, named after `suffix`, created afresh.
pub async fn fresh_database(suffix: &str) -> OwnDatabase {
    let name = format!("{}_{suffix}", test_database_urls().database);
    on_server(&[
        format!("drop database if exists \"{name}\" with (force)"),
        format!("create database \"{name}\""),
    ])
    .await;
    let options = PgConnectOptions::from_str(&test_database_urls().owner).unwrap();
    let url = options.database(&name).to_url_lossy().to_string();
    OwnDatabase {
        pool: PgPool::connect(&url).await.unwrap(),
        name,
    }
}

impl OwnDatabase {
    /// The migrations up to `version`, included (fields `sqlx::migrate!` sets).
    pub async fn migrate_up_to(&self, version: i64) {
        let before = Migrator {
            migrations: Cow::Owned(
                MIGRATOR
                    .migrations
                    .iter()
                    .filter(|m| m.version <= version)
                    .cloned()
                    .collect(),
            ),
            ..Migrator::DEFAULT
        };
        before.run(&self.pool).await.unwrap();
    }

    /// Every migration, those after the version it was migrated up to included.
    #[allow(dead_code)] // a test whose migration a later one changes stops at its own
    pub async fn migrate_to_last(&self) {
        MIGRATOR.run(&self.pool).await.unwrap();
    }

    /// Closes the pool and drops the database: nothing is left behind.
    pub async fn drop_database(self) {
        self.pool.close().await;
        on_server(&[format!(
            "drop database if exists \"{}\" with (force)",
            self.name
        )])
        .await;
    }
}
