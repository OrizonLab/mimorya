//! What a file joined to a message keeps to (ADR-262): refused for what it
//! is, nothing kept; sent with its owner's message alone, once; a message
//! of files alone says so and is titled by the first; a person keeps a
//! bounded number unsent, withdraws one, and the retention deletes one
//! never sent a day after; their export names them; a document the reader
//! fails on is refused, audited without its name, nothing kept.

use crate::support;

use axum::http::StatusCode;
use mimorya_agent::testing::ScriptedStep;
use mimorya_api::plugins::retention::apply_retention;
use mimorya_core::demo::user;
use serde_json::json;
use support::attachments::{age, join, joined, kept_of, png, sent_with};
use support::documents::audited;
use support::impostor::Impostor;
use support::queue::API;
use support::{Client, TestApi};
use uuid::Uuid;

async fn messages_url(client: &Client<'_>) -> (String, String) {
    let created = client.post("/conversations", json!({})).await.json();
    let id = created["conversation"]["id"].as_str().unwrap().to_owned();
    let url = format!("/conversations/{id}/messages");
    (id, url)
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_file_is_refused_for_what_it_is_and_nothing_is_kept() {
    let api = TestApi::start().await;
    let marc = api.sign_in(user::MARC).await;
    let before = kept_of(user::MARC).await;
    for (name, bytes, status, said) in [
        ("photo.heic", b"....ftypheic".to_vec(), 415, "HEIC"),
        ("outil.exe", b"MZ".to_vec(), 415, "ne se joint pas"),
        (
            "faux.png",
            b"<html><script>".to_vec(),
            415,
            "ne correspond pas",
        ),
        ("photo.txt", png(10, 10, 0), 415, "ne correspond pas"),
        ("lourde.png", png(10, 10, 4_000_000), 413, "3,75 Mo"),
        ("large.png", png(9_000, 10, 0), 422, "8\u{a0}000 pixels"),
        ("vide.png", png(0, 10, 0), 422, "illisible"),
    ] {
        let refused = join(&marc, name, &bytes).await;
        assert_eq!(
            refused.status.as_u16(),
            status,
            "{name}: {}",
            refused.text()
        );
        assert!(
            refused.error_message().contains(said),
            "{name}: {}",
            refused.text()
        );
    }
    // Its query string is as strict as a body.
    for query in ["name=a.png&folder=x", "", "name="] {
        let refused = marc
            .post_file(&format!("/attachments?{query}"), png(1, 1, 0), "image/png")
            .await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{query}");
    }
    assert_eq!(kept_of(user::MARC).await, before);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_file_goes_with_its_owner_s_message_once() {
    let api = TestApi::start().await;
    let marc = api.sign_in(user::MARC).await;
    let julien = api.sign_in(user::JULIEN).await;
    let (id, url) = messages_url(&marc).await;
    // Another's file: as if gone, nothing sent.
    let theirs = joined(&julien, "sien.png", &png(4, 4, 0)).await;
    let refused = marc
        .post(
            &url,
            json!({ "content": "Regarde", "attachmentIds": [theirs] }),
        )
        .await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND, "{}", refused.text());
    assert!(refused.error_message().contains("n’est plus disponible"));
    assert_eq!(sent_with(theirs).await, None);
    let detail = marc.get(&format!("/conversations/{id}")).await.json();
    assert_eq!(detail["messages"].as_array().unwrap().len(), 0);

    // Twice, more than five, or no words nor files: refused.
    let mine = joined(&marc, "plan.png", &png(4, 4, 0)).await;
    let twice = json!({ "content": "", "attachmentIds": [mine, mine] });
    assert_eq!(marc.post(&url, twice).await.status, StatusCode::BAD_REQUEST);
    let six = json!({ "content": "x", "attachmentIds": [mine, mine, mine, mine, mine, mine] });
    assert_eq!(marc.post(&url, six).await.status, StatusCode::BAD_REQUEST);
    let empty = marc.post(&url, json!({ "content": "  " })).await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);
    assert_eq!(
        empty.error_message(),
        "Écrivez un message ou joignez un fichier."
    );

    // Files alone: the message says so, the conversation takes the first's name.
    api.script(vec![ScriptedStep::text("Bien reçu.")]);
    let alone = marc
        .post(&url, json!({ "content": "", "attachmentIds": [mine] }))
        .await;
    assert_eq!(alone.status, StatusCode::ACCEPTED, "{}", alone.text());
    api.idle().await;
    let detail = marc.get(&format!("/conversations/{id}")).await.json();
    assert_eq!(detail["messages"][0]["content"], "Voici le fichier joint.");
    assert_eq!(detail["conversation"]["title"], "plan.png");
    // Sent once: not again.
    let again = marc
        .post(&url, json!({ "content": "Et ça", "attachmentIds": [mine] }))
        .await;
    assert_eq!(again.status, StatusCode::NOT_FOUND, "{}", again.text());

    // The export names the files of each message.
    let export = marc.get("/account/export").await.json();
    let conversation = export["conversations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == json!(id))
        .expect("the conversation exported");
    assert_eq!(
        conversation["messages"][0]["attachments"],
        json!([{ "fileName": "plan.png", "kind": "png", "byteSize": 33 }])
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn unsent_files_are_bounded_withdrawn_and_deleted_after_a_day() {
    let api = TestApi::start_with(API).await;
    let lea = api.sign_in(user::LEA).await;
    let mut ids: Vec<Uuid> = Vec::new();
    for n in 0..20 {
        ids.push(joined(&lea, &format!("photo-{n}.png"), &png(2, 2, 0)).await);
    }
    let beyond = join(&lea, "une-de-trop.png", &png(2, 2, 0)).await;
    assert_eq!(beyond.status, StatusCode::CONFLICT, "{}", beyond.text());
    assert!(beyond.error_message().contains("retirez-en un"));

    // Withdrawn by its owner, once.
    let withdrawal = format!("/attachments/{}", ids[0]);
    assert_eq!(lea.delete(&withdrawal).await.status, StatusCode::OK);
    assert_eq!(lea.delete(&withdrawal).await.status, StatusCode::NOT_FOUND);

    // Never sent, it goes after a day; the others stay.
    age(ids[1], 25).await;
    age(ids[2], 23).await;
    let retained = apply_retention(&api.app.services.db, None)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(retained.unsent_attachments, 1);
    assert_eq!(kept_of(user::LEA).await, 18);
    let gone = lea.get(&format!("/attachments/{}/file", ids[1])).await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_document_the_reader_fails_on_is_refused_audited() {
    let failing = Impostor::new("exit 3");
    let program = failing.program().display().to_string();
    let api = TestApi::start_with(&[("MIMORYA_EXTRACTOR", &program)]).await;
    let marc = api.sign_in(user::MARC).await;
    let before = kept_of(user::MARC).await;
    let refused = join(&marc, "releve-confidentiel.md", b"Pression : 0,4 bar").await;
    assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        refused.error_message().contains("illisible"),
        "{}",
        refused.text()
    );
    assert_eq!(kept_of(user::MARC).await, before);
    let rejected = audited(&api, "attachment.rejected").await;
    let (resource, metadata) = rejected.last().expect("audited");
    assert_eq!(*resource, None);
    assert_eq!(*metadata, json!({ "kind": "markdown", "bytes": 18 }));
    let mut tx = api
        .app
        .services
        .db
        .begin(mimorya_core::demo::tenant::ID)
        .await
        .unwrap();
    let entry: (String, Option<String>, String) = sqlx::query_as(
        "select outcome, reason, metadata::text from audit_log \
         where action = 'attachment.rejected' order by id desc limit 1",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert_eq!(
        (entry.0.as_str(), entry.1.as_deref()),
        ("failure", Some("reader_failed"))
    );
    // Never its name.
    assert!(!entry.2.contains("confidentiel"), "{}", entry.2);
}
