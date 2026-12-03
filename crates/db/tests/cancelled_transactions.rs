//! A transaction whose opening is cancelled (a request dropped when its
//! browser went elsewhere) leaves nothing open on the pooled connection: the
//! next to take it, a snapshot included, starts a transaction of its own.
//! sqlx 0.8 left a `BEGIN` cancelled mid-flight open there, unknown to it,
//! and a snapshot opened on it later failed for good.

mod support;

use std::future::{Future, poll_fn};
use std::task::Poll;

use mimorya_db::{Database, PoolOptions};
use uuid::Uuid;

/// One connection: whatever a cancellation leaves, the next use meets it.
async fn one_connection() -> Database {
    Database::connect(
        &support::urls(|_| {}).app,
        PoolOptions {
            max_connections: 1,
            application_name: "mimorya-test",
        },
    )
    .await
    .expect("test database connection")
}

/// Polls `opening` at most `polls` times, letting the connection move on in
/// between, then drops it, finished or not.
async fn cancel_after<F: Future>(opening: F, polls: usize) {
    let mut opening = std::pin::pin!(opening);
    for _ in 0..polls {
        let done = poll_fn(|cx| Poll::Ready(opening.as_mut().poll(cx).is_ready())).await;
        if done {
            return;
        }
        tokio::task::yield_now().await;
    }
}

/// Whether two reads in a row, outside any transaction, share one: they do
/// in a transaction left open on the connection.
async fn share_a_transaction(db: &Database) -> bool {
    let mut ids = Vec::new();
    for _ in 0..2 {
        let id: i64 = sqlx::query_scalar("select txid_current()")
            .fetch_one(db.pool())
            .await
            .unwrap();
        ids.push(id);
    }
    ids[0] == ids[1]
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_cancelled_opening_leaves_no_transaction_behind() {
    let db = one_connection().await;
    let tenant = Uuid::new_v4();
    for polls in 1..=60 {
        for snapshot in [false, true] {
            if snapshot {
                cancel_after(db.begin_snapshot(tenant), polls).await;
            } else {
                cancel_after(db.begin(tenant), polls).await;
            }
            // Two reads outside any transaction are two transactions…
            assert!(
                !share_a_transaction(&db).await,
                "cancelled after {polls} polls (snapshot: {snapshot}): a transaction is left open"
            );
            // … and a snapshot after it begins (refused on a transaction left
            // open: « SET TRANSACTION ISOLATION LEVEL must be called before
            // any query »).
            db.begin_snapshot(tenant).await.unwrap_or_else(|error| {
                panic!("cancelled after {polls} polls (snapshot: {snapshot}): {error}")
            });
        }
    }
}
