//! The company's model presets (ADR-230): read from its settings, the one
//! they match exactly, or « Personnalisé », reading writing nothing; a
//! preset applied writes its model and its escalation after a failed
//! review, never the router, the advisor nor the decision service, and
//! takes a confirmation to replace custom settings; on the operator's model
//! (ADR-208), only the preset whose model it is applies without a key; and
//! only an administrator of the settings, on the whole company, reads or
//! applies one.

mod support;

use axum::http::StatusCode;
use mimorya_api::services::admin::CUSTOM_REPLACED;
use mimorya_api::services::provisioning::{CapChoice, SupplyChange};
use mimorya_core::demo::user;
use mimorya_core::model_supply::SupplyFormula;
use serde_json::{Value, json};
use sqlx::PgPool;
use support::accounts::{activate, create_partial_admin};
use support::llm::{API_KEY, ENDPOINT, MASTER_KEY, OPERATOR_KEY, REVIEW_MODEL};
use support::model_escalation::{ESCALATION, escalation, own_provider};
use support::model_supply::supply;
use support::refusals::{entries_since, latest_entry};
use support::{Client, TestApi, owner_url};

const PRESETS: &str = "/admin/llm/presets";
const PRESET: &str = "/admin/llm/preset";
const HAIKU: &str = "claude-haiku-5-5";
const SONNET: &str = "claude-sonnet-5-5";
const OPUS: &str = "claude-opus-5-5";
const KEPT: [(&str, &str); 2] = [
    ("MIMORYA_MASTER_KEY", MASTER_KEY),
    ("MIMORYA_TENANT_LLM_ENDPOINTS", ENDPOINT),
];
/// The operator opens Anthropic's advisor: a preset still never turns it on.
const ADVISOR: (&str, &str) = ("MIMORYA_ANTHROPIC_ADVISOR", "true");

/// The demo company on `formula`, as by `mimorya-admin`.
async fn on_formula(formula: SupplyFormula) {
    let owner = PgPool::connect(owner_url()).await.unwrap();
    let cap = CapChoice::Default;
    supply(&owner, SupplyChange::Formula { formula, cap }).await;
}

async fn current(paul: &Client<'_>) -> String {
    let view = paul.get(PRESETS).await.json();
    view["current"].as_str().unwrap().to_string()
}

fn choice(preset: &str, api_key: Option<&str>, replace_custom: bool) -> Value {
    json!({ "preset": preset, "apiKey": api_key, "replaceCustom": replace_custom })
}

async fn applied(paul: &Client<'_>, body: Value) {
    let done = paul.put(PRESET, body.clone()).await;
    assert_eq!(done.status, StatusCode::OK, "{body}: {}", done.text());
}

