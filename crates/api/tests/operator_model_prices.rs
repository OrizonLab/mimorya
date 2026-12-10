//! The prices the operator gives for models the platform does not price
//! (ADR-243): read at startup, they let a company on a private model server
//! choose an escalation its budget bounds, and are shown with its usage;
//! a model they leave out is still refused.

use crate::support;

use axum::http::StatusCode;
use mimorya_core::demo::user;
use serde_json::{Value, json};
use support::TestApi;
use support::llm::{API_KEY, ENDPOINT, MASTER_KEY};
use support::model_escalation::{ESCALATION, escalation, refused};

const PRICES: &str = "mistral-large-latest=2/6, mistral-small-latest=0.2/0.6/0.02/0.25";

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_model_the_operator_priced_may_be_chosen_and_its_price_is_shown() {
    let api = TestApi::start_with(&[
        ("MIMORYA_MASTER_KEY", MASTER_KEY),
        ("MIMORYA_TENANT_LLM_ENDPOINTS", ENDPOINT),
        ("MIMORYA_MODEL_PRICES", PRICES),
    ])
    .await;
    let paul = api.sign_in(user::PAUL).await;
    let own = json!({
        "provider": "openai_compatible",
        "model": "mistral-small-latest",
        "baseUrl": ENDPOINT,
        "apiKey": API_KEY,
    });
    let chosen = paul.put("/admin/llm", own).await;
    assert_eq!(chosen.status, StatusCode::OK, "{}", chosen.text());

    // A model the operator left unpriced: its budget could bound nothing.
    refused(
        &paul,
        escalation("mistral-medium-latest"),
        "ne connaît pas le prix",
    )
    .await;
    // One it priced: chosen.
    let chosen = paul
        .put(ESCALATION, escalation("mistral-large-latest"))
        .await;
    assert_eq!(chosen.status, StatusCode::OK, "{}", chosen.text());
    assert_eq!(
        paul.get(ESCALATION).await.json()["settings"]["model"],
        "mistral-large-latest"
    );

    // Its usage shows them all, in the operator's order, the cache prices
    // as they apply.
    let usage = paul.get("/admin/usage?days=30").await.json();
    assert_eq!(
        usage["operatorPrices"],
        json!([
            { "model": "mistral-large-latest", "inputPerMtok": 2.0, "outputPerMtok": 6.0,
              "cacheReadPerMtok": 0.2, "cacheWritePerMtok": 2.5 },
            { "model": "mistral-small-latest", "inputPerMtok": 0.2, "outputPerMtok": 0.6,
              "cacheReadPerMtok": 0.02, "cacheWritePerMtok": 0.25 },
        ])
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn without_the_operator_s_prices_none_is_shown() {
    let api = TestApi::start_with(&[]).await;
    let paul = api.sign_in(user::PAUL).await;
    let usage = paul.get("/admin/usage?days=30").await.json();
    assert_eq!(usage["operatorPrices"], Value::Array(Vec::new()));
}
