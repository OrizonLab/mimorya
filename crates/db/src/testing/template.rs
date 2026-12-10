//! The database every test reset copies (ADR-263): migrated and seeded once,
//! then copied by `create database … template`, a fraction of a second,
//! where migrating and seeding each test database took about three.
//!
//! It is made again when what it is made of changes (its key, `build.rs`:
//! the migrations, this crate's sources and the core's), when it is older than
//! a few minutes, or from another day: the rows the seed dates stay as recent
//! as a database seeded for the test. Its key and the time it was made are its
//! comment. Making and copying it happen under one advisory lock, so that two
//! test processes never make it together nor copy it while it is made.

use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::{TestDatabaseUrls, drop_database, seed_test_companies, with_database};
use crate::client::{Database, PoolOptions};
use crate::migrate::run_migrations;

/// What the template is made of (`build.rs`).
const KEY: &str = env!("MIMORYA_TEST_TEMPLATE_KEY");

/// How long one template is copied before it is made again.
const LIFETIME: Duration = Duration::from_secs(5 * 60);

/// The lock held while the template is made or copied, on the `postgres`
/// database, where every test process takes it.
const LOCK: i64 = 0x6d69_6d6f_7279_6101;

/// The password hash the template's accounts hold, which a reset replaces
/// with the one it is given (`set_password_hash`).
pub(super) const PASSWORD_HASH: &str = "mimorya-test-template-password-hash";

/// Holds the lock on `conn` (a connection to the `postgres` database) until
/// `release`.
pub(super) async fn lock(conn: &mut PgConnection) -> anyhow::Result<()> {
    sqlx::query("select pg_advisory_lock($1)")
        .bind(LOCK)
        .execute(conn)
        .await?;
    Ok(())
}

pub(super) async fn release(conn: &mut PgConnection) -> anyhow::Result<()> {
    sqlx::query("select pg_advisory_unlock($1)")
        .bind(LOCK)
        .execute(conn)
        .await?;
    Ok(())
}

/// The template's name, made first if it is missing or stale. The lock must
/// be held on `conn`.
pub(super) async fn ready(
    conn: &mut PgConnection,
    urls: &TestDatabaseUrls,
) -> anyhow::Result<String> {
    let name = format!("{}_template", urls.database);
    let comment: Option<Option<String>> = sqlx::query_scalar(
        "select shobj_description(oid, 'pg_database') from pg_database where datname = $1",
    )
    .bind(&name)
    .fetch_optional(&mut *conn)
    .await?;
    if comment
        .flatten()
        .is_some_and(|comment| current(&comment, Utc::now()))
    {
        return Ok(name);
    }
    drop_database(conn, &name).await?;
    sqlx::query(&format!("create database \"{name}\""))
        .execute(&mut *conn)
        .await?;
    let made = Utc::now();
    let url = with_database(&urls.owner, &name)?;
    run_migrations(&url).await?;
    let db = Database::connect(
        &url,
        PoolOptions {
            max_connections: 2,
            application_name: "mimorya-test-template",
        },
    )
    .await?;
    let seeded = seed_test_companies(&db, Some(PASSWORD_HASH.to_owned())).await;
    db.close().await;
    seeded?;
    sqlx::query(&format!(
        "comment on database \"{name}\" is '{}'",
        comment_of(made)
    ))
    .execute(&mut *conn)
    .await?;
    Ok(name)
}

fn comment_of(made: DateTime<Utc>) -> String {
    format!("{KEY} {}", made.timestamp())
}

/// Whether a template whose comment is `comment` may still be copied at `now`.
fn current(comment: &str, now: DateTime<Utc>) -> bool {
    let Some((key, made)) = comment.split_once(' ') else {
        return false;
    };
    let Some(made) = made
        .parse()
        .ok()
        .and_then(|made| DateTime::from_timestamp(made, 0))
    else {
        return false;
    };
    key == KEY
        && made <= now
        && (now - made).to_std().is_ok_and(|age| age < LIFETIME)
        && made.date_naive() == now.date_naive()
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at(hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, hour, minute, 0).unwrap()
    }

    #[test]
    fn a_recent_template_of_the_same_sources_is_copied() {
        assert!(current(&comment_of(at(10, 0)), at(10, 4)));
    }

    #[test]
    fn an_old_template_is_made_again() {
        assert!(!current(&comment_of(at(10, 0)), at(10, 5)));
    }

    #[test]
    fn a_template_of_another_day_is_made_again() {
        let late = Utc.with_ymd_and_hms(2026, 12, 9, 23, 59, 0).unwrap();
        assert!(!current(&comment_of(late), at(0, 1)));
    }

    #[test]
    fn a_template_of_other_sources_is_made_again() {
        let other = format!("other-key {}", at(10, 0).timestamp());
        assert!(!current(&other, at(10, 1)));
    }

    #[test]
    fn a_template_from_the_future_or_unreadable_is_made_again() {
        assert!(!current(&comment_of(at(10, 5)), at(10, 0)));
        assert!(!current("", at(10, 0)));
        assert!(!current(&format!("{KEY} soon"), at(10, 0)));
    }
}
