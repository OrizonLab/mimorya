//! The files a company keeps joined to messages, sent or not, hold no more
//! bytes than its quota (ADR-262, `MIMORYA_ATTACHMENT_QUOTA_MB`): a file
//! beyond is refused whoever joins it, a sent one still counting and a
//! withdrawn one no longer; two joined at once by two people of the company
//! count each other, under its lock.

use crate::support;

use std::time::Duration;

use axum::http::StatusCode;
use mimorya_agent::testing::ScriptedStep;
use mimorya_core::demo::{tenant, user};
use mimorya_db::repositories::message_attachments::{
    NewAttachment, insert_attachment, lock_attachment_quota,
};
use serde_json::json;
use support::TestApi;
use support::attachments::{join, joined, png};
use support::retention::owner;

/// The quota the tests set, in megabytes and in bytes.
const QUOTA: &[(&str, &str)] = &[("MIMORYA_ATTACHMENT_QUOTA_MB", "1")];
const QUOTA_BYTES: usize = 1024 * 1024;
/// The bytes of a PNG before its padding (`png`).
const PNG_HEADER: usize = 33;

/// The bytes the company's files hold, as kept.
async fn company_bytes() -> usize {
    let owner = owner().await;
    let bytes: i64 = sqlx::query_scalar(
        "select coalesce(sum(byte_size), 0)::bigint from message_attachments \
         where tenant_id = $1",
    )
    .bind(tenant::ID)
    .fetch_one(&owner)
    .await
    .unwrap();
    owner.close().await;
    usize::try_from(bytes).unwrap()
}

/// A PNG of `bytes` bytes.
fn photo(bytes: usize) -> Vec<u8> {
    png(2, 2, bytes - PNG_HEADER)
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_file_beyond_the_company_s_quota_is_refused_whoever_joins_it() {
    let api = TestApi::start_with(QUOTA).await;
    let (lea, marc) = (api.sign_in(user::LEA).await, api.sign_in(user::MARC).await);
    let free = QUOTA_BYTES - company_bytes().await;
    let half = free / 2;

    // Léa's file takes half of what is left, Marc's sent one nearly all the rest.
    let hers = joined(&lea, "chantier.png", &photo(half)).await;
    let his = joined(&marc, "panne.png", &photo(free - half - 100)).await;
    let created = marc.post("/conversations", json!({})).await.json();
    let url = format!(
        "/conversations/{}/messages",
        created["conversation"]["id"].as_str().unwrap()
    );
    api.script(vec![ScriptedStep::text("Bien reçu.")]);
    let sent = marc
        .post(&url, json!({ "content": "", "attachmentIds": [his] }))
        .await;
    assert_eq!(sent.status, StatusCode::ACCEPTED, "{}", sent.text());
    api.idle().await;

    // Beyond the quota, refused, whoever joins it; within, taken.
    for client in [&lea, &marc] {
        let beyond = join(client, "de-trop.png", &photo(200)).await;
        assert_eq!(beyond.status, StatusCode::CONFLICT, "{}", beyond.text());
        assert_eq!(
            beyond.error_message(),
            "Les fichiers joints aux conversations de votre entreprise occupent déjà tout \
             l’espace prévu (1 Mo). Retirez vos fichiers non envoyés, ou prévenez votre \
             administrateur."
        );
    }
    let within = joined(&marc, "petite.png", &photo(100)).await;
    assert_eq!(company_bytes().await, QUOTA_BYTES);

    // A withdrawn file no longer counts: the place it held is taken again.
    for (client, id) in [(&lea, hers), (&marc, within)] {
        let withdrawn = client.delete(&format!("/attachments/{id}")).await;
        assert_eq!(withdrawn.status, StatusCode::OK);
    }
    let again = joined(&lea, "chantier.png", &photo(half)).await;
    let withdrawn = lea.delete(&format!("/attachments/{again}")).await;
    assert_eq!(withdrawn.status, StatusCode::OK);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn two_files_joined_at_once_by_two_people_count_each_other() {
    let api = TestApi::start_with(QUOTA).await;
    let (lea, marc) = (api.sign_in(user::LEA).await, api.sign_in(user::MARC).await);
    let free = QUOTA_BYTES - company_bytes().await;
    assert!(free > 1000, "the company's quota left room");
    // Léa's join under way takes nearly all that is left, under the company's
    // lock...
    let mut under_way = api.app.services.db.begin(tenant::ID).await.unwrap();
    let kept = lock_attachment_quota(&mut under_way, tenant::ID)
        .await
        .unwrap();
    assert_eq!(usize::try_from(kept).unwrap(), QUOTA_BYTES - free);
    let hers = photo(free - 100);
    let last = NewAttachment {
        tenant_id: tenant::ID,
        owner_user_id: user::LEA,
        file_name: "chantier.png",
        kind: "png",
        page_count: None,
        image_size: Some((2, 2)),
        text: None,
        content: &hers,
    };
    let id = insert_attachment(&mut under_way, last).await.unwrap();
    // ...Marc's waits for it, counting what it kept: refused.
    let his = photo(200);
    let next = join(&marc, "panne.png", &his);
    tokio::pin!(next);
    let waited = tokio::time::timeout(Duration::from_millis(500), &mut next).await;
    assert!(waited.is_err(), "a join went on beside one under way");
    under_way.commit().await.unwrap();
    let refused = next.await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert_eq!(company_bytes().await, QUOTA_BYTES - 100);

    let withdrawn = lea.delete(&format!("/attachments/{id}")).await;
    assert_eq!(withdrawn.status, StatusCode::OK);
}
