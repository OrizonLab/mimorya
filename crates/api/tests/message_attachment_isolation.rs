//! Whose a file joined to a message is (ADR-262): its owner's alone, before
//! it is sent as after. Another person of the company, or the administrator
//! of another, can neither withdraw, download nor send it: as if gone, and
//! it stays its owner's to send. A join waits for another of its person's
//! under way, and keeps to the bound it leaves.

use crate::support;

use std::time::Duration;

use axum::http::StatusCode;
use mimorya_agent::testing::ScriptedStep;
use mimorya_core::attachments::limits::MAX_UNSENT;
use mimorya_core::demo::{tenant, user};
use mimorya_db::repositories::message_attachments::{
    NewAttachment, insert_attachment, lock_unsent,
};
use serde_json::json;
use support::accounts::{INVITED_PASSWORD, accept};
use support::attachments::{join, joined, kept_of, png, sent_with};
use support::companies::{create, supplied};
use support::{Client, TestApi};
use uuid::Uuid;

/// A new conversation of `client`: the URL its messages are sent to.
async fn messages_url(client: &Client<'_>) -> String {
    let created = client.post("/conversations", json!({})).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text());
    let id = created.json()["conversation"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    format!("/conversations/{id}/messages")
}

/// What `intruder` can do with the unsent file `id`: nothing, as if gone.
async fn assert_out_of_reach(intruder: &Client<'_>, id: Uuid) {
    let withdrawn = intruder.delete(&format!("/attachments/{id}")).await;
    assert_eq!(
        withdrawn.status,
        StatusCode::NOT_FOUND,
        "{}",
        withdrawn.text()
    );
    let read = intruder.get(&format!("/attachments/{id}/file")).await;
    assert_eq!(read.status, StatusCode::NOT_FOUND, "{}", read.text());
    let url = messages_url(intruder).await;
    let sent = intruder
        .post(&url, json!({ "content": "Regarde", "attachmentIds": [id] }))
        .await;
    assert_eq!(sent.status, StatusCode::NOT_FOUND, "{}", sent.text());
    assert_eq!(sent_with(id).await, None);
}

/// The file `id` of Marc's, still his: downloaded, then sent by him.
async fn assert_still_his(api: &TestApi, marc: &Client<'_>, id: Uuid) {
    let read = marc.get(&format!("/attachments/{id}/file")).await;
    assert_eq!(read.status, StatusCode::OK, "{}", read.text());
    api.script(vec![ScriptedStep::text("Bien reçu.")]);
    let url = messages_url(marc).await;
    let sent = marc
        .post(&url, json!({ "content": "", "attachmentIds": [id] }))
        .await;
    assert_eq!(sent.status, StatusCode::ACCEPTED, "{}", sent.text());
    api.idle().await;
    assert!(sent_with(id).await.is_some());
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn another_person_of_the_company_cannot_touch_an_unsent_file() {
    let api = TestApi::start().await;
    let marc = api.sign_in(user::MARC).await;
    let julien = api.sign_in(user::JULIEN).await;
    let before = kept_of(user::MARC).await;
    let his = joined(&marc, "releve.png", &png(4, 4, 0)).await;

    assert_out_of_reach(&julien, his).await;
    assert_eq!(kept_of(user::MARC).await, before + 1);
    assert_still_his(&api, &marc, his).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_administrator_of_another_company_cannot_touch_an_unsent_file() {
    let api = TestApi::start().await;
    let slug = "pieces-jointes-acme";
    let address = "jeanne.martin@pieces-jointes-acme.example";
    let company = create(&api, slug, address).await;
    // Supplied a model, her company could answer the message she sends.
    supplied(slug).await;
    let accepted = accept(&api, &company.invitation.link, INVITED_PASSWORD).await;
    assert_eq!(accepted.status, StatusCode::OK, "{}", accepted.text());
    let jeanne = api.sign_in_with(address, INVITED_PASSWORD).await;
    let marc = api.sign_in(user::MARC).await;
    let his = joined(&marc, "releve.png", &png(4, 4, 0)).await;
    // Her own she joins as anyone does.
    let hers = join(&jeanne, "sien.png", &png(4, 4, 0)).await;
    assert_eq!(hers.status, StatusCode::CREATED, "{}", hers.text());

    assert_out_of_reach(&jeanne, his).await;
    assert_still_his(&api, &marc, his).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_join_waits_for_one_under_way_and_keeps_to_the_bound() {
    let api = TestApi::start().await;
    let lea = api.sign_in(user::LEA).await;
    let already = kept_of(user::LEA).await;
    for n in already..MAX_UNSENT - 1 {
        joined(&lea, &format!("photo-{n}.png"), &png(2, 2, 0)).await;
    }
    // A join under way takes the last place, under Léa's lock...
    let mut under_way = api.app.services.db.begin(tenant::ID).await.unwrap();
    assert_eq!(
        lock_unsent(&mut under_way, user::LEA).await.unwrap(),
        MAX_UNSENT - 1
    );
    let photo = png(2, 2, 0);
    let last = NewAttachment {
        tenant_id: tenant::ID,
        owner_user_id: user::LEA,
        file_name: "derniere.png",
        kind: "png",
        page_count: None,
        image_size: Some((2, 2)),
        text: None,
        content: &photo,
    };
    insert_attachment(&mut under_way, last).await.unwrap();
    // ...the next one waits for it, counting what it kept: refused.
    let next = join(&lea, "une-de-trop.png", &photo);
    tokio::pin!(next);
    let waited = tokio::time::timeout(Duration::from_millis(500), &mut next).await;
    assert!(waited.is_err(), "a join went on beside one under way");
    under_way.commit().await.unwrap();
    let refused = next.await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert_eq!(kept_of(user::LEA).await, MAX_UNSENT);
}
