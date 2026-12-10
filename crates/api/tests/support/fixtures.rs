//! What every test app shares: the test database (copied afresh for each
//! test file, ADR-263, its URLs for the application and owner roles), the
//! demo accounts' addresses and password, the web origin, and the week the
//! demo interventions are dated in.

use std::sync::{Mutex, OnceLock, PoisonError};

use chrono::{Days, Utc};
use mimorya_api::auth::credentials::hash_password;
use mimorya_connectors::demo_interventions::dates::{iso_date, monday_of};
use mimorya_core::demo;
use mimorya_db::testing::{TestDatabaseUrls, reset_test_database};
use serde_json::{Value, json};
use uuid::Uuid;

pub const PASSWORD: &str = "mot-de-passe-de-test";
pub const WEB_ORIGIN: &str = "http://localhost:3000";

static URLS: OnceLock<TestDatabaseUrls> = OnceLock::new();

/// The test file whose tests use the database now.
static IN_USE_BY: Mutex<Option<String>> = Mutex::new(None);

/// The owner role's URL, for what the application role may not write.
pub fn owner_url() -> &'static str {
    &urls().owner
}

/// The application role's URL (row-level security applies).
pub fn app_url() -> &'static str {
    &urls().app
}

/// The test database, reset when the tests of another file first use it: a
/// test binary holds a group of files (ADR-263), and each file's tests start
/// on a database of their own, as when each file was a binary. The
/// PostgreSQL tests run one at a time, a file's after one another.
pub(super) fn urls() -> &'static TestDatabaseUrls {
    let file = test_file();
    let mut in_use_by = IN_USE_BY.lock().unwrap_or_else(PoisonError::into_inner);
    let fresh = match (in_use_by.as_deref(), file.as_deref()) {
        (None, Some(_)) => true,
        // Said rather than guessed: the files would share one database.
        (None, None) => panic!(
            "the test database is first used on a thread that names no test: a test \
             uses it first from its own thread, which libtest names after the test, \
             its file's module first (ADR-263)"
        ),
        (Some(used), Some(file)) => used != file,
        // A thread that runs no test: one the running test started.
        (Some(_), None) => false,
    };
    if fresh {
        let urls = reset();
        URLS.get_or_init(|| urls);
        *in_use_by = Some(file.unwrap_or_default());
    }
    URLS.get().expect("reset above")
}

/// The file of the test running on this thread: libtest names a test's
/// thread after the test, its file's module first.
fn test_file() -> Option<String> {
    let thread = std::thread::current();
    let (file, _) = thread.name()?.split_once("::")?;
    Some(file.to_owned())
}

/// The accounts' password hash, computed once: hashing is slow unoptimized.
static PASSWORD_HASH: OnceLock<String> = OnceLock::new();

/// Resets the test database (in a dedicated runtime, so that each test keeps
/// its own).
fn reset() -> TestDatabaseUrls {
    let hash = PASSWORD_HASH
        .get_or_init(|| hash_password(PASSWORD).expect("password hash"))
        .clone();
    std::thread::spawn(move || {
        tokio::runtime::Runtime::new()
            .expect("runtime")
            .block_on(reset_test_database(Some(hash)))
            .expect("test database reset")
    })
    .join()
    .expect("setup thread")
}

pub fn email(user_id: Uuid) -> String {
    demo::users()
        .into_iter()
        .find(|u| u.id == user_id)
        .expect("demo user")
        .email
}

/// Monday to Friday of the current week, where the demo interventions are dated.
pub fn week() -> Value {
    let monday = monday_of(Utc::now().date_naive());
    json!({ "from": iso_date(monday), "to": iso_date(monday + Days::new(4)) })
}

pub fn next_monday() -> String {
    iso_date(monday_of(Utc::now().date_naive()) + Days::new(7))
}