/// The company's own conversation model and its escalation, as the API
/// reads them back.
async fn settings(paul: &Client<'_>) -> (Value, Value) {
    let llm = paul.get("/admin/llm").await.json();
    let escalation = paul.get(ESCALATION).await.json();
    (llm["settings"].clone(), escalation["settings"].clone())
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn the_settings_read_as_the_preset_they_match_and_reading_writes_nothing() {
    let api = TestApi::start_with(&KEPT).await;
    on_formula(SupplyFormula::ClientKey).await;
    let paul = api.sign_in(user::PAUL).await;
    let since = latest_entry(&api).await;

    // Without a model, nothing is chosen; « Économique » is suggested.
    let view = paul.get(PRESETS).await.json();
    assert_eq!(view["current"], "unset", "{view}");
    assert_eq!(view["suggested"], "economy");
    assert_eq!(view["keyStored"], false);
    assert_eq!(view["supplied"], false);
    let presets: Vec<(&str, &str, &Value, u64, bool)> = view["presets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["key"].as_str().unwrap(),
                p["model"].as_str().unwrap(),
                &p["escalationModel"],
                p["cost"].as_u64().unwrap(),
                p["onSupply"] == true,
            )
        })
        .collect();
    assert_eq!(
        presets,
        [
            ("economy", HAIKU, &json!(SONNET), 1, false),
            ("balanced", SONNET, &json!(OPUS), 2, false),
            ("quality", OPUS, &Value::Null, 3, false),
        ]
    );

    // An existing company is read as it is set.
    own_provider(&paul, OPUS).await;
    assert_eq!(current(&paul).await, "quality");
    own_provider(&paul, HAIKU).await;
    assert_eq!(current(&paul).await, "custom");
    let mut economy = escalation(SONNET);
    economy["afterFailure"] = json!(true);
    economy["monthlyBudgetMicros"] = json!(20_000_000);
    economy["maxPerRun"] = json!(3);
    assert_eq!(
        paul.put(ESCALATION, economy.clone()).await.status,
        StatusCode::OK
    );
    assert_eq!(current(&paul).await, "economy");
    assert_eq!(paul.get(PRESETS).await.json()["keyStored"], true);
    // A setting no preset writes makes it custom.
    economy["monthlyBudgetMicros"] = json!(21_000_000);
    assert_eq!(paul.put(ESCALATION, economy).await.status, StatusCode::OK);
    assert_eq!(current(&paul).await, "custom");

    // Reading wrote nothing: the only entries are the settings changed.
    let written = entries_since(&api, since).await;
    assert!(!written.contains("model_preset"), "{written}");
    reset(&paul).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_preset_writes_its_model_and_escalation_never_the_router_advisor_nor_decisions() {
    let api = TestApi::start_with(&[KEPT[0], KEPT[1], ADVISOR]).await;
    on_formula(SupplyFormula::ClientKey).await;
    let paul = api.sign_in(user::PAUL).await;
    let decisions = decision_settings(&paul).await;
    let since = latest_entry(&api).await;

    // Without a key kept, the company's own is asked for.
    let refused = paul.put(PRESET, choice("economy", None, false)).await;
    assert_eq!(
        refused.status,
        StatusCode::BAD_REQUEST,
        "{}",
        refused.text()
    );
    assert!(
        refused.error_message().contains("clé d’API"),
        "{}",
        refused.text()
    );
    applied(&paul, choice("economy", Some(API_KEY), false)).await;
    let (model, escalated) = settings(&paul).await;
    assert_eq!(model["provider"], "anthropic", "{model}");
    assert_eq!(model["model"], HAIKU);
    assert_eq!(escalated["model"], SONNET, "{escalated}");
    assert_eq!(escalated["afterFailure"], true);
    assert_eq!(escalated["router"], false);
    assert_eq!(escalated["advisor"], false);
    assert_eq!(escalated["monthlyBudgetMicros"], 20_000_000);
    assert_eq!(escalated["maxPerRun"], 3);
    assert_eq!(current(&paul).await, "economy");

    // From one preset to another, the key kept serves again.
    applied(&paul, choice("balanced", None, false)).await;
    let (model, escalated) = settings(&paul).await;
    assert_eq!(
        (&model["model"], &escalated["model"]),
        (&json!(SONNET), &json!(OPUS))
    );
    assert_eq!(escalated["advisor"], false);
    assert_eq!(escalated["monthlyBudgetMicros"], 50_000_000);
    applied(&paul, choice("quality", None, false)).await;
    let (model, escalated) = settings(&paul).await;
    assert_eq!((&model["model"], &escalated), (&json!(OPUS), &Value::Null));

    // The decision service is left as it was; the key is never audited.
    assert_eq!(decision_settings(&paul).await, decisions);
    let written = entries_since(&api, since).await;
    assert_eq!(
        written.matches("model_preset.applied").count(),
        3,
        "{written}"
    );
    assert!(!written.contains(API_KEY));
    let unknown = paul.put(PRESET, choice("cheap", None, false)).await;
    assert_eq!(unknown.status, StatusCode::BAD_REQUEST);
    reset(&paul).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn custom_settings_are_replaced_only_once_confirmed() {
    let api = TestApi::start_with(&KEPT).await;
    on_formula(SupplyFormula::ClientKey).await;
    let paul = api.sign_in(user::PAUL).await;
    own_provider(&paul, OPUS).await;
    // A model chosen apart to review answers: no preset writes one.
    let review = json!({ "provider": "anthropic", "model": REVIEW_MODEL, "apiKey": API_KEY });
    let chosen = paul.put("/admin/llm/verification", review).await;
    assert_eq!(chosen.status, StatusCode::OK, "{}", chosen.text());
    assert_eq!(current(&paul).await, "custom");

    let refused = paul.put(PRESET, choice("economy", None, false)).await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert_eq!(refused.error_message(), CUSTOM_REPLACED);
    assert_eq!(settings(&paul).await.0["model"], OPUS);
    applied(&paul, choice("economy", None, true)).await;
    assert_eq!(current(&paul).await, "economy");
    let llm = paul.get("/admin/llm").await.json();
    assert_eq!(llm["verification"], Value::Null, "{llm}");
    reset(&paul).await;
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn on_the_operator_s_model_only_its_preset_applies_without_a_key() {
    // The operator's model, named as Anthropic's strongest: « Qualité ».
    let env = [
        KEPT[0],
        KEPT[1],
        ("LLM_PROVIDER", "anthropic"),
        ("ANTHROPIC_API_KEY", OPERATOR_KEY),
    ];
    let api = TestApi::start_named_priced_with(OPUS, &env).await;
    on_formula(SupplyFormula::Capped).await;
    let paul = api.sign_in(user::PAUL).await;
    let view = paul.get(PRESETS).await.json();
    assert_eq!(view["supplied"], true);
    assert_eq!(view["current"], "quality", "{view}");
    let supplied: Vec<bool> = view["presets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["onSupply"] == true)
        .collect();
    assert_eq!(supplied, [false, false, true]);

    // Another preset takes the company's own key, off the operator's.
    let refused = paul.put(PRESET, choice("economy", None, false)).await;
    assert_eq!(
        refused.status,
        StatusCode::BAD_REQUEST,
        "{}",
        refused.text()
    );
    applied(&paul, choice("economy", Some(API_KEY), false)).await;
    assert_eq!(settings(&paul).await.0["model"], HAIKU);
    // Back to the operator's model: its own provider goes.
    applied(&paul, choice("quality", None, false)).await;
    let (model, escalated) = settings(&paul).await;
    assert_eq!((model, escalated), (Value::Null, Value::Null));
    assert_eq!(current(&paul).await, "quality");
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn only_an_administrator_of_the_settings_company_wide_reads_or_applies_a_preset() {
    let api = TestApi::start_with(&KEPT).await;
    on_formula(SupplyFormula::ClientKey).await;
    let paul = api.sign_in(user::PAUL).await;
    let marc = api.sign_in(user::MARC).await;
    let mut partial = create_partial_admin(&api, &paul, "presets").await;
    let partial = activate(&api, &mut partial).await;
    for client in [&marc, &partial] {
        assert_eq!(client.get(PRESETS).await.status, StatusCode::FORBIDDEN);
        let refused = client
            .put(PRESET, choice("quality", Some(API_KEY), true))
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }
    assert_eq!(current(&paul).await, "unset");
}

/// What the company set of its decision service: its engine, its key, its
/// usages and when it last changed them (ADR-213).
async fn decision_settings(paul: &Client<'_>) -> Value {
    let view = paul.get("/admin/decisions").await.json();
    json!([
        view["engine"],
        view["hasJevKey"],
        view["usages"],
        view["updatedAt"]
    ])
}

/// Back to no model of the company's own, without escalation.
async fn reset(paul: &Client<'_>) {
    for path in [ESCALATION, "/admin/llm/verification", "/admin/llm"] {
        let removed = paul.delete(path).await;
        assert!(
            [StatusCode::OK, StatusCode::NOT_FOUND].contains(&removed.status),
            "{path}: {}",
            removed.text()
        );
    }
}
