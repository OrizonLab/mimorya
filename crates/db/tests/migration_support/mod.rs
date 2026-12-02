//! What a test of a migration on data that already exists needs: a database
//! of its own, beside the shared one, migrated up to the migration before
//! the one it plays, then to the last.

use std::borrow::Cow;
use std::str::FromStr;

use mimorya_db::migrate::MIGRATOR;
use mimorya_db::testing::test_database_urls;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgConnectOptions;
use sqlx::{ConnectOptions, Connection, PgPool};

/// The test's own database, named after `suffix`, created afresh: its pool.
pub async fn fresh_database(suffix: &str) -> PgPool {
    let name = format!("{}_{suffix}", test_database_urls().database);
    let options = PgConnectOptions::from_str(&test_database_urls().owner).unwrap();
    let mut admin = options
        .clone()
        .database("postgres")
        .connect()
        .await
        .unwrap();
    for statement in [
        format!("drop database if exists \"{name}\" with (force)"),
        format!("create database \"{name}\""),
    ] {
        sqlx::query(&statement).execute(&mut admin).await.unwrap();
    }
    admin.close().await.unwrap();
    let url = options.database(&name).to_url_lossy().to_string();
    PgPool::connect(&url).await.unwrap()
}

/// The migrations up to `version`, included (fields `sqlx::migrate!` sets).
pub async fn migrate_up_to(pool: &PgPool, version: i64) {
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
    before.run(pool).await.unwrap();
}

/// Every migration, those after `version` included.
pub async fn migrate_to_last(pool: &PgPool) {
    MIGRATOR.run(pool).await.unwrap();
}
