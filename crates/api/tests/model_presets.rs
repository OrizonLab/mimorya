//! The company's model presets (ADR-230): read from its settings, the one
//! they match exactly, or « Personnalisé », reading writing nothing; a
//! preset applied writes its model and its escalation after a failed
//! review, never the router, the advisor nor the decision service, and
//! takes a confirmation to replace custom settings; on the operator's model
//! (ADR-208), only the preset whose model it is applies without a key; and
//! only an administrator of the settings, on the whole company, reads or
//! applies one.

use crate::support;

use axum::http::StatusCode;
use mimorya_api::services::admin::{CONFIRMATION_CHANGED, CONFIRMATION_NEEDED, NO_KEY_ON_SUPPLY};
use mimorya_core::demo::user;
use mimorya_core::model_supply::SupplyFormula;
use serde_json::{Value, json};
use support::TestApi;
use support::accounts::{activate, create_partial_admin};
use support::llm::{API_KEY, ENDPOINT, OPERATOR_KEY, REVIEW_MODEL};
use support::model_escalation::{ESCALATION, escalation, own_provider};
use support::model_presets::{
    ADVISOR, HAIKU, KEPT, OPUS, PRESET, PRESETS, SONNET, applied, asked, choice, confirmed,
    current, decision_settings, on_formula, reset, settings,
};
use support::refusals::{entries_since, latest_entry};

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
    let refused = paul.put(PRESET, choice("economy", None, None)).await;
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
    applied(&paul, choice("economy", Some(API_KEY), None)).await;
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
    applied(&paul, choice("balanced", None, None)).await;
    let (model, escalated) = settings(&paul).await;
    assert_eq!(
        (&model["model"], &escalated["model"]),
        (&json!(SONNET), &json!(OPUS))
    );
    assert_eq!(escalated["advisor"], false);
    assert_eq!(escalated["monthlyBudgetMicros"], 50_000_000);
    applied(&paul, choice("quality", None, None)).await;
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
    let unknown = paul.put(PRESET, choice("cheap", None, None)).await;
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

    let said = asked(&paul, "economy").await;
    assert!(
        said.as_str()
            .unwrap()
            .starts_with("Passer à « Économique » ? Vos réglages avancés")
    );
    let refused = paul.put(PRESET, choice("economy", None, None)).await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert_eq!(refused.error_message(), CONFIRMATION_NEEDED);
    assert_eq!(settings(&paul).await.0["model"], OPUS);
    confirmed(&paul, "economy", None).await;
    assert_eq!(current(&paul).await, "economy");
    let llm = paul.get("/admin/llm").await.json();
    assert_eq!(llm["verification"], Value::Null, "{llm}");
    // Without a model, an escalation left is replaced once confirmed too.
    let removed = paul.delete("/admin/llm").await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
    assert_eq!(current(&paul).await, "unset");
    assert!(asked(&paul, "quality").await.is_string());
    let refused = paul
        .put(PRESET, choice("quality", Some(API_KEY), None))
        .await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    confirmed(&paul, "quality", Some(API_KEY)).await;
    assert_eq!(settings(&paul).await.1, Value::Null);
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
    let refused = paul.put(PRESET, choice("economy", None, None)).await;
    assert_eq!(
        refused.status,
        StatusCode::BAD_REQUEST,
        "{}",
        refused.text()
    );
    assert_eq!(asked(&paul, "economy").await, Value::Null);
    applied(&paul, choice("economy", Some(API_KEY), None)).await;
    assert_eq!(settings(&paul).await.0["model"], HAIKU);
    assert_eq!(paul.get(PRESETS).await.json()["onOperatorKey"], false);
    // Back to the operator's model: the company's own key would go, so it
    // is said, and done once confirmed.
    let said = asked(&paul, "quality").await;
    assert!(
        said.as_str()
            .unwrap()
            .contains("clé enregistrée de votre entreprise sera effacée")
    );
    let since = latest_entry(&api).await;
    let refused = paul.put(PRESET, choice("quality", None, None)).await;
    assert_eq!(refused.status, StatusCode::CONFLICT, "{}", refused.text());
    assert_eq!(settings(&paul).await.0["model"], HAIKU);
    // A key typed for another level never takes it off the supply.
    let keyed = paul
        .put(
            PRESET,
            choice("quality", Some(API_KEY), Some(said.as_str().unwrap())),
        )
        .await;
    assert_eq!(keyed.status, StatusCode::BAD_REQUEST, "{}", keyed.text());
    assert_eq!(keyed.error_message(), NO_KEY_ON_SUPPLY);
    // Even malformed, a key is refused for being sent, not for its form.
    let malformed = paul
        .put(
            PRESET,
            choice("quality", Some("pas une clé"), Some(said.as_str().unwrap())),
        )
        .await;
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    assert_eq!(malformed.error_message(), NO_KEY_ON_SUPPLY);
    // Another question than the one asked now: nothing is applied.
    let stale = paul
        .put(
            PRESET,
            choice("quality", None, Some("Passer à « Qualité » ?")),
        )
        .await;
    assert_eq!(stale.status, StatusCode::CONFLICT, "{}", stale.text());
    assert_eq!(stale.error_message(), CONFIRMATION_CHANGED);
    assert_eq!(settings(&paul).await.0["model"], HAIKU);
    confirmed(&paul, "quality", None).await;
    let (model, escalated) = settings(&paul).await;
    assert_eq!((model, escalated), (Value::Null, Value::Null));
    assert_eq!(current(&paul).await, "quality");
    let written = entries_since(&api, since).await;
    assert!(written.contains("\"ownProviderRemoved\":true"), "{written}");
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn a_provider_without_a_key_is_said_removed_not_its_key() {
    let env = [
        KEPT[0],
        KEPT[1],
        ("LLM_PROVIDER", "anthropic"),
        ("ANTHROPIC_API_KEY", OPERATOR_KEY),
    ];
    let api = TestApi::start_named_priced_with(OPUS, &env).await;
    on_formula(SupplyFormula::Capped).await;
    let paul = api.sign_in(user::PAUL).await;
    // A local server of the operator's list, which takes no key.
    let local = json!({ "provider": "ollama", "model": "llama3", "baseUrl": ENDPOINT });
    let chosen = paul.put("/admin/llm", local).await;
    assert_eq!(chosen.status, StatusCode::OK, "{}", chosen.text());
    let said = asked(&paul, "quality").await;
    let said = said.as_str().unwrap();
    assert!(
        said.contains("Le fournisseur de votre entreprise sera retiré"),
        "{said}"
    );
    assert!(!said.contains("clé"), "{said}");
    confirmed(&paul, "quality", None).await;
    assert_eq!(settings(&paul).await.0, Value::Null);
}

