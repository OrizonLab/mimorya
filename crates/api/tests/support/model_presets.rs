//! The company's model presets as their tests read and apply them
//! (ADR-230): the routes, the models, what the screen asks, the settings
//! read back, and the company left without a model of its own.

use axum::http::StatusCode;
use mimorya_api::services::provisioning::{CapChoice, SupplyChange};
use mimorya_core::model_supply::SupplyFormula;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::llm::{ENDPOINT, MASTER_KEY};
use super::model_escalation::ESCALATION;
use super::model_supply::supply;
use super::{Client, owner_url};

pub const PRESETS: &str = "/admin/llm/presets";
pub const PRESET: &str = "/admin/llm/preset";
pub const HAIKU: &str = "claude-haiku-5-5";
pub const SONNET: &str = "claude-sonnet-5-5";
pub const OPUS: &str = "claude-opus-5-5";
pub const KEPT: [(&str, &str); 2] = [
    ("MIMORYA_MASTER_KEY", MASTER_KEY),
    ("MIMORYA_TENANT_LLM_ENDPOINTS", ENDPOINT),
];
/// The operator opens Anthropic's advisor: a preset still never turns it on.
pub const ADVISOR: (&str, &str) = ("MIMORYA_ANTHROPIC_ADVISOR", "true");

/// The demo company on `formula`, as by `mimorya-admin`.
pub async fn on_formula(formula: SupplyFormula) {
    let owner = PgPool::connect(owner_url()).await.unwrap();
    let cap = CapChoice::Default;
    supply(&owner, SupplyChange::Formula { formula, cap }).await;
}

pub async fn current(paul: &Client<'_>) -> String {
    let view = paul.get(PRESETS).await.json();
    view["current"].as_str().unwrap().to_string()
}

pub fn choice(preset: &str, api_key: Option<&str>, confirmed: Option<&str>) -> Value {
    json!({ "preset": preset, "apiKey": api_key, "confirmed": confirmed })
}

/// `preset` applied once its question, as the view asks it, is accepted.
pub async fn confirmed(paul: &Client<'_>, preset: &str, api_key: Option<&str>) {
    let said = asked(paul, preset).await;
    let said = said.as_str().expect("a question asked");
    applied(paul, choice(preset, api_key, Some(said))).await;
}

/// What the screen asks before applying `preset`, if anything.
pub async fn asked(paul: &Client<'_>, preset: &str) -> Value {
    let view = paul.get(PRESETS).await.json();
    let found = view["presets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["key"] == preset);
    found.unwrap()["confirmation"].clone()
}

pub async fn applied(paul: &Client<'_>, body: Value) {
    let done = paul.put(PRESET, body.clone()).await;
    assert_eq!(done.status, StatusCode::OK, "{body}: {}", done.text());
}

/// The company's own conversation model and its escalation, as the API
/// reads them back.
pub async fn settings(paul: &Client<'_>) -> (Value, Value) {
    let llm = paul.get("/admin/llm").await.json();
    let escalation = paul.get(ESCALATION).await.json();
    (llm["settings"].clone(), escalation["settings"].clone())
}

/// What the company set of its decision service: its engine, its key, its
/// usages and when it last changed them (ADR-213).
pub async fn decision_settings(paul: &Client<'_>) -> Value {
    let view = paul.get("/admin/decisions").await.json();
    json!([
        view["engine"],
        view["hasJevKey"],
        view["usages"],
        view["updatedAt"]
    ])
}

/// Back to no model of the company's own, without escalation.
pub async fn reset(paul: &Client<'_>) {
    for path in [ESCALATION, "/admin/llm/verification", "/admin/llm"] {
        let removed = paul.delete(path).await;
        assert!(
            [StatusCode::OK, StatusCode::NOT_FOUND].contains(&removed.status),
            "{path}: {}",
            removed.text()
        );
    }
}
