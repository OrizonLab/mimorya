//! A document search kept to a type (ADR-254): by meaning as by words, only
//! the documents set to that type are ranked, and only among those the
//! reader may read. Each test leaves its transaction uncommitted: it is
//! rolled back.

mod support;

use mimorya_core::authz::Actor;
use mimorya_core::demo::{self, tenant, unit, user};
use mimorya_core::documents::{DocumentSpace, Passage, document_read_filter};
use mimorya_db::repositories::document_embeddings::{
    clear_passage_embeddings, store_passage_embedding,
};
use mimorya_db::repositories::document_search::search_documents;
use mimorya_db::repositories::documents::{NewDocument, insert_document, insert_passages};
use mimorya_db::repositories::memory::Meaning;
use mimorya_db::{Database, TenantTx};
use uuid::Uuid;

const MODEL: &str = "bge-m3";
const CHARTER: &str = "Charte qualité des interventions";
const PROCEDURE: &str = "Entretien annuel d’une chaudière fioul";
const SOUTH: &str = "Fiche Sud";

async fn app() -> Database {
    support::connect(&support::urls(|_| {}).app).await
}

/// A unit vector along `axis`.
fn axis(axis: usize) -> Vec<f32> {
    let mut vector = vec![0.0; 1024];
    vector[axis] = 1.0;
    vector
}

async fn document_of(tx: &mut TenantTx, title: &str) -> Uuid {
    sqlx::query_scalar("select id from documents where title = $1")
        .bind(title)
        .fetch_one(&mut **tx)
        .await
        .unwrap()
}

/// Deposits, in the transaction, a document of the South team: out of
/// Lucas's reach.
async fn deposit_south(tx: &mut TenantTx) {
    let space = DocumentSpace::Unit(unit::TEAM_SOUTH);
    let text = "Fiche du brûleur du dépôt Sud.";
    let document = NewDocument {
        tenant_id: tenant::ID,
        scope: space.scope(),
        org_unit_id: space.org_unit_id(),
        title: SOUTH,
        file_name: "Fiche Sud.txt",
        kind: "text",
        sensitivity: "internal",
        page_count: None,
        uploaded_by_user_id: user::MARC,
        content: text.as_bytes(),
    };
    let id = insert_document(tx, document).await.unwrap();
    let passage = Passage {
        page: None,
        heading: None,
        content: text.into(),
    };
    insert_passages(tx, tenant::ID, id, &[passage])
        .await
        .unwrap();
}

/// Sets the document `title` to `kind`, as a person would, and gives its
/// `ordinal`-th passage a vector along the first axis.
async fn typed_and_near(tx: &mut TenantTx, title: &str, kind: &str, ordinal: i32) {
    let document = document_of(tx, title).await;
    sqlx::query("update documents set document_type = $2 where id = $1")
        .bind(document)
        .bind(kind)
        .execute(&mut **tx)
        .await
        .unwrap();
    let passage: Uuid = sqlx::query_scalar(
        "select id from document_chunks where document_id = $1 and ordinal = $2",
    )
    .bind(document)
    .bind(ordinal)
    .fetch_one(&mut **tx)
    .await
    .unwrap();
    store_passage_embedding(tx, passage, Some(&axis(0)), MODEL)
        .await
        .unwrap();
}

/// What Lucas finds for a question that shares no word with the passages,
/// close in meaning to all three, kept to `kind`: the documents' titles.
async fn lucas_finds(tx: &mut TenantTx, kind: Option<&str>) -> Vec<String> {
    let engine = demo::authorization_engine();
    let subject = demo::subject(user::LUCAS);
    let filter = document_read_filter(&engine, &subject, &Actor::user());
    let vector = axis(0);
    let meaning = Meaning {
        vector: &vector,
        model: MODEL,
        min_similarity: 0.5,
    };
    let query = "Quelle tenue porter ?";
    let hits = search_documents(tx, &filter, query, kind, Some(meaning), 10)
        .await
        .unwrap();
    hits.into_iter().map(|hit| hit.title).collect()
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn by_meaning_only_the_documents_of_the_type_within_reach_are_ranked() {
    let db = app().await;
    let mut tx = db.begin(tenant::ID).await.unwrap();
    clear_passage_embeddings(&mut tx).await.unwrap();
    deposit_south(&mut tx).await;
    typed_and_near(&mut tx, CHARTER, "procedure", 1).await;
    typed_and_near(&mut tx, PROCEDURE, "technical_sheet", 1).await;
    typed_and_near(&mut tx, SOUTH, "technical_sheet", 0).await;

    // Without a type, both of his reach, by meaning alone.
    let mut found = lucas_finds(&mut tx, None).await;
    found.sort();
    assert_eq!(found, [CHARTER, PROCEDURE]);
    // Kept to a type: the documents of that type only, never the South
    // team's, however close.
    assert_eq!(
        lucas_finds(&mut tx, Some("technical_sheet")).await,
        [PROCEDURE]
    );
    assert_eq!(lucas_finds(&mut tx, Some("procedure")).await, [CHARTER]);
    assert!(lucas_finds(&mut tx, Some("contract")).await.is_empty());
}