#[tokio::test]
#[ignore = "requires PostgreSQL"]
async fn on_the_operator_s_model_a_preset_s_escalation_counts_in_its_supply() {
    // The operator's model is Haiku: « Économique » applies without a key,
    // its escalation beside the operator's model.
    let env = [
        KEPT[0],
        KEPT[1],
        ("LLM_PROVIDER", "anthropic"),
        ("ANTHROPIC_API_KEY", OPERATOR_KEY),
    ];
    let api = TestApi::start_named_priced_with(HAIKU, &env).await;
    on_formula(SupplyFormula::Capped).await;
    let paul = api.sign_in(user::PAUL).await;
    assert_eq!(current(&paul).await, "custom");
    let view = paul.get(PRESETS).await.json();
    assert_eq!(view["onOperatorKey"], true);
    assert_eq!(view["presets"][0]["onSupply"], true, "{view}");
    // Custom settings are replaced, no key of the company's own.
    let said = asked(&paul, "economy").await;
    assert!(!said.as_str().unwrap().contains("clé"), "{said}");
    confirmed(&paul, "economy", None).await;
    let escalation = paul.get(ESCALATION).await.json();
    assert_eq!(escalation["onOperatorKey"], true, "{escalation}");
    assert_eq!(escalation["settings"]["model"], SONNET);
    assert_eq!(escalation["settings"]["monthlyBudgetMicros"], 20_000_000);
    assert_eq!(paul.get("/admin/llm").await.json()["settings"], Value::Null);
    assert_eq!(current(&paul).await, "economy");
    let removed = paul.delete(ESCALATION).await;
    assert_eq!(removed.status, StatusCode::OK, "{}", removed.text());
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
            .put(
                PRESET,
                choice("quality", Some(API_KEY), Some("Passer à « Qualité » ?")),
            )
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }
    assert_eq!(current(&paul).await, "unset");
}
