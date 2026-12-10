//! Files joined to messages through the API (ADR-262), and what the
//! database keeps of them, read as an operator does.

use axum::http::StatusCode;
use uuid::Uuid;

use super::retention::owner;
use super::{Client, TestResponse};

/// The first bytes of a PNG of `width` by `height`, as its encoders write
/// them: its signature and its `IHDR` chunk; `padding` bytes after.
pub fn png(width: u32, height: u32, padding: usize) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(&13u32.to_be_bytes());
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    bytes.resize(bytes.len() + padding, 0);
    bytes
}

/// The URL joining a file named `name`.
pub fn join_url(name: &str) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    query.append_pair("name", name);
    format!("/attachments?{}", query.finish())
}

/// Joins `bytes` as the file `name`.
pub async fn join(client: &Client<'_>, name: &str, bytes: &[u8]) -> TestResponse {
    client
        .post_file(&join_url(name), bytes.to_vec(), "application/octet-stream")
        .await
}

/// Joins `bytes` as the file `name`, taken: its identifier.
pub async fn joined(client: &Client<'_>, name: &str, bytes: &[u8]) -> Uuid {
    let taken = join(client, name, bytes).await;
    assert_eq!(taken.status, StatusCode::CREATED, "{}", taken.text());
    taken.json()["attachment"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// The files kept of `person`, sent or not.
pub async fn kept_of(person: Uuid) -> i64 {
    let owner = owner().await;
    let count =
        sqlx::query_scalar("select count(*) from message_attachments where owner_user_id = $1")
            .bind(person)
            .fetch_one(&owner)
            .await
            .unwrap();
    owner.close().await;
    count
}

/// The message the file `id` was sent with, if any.
pub async fn sent_with(id: Uuid) -> Option<Uuid> {
    let owner = owner().await;
    let message = sqlx::query_scalar("select message_id from message_attachments where id = $1")
        .bind(id)
        .fetch_one(&owner)
        .await
        .unwrap();
    owner.close().await;
    message
}

/// Dates the file `id` `hours` ago.
pub async fn age(id: Uuid, hours: i32) {
    let owner = owner().await;
    sqlx::query(
        "update message_attachments set created_at = now() - make_interval(hours => $2) \
         where id = $1",
    )
    .bind(id)
    .bind(hours)
    .execute(&owner)
    .await
    .unwrap();
    owner.close().await;
}

/// The saved state of the run `id`, as kept.
pub async fn run_state(id: Uuid) -> serde_json::Value {
    let owner = owner().await;
    let state = sqlx::query_scalar("select state from agent_runs where id = $1")
        .bind(id)
        .fetch_one(&owner)
        .await
        .unwrap();
    owner.close().await;
    state
}

/// What the detection decided of the document `id`, as kept.
pub async fn screened(id: Uuid) -> Option<String> {
    let owner = owner().await;
    let screened = sqlx::query_scalar("select screened from message_attachments where id = $1")
        .bind(id)
        .fetch_one(&owner)
        .await
        .unwrap();
    owner.close().await;
    screened
}
