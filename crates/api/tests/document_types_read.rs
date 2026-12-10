//! The type a person set a document (ADR-213, D4), read by the agent
//! (ADR-254): `document_search` says each passage's document type and,
//! kept to a type, finds the documents set to it only, never one out of its
//! user's reach however it is typed; `document_read` says it too. Set by
//! the labels route, as a person sets it; a type its classification only
//! proposed counts for nothing.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::{tenant, unit, user};
use mimorya_db::repositories::document_labels::{LabelProposal, put_label_proposal};
use serde_json::{Value, json};
use support::document_search::{payload, tool_answer};
use support::documents::{Target, deposited};
use support::{Client, TestApi};
use uuid::Uuid;

/// `client` sets the document `id`, at its first version, to `kind`.
async fn typed(client: &Client<'_>, id: Uuid, kind: &str, sensitivity: &str) {
    let labels = json!({ "version": 1, "documentType": kind, "sensitivity": sensitivity });
    let set = client.put(&format!("/documents/{id}/labels"), labels).await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());
}

/// The documents of the passages `client`'s run finds for `input`, each
/// with the type it is said to be.
async fn found(api: &TestApi, client: &Client<'_>, input: Value) -> Vec<(Uuid, Value)> {
    let (answer, _) = tool_answer(api, client, "document_search", input).await;
    let hits = payload(&answer);
    let hits = hits.as_array().unwrap();
    let mut found: Vec<(Uuid, Value)> = (hits.iter())
        .map(|hit| {
            let id = hit["document"].as_str().unwrap().parse().unwrap();
            (id, hit["type"].clone())
        })
        .collect();
    found.sort_by_key(|(id, _)| *id);
    found.dedup();
    found
}

fn sorted(mut expected: Vec<(Uuid, Value)>) -> Vec<(Uuid, Value)> {
    expected.sort_by_key(|(id, _)| *id);
    expected
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_search_kept_to_a_type_finds_only_the_documents_set_to_it_within_reach() {
    let api = TestApi::start().await;
    let julien = api.sign_in(user::JULIEN).await;
    let nadia = api.sign_in(user::NADIA).await;
    let marc = api.sign_in(user::MARC).await;
    let lucas = api.sign_in(user::LUCAS).await;
    let north = || Target::unit(unit::TEAM_NORTH);
    let text = |text: &str| text.as_bytes().to_vec();
    let contract = text("Entretien annuel de la pompe Orvalis : 150 euros.");
    let contract = deposited(&julien, "Contrat Orvalis.md", north(), &contract).await;
    let quote = text("Remplacement de la pompe Orvalis : 4 000 euros.");
    let quote = deposited(&julien, "Devis Orvalis.md", north(), &quote).await;
    let notes = text("La pompe Orvalis du dépôt Nord est à revoir.");
    let notes = deposited(&julien, "Notes Orvalis.md", north(), &notes).await;
    // Contracts out of Lucas's reach: the South team's, and one above his
    // clearance.
    let south = text("Entretien de la pompe Orvalis du dépôt Sud.");
    let south_team = Target::unit(unit::TEAM_SOUTH);
    let south = deposited(&nadia, "Contrat Sud.md", south_team, &south).await;
    let priced = text("Pompe Orvalis : contrat à 900 euros.");
    let technical = Target::unit(unit::TECHNICAL).sensitive("confidential");
    let priced = deposited(&marc, "Contrat tarifé.md", technical, &priced).await;
    typed(&julien, contract, "contract", "internal").await;
    typed(&julien, quote, "quote", "internal").await;
    typed(&nadia, south, "contract", "internal").await;
    typed(&marc, priced, "contract", "confidential").await;
    // The notes only proposed as a contract, as their classification would.
    let mut tx = api.app.services.db.begin(tenant::ID).await.unwrap();
    let proposal = LabelProposal {
        document_id: notes,
        version: 1,
        document_type: Some("contract".into()),
        sensitivity: None,
        raised_from: None,
        engine: "jev".into(),
    };
    put_label_proposal(&mut tx, tenant::ID, &proposal)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    // Without a type, each passage says its document's, or none.
    let all = json!({ "query": "Orvalis", "limit": 10 });
    assert_eq!(
        found(&api, &lucas, all).await,
        sorted(vec![
            (contract, json!("contract")),
            (quote, json!("quote")),
            (notes, Value::Null),
        ])
    );
    // Kept to contracts: his team's only, never those out of his reach,
    // nor the notes only proposed as one.
    let contracts = json!({ "query": "Orvalis", "type": "contract", "limit": 10 });
    assert_eq!(
        found(&api, &lucas, contracts.clone()).await,
        [(contract, json!("contract"))]
    );
    // Marc, over the department and cleared to confidential: all three
    // contracts, still no other type.
    assert_eq!(
        found(&api, &marc, contracts).await,
        sorted(vec![
            (contract, json!("contract")),
            (south, json!("contract")),
            (priced, json!("contract")),
        ])
    );
    let letters = json!({ "query": "Orvalis", "type": "letter" });
    assert_eq!(found(&api, &lucas, letters).await, []);

    // A document read says its type, not one only proposed.
    let read = json!({ "document": quote });
    let (answer, _) = tool_answer(&api, &lucas, "document_read", read).await;
    assert_eq!(payload(&answer)["type"], "quote", "{answer}");
    let read = json!({ "document": notes });
    let (answer, _) = tool_answer(&api, &lucas, "document_read", read).await;
    assert_eq!(payload(&answer)["type"], Value::Null, "{answer}");
}
