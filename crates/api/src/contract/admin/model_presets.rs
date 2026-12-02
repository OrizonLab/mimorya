//! The company's model presets (ADR-230), read and applied by those who
//! manage its settings: « Économique », « Équilibré », « Qualité », or
//! « Personnalisé » for any other setting.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

/// `GET /admin/llm/presets`.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelPresetsView {
    /// The preset the company's settings match exactly: `economy`,
    /// `balanced` or `quality`; `custom` for any other setting; `unset`
    /// while its runs have no model.
    pub current: String,
    /// The preset a company without a model starts with.
    pub suggested: String,
    pub presets: Vec<ModelPresetView>,
    /// Whether an Anthropic key of the company's own is kept for its
    /// conversations: a preset applied with its own key needs none typed.
    pub key_stored: bool,
    /// Whether the secret store can keep a key (the operator's master key).
    pub secrets_available: bool,
    /// Whether the operator supplies the company with its model (ADR-208).
    pub supplied: bool,
    /// Whether its runs go to the operator's key now: a preset on its own
    /// key would take them off it.
    pub on_operator_key: bool,
}

/// One preset, as the screen shows it.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ModelPresetView {
    pub key: String,
    pub label: String,
    /// What it does, in one sentence.
    pub summary: String,
    /// The model of the company's runs, and its name.
    pub model: String,
    pub model_name: String,
    /// The model an answer the review refuses goes to, if any, and its name.
    pub escalation_model: Option<String>,
    pub escalation_model_name: Option<String>,
    /// The escalation's monthly budget, in micro-dollars.
    pub escalation_budget_micros: Option<i64>,
    pub escalation_per_run: Option<u32>,
    /// From 1 (€) to 3 (€€€), beside the others.
    pub cost: u8,
    /// Whether it applies on the model the operator supplies, its key
    /// unused; otherwise it needs the company's own Anthropic key.
    pub on_supply: bool,
    /// What applying it would replace or remove of what is stored, as the
    /// administrator is asked it (in French); `None` when nothing is lost.
    /// Applied without `confirmed`, it is refused.
    pub confirmation: Option<String>,
}

/// Body of `PUT /admin/llm/preset`.
#[derive(Deserialize, Validate, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ModelPresetChoice {
    /// `economy`, `balanced` or `quality`.
    pub preset: String,
    /// The company's own Anthropic key, when none is kept or to replace it;
    /// never returned, and refused for a preset on the operator's model.
    pub api_key: Option<String>,
    /// The preset's `confirmation`, as the administrator accepted it: it
    /// must be the question asked now, or nothing is applied.
    #[validate(length(max = 1000))]
    pub confirmed: Option<String>,
}
