//! The company's model preset (ADR-230), read and applied by those who
//! manage its settings (`settings:manage`, company-wide), under the lock
//! its model and its escalation are changed under. The preset is read from
//! the settings, never stored: one changed in the advanced settings makes it
//! « Personnalisé », and leaving that for a preset takes a confirmation.
//! A preset applies on the model the operator supplies when that is its
//! model (ADR-208, ADR-209), else with the company's own Anthropic key;
//! it writes the model of the runs, removes the review model chosen apart,
//! and sets its escalation, after a failed review only; never the router,
//! the advisor nor the decision service. Each application is audited, never
//! its key.

use mimorya_agent::llm::{
    DEFAULT_PRESET, EscalationChoice, ModelPreset, PRESET_PROVIDER, PresetSettings,
    api_key_problem, check_escalation, check_tenant_llm, model_name, preset_of,
};
use mimorya_core::DomainError;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::llm_settings::{ModelPurpose, get_llm_settings};
use mimorya_db::repositories::model_escalation::{model_escalation, remove_model_escalation};
use mimorya_db::{Database, TenantTx};
use serde_json::json;

use super::llm::{remove_llm_choice, write_llm_choice};
use super::model_escalation::write_escalation;
use super::{audit_entry, begin_change};
use crate::contract::admin::{ModelPresetChoice, ModelPresetView, ModelPresetsView};
use crate::services::llm::{RunsModel, api_key_secret, escalation_choice, supplied};
use crate::services::{AccessContext, LlmService};

const PERMISSION: &str = "settings:manage";
const UNKNOWN: &str = "Préréglage inconnu : « economy », « balanced » ou « quality »";
pub const CUSTOM_REPLACED: &str = "Vos réglages personnalisés seraient remplacés par ce \
     préréglage : confirmez le retour au préréglage.";

/// What the presets are read from.
struct Settings {
    runs: Option<RunsModel>,
    review_apart: bool,
    escalation: Option<EscalationChoice>,
    /// An Anthropic key of the company's own, kept for its conversations.
    key_stored: bool,
    supplied: bool,
}

impl Settings {
    async fn read(
        tx: &mut TenantTx,
        llm: &LlmService,
        tenant_id: uuid::Uuid,
    ) -> anyhow::Result<Self> {
        let runs = llm.runs_model(tx, tenant_id).await?;
        let own = get_llm_settings(tx, ModelPurpose::Conversations).await?;
        let review_apart = get_llm_settings(tx, ModelPurpose::Verification)
            .await?
            .is_some();
        let escalation = model_escalation(tx).await?.map(escalation_choice);
        // A key serves the endpoint it was given for only.
        let anthropic = own
            .as_ref()
            .is_some_and(|own| own.provider == PRESET_PROVIDER && own.base_url.is_none());
        let key_stored = anthropic
            && llm
                .secrets()
                .exists(tx, api_key_secret(ModelPurpose::Conversations))
                .await?;
        let supplied = supplied(tx, tenant_id).await?;
        Ok(Self {
            runs,
            review_apart,
            escalation,
            key_stored,
            supplied,
        })
    }

    /// The preset matched; `Err(true)` for custom, `Err(false)` while the
    /// runs have no model.
    fn current(&self) -> Result<ModelPreset, bool> {
        let runs = self.runs.as_ref().ok_or(false)?;
        preset_of(&PresetSettings {
            runs: Some(&runs.choice),
            review_apart: self.review_apart,
            escalation: self.escalation.as_ref(),
        })
        .ok_or(true)
    }

    fn current_name(&self) -> &'static str {
        match self.current() {
            Ok(preset) => preset.as_str(),
            Err(true) => "custom",
            Err(false) => "unset",
        }
    }
}

/// Whether `preset` applies on the model the operator supplies: its model
/// is the platform's, from Anthropic.
fn on_supply(llm: &LlmService, settings: &Settings, preset: ModelPreset) -> bool {
    settings.supplied
        && llm
            .platform_choice()
            .is_some_and(|platform| preset.runs_on(&platform))
}

pub async fn company_model_presets(
    db: &Database,
    llm: &LlmService,
    access: &AccessContext,
) -> anyhow::Result<ModelPresetsView> {
    access.require_tenant_wide(PERMISSION)?;
    let tenant_id = access.subject.tenant_id;
    let mut tx = db.begin(tenant_id).await?;
    let settings = Settings::read(&mut tx, llm, tenant_id).await?;
    tx.commit().await?;
    let presets = ModelPreset::ALL
        .into_iter()
        .map(|preset| {
            let definition = preset.definition();
            ModelPresetView {
                key: preset.as_str().into(),
                label: preset.label().into(),
                summary: preset.summary().into(),
                model: definition.model.into(),
                model_name: model_name(definition.model).into(),
                escalation_model: definition.escalation.map(|e| e.model.into()),
                escalation_model_name: definition.escalation.map(|e| model_name(e.model).into()),
                escalation_budget_micros: definition.escalation.map(|e| e.monthly_budget_micros),
                escalation_per_run: definition.escalation.map(|e| e.max_per_run),
                cost: definition.cost,
                on_supply: on_supply(llm, &settings, preset),
            }
        })
        .collect();
    Ok(ModelPresetsView {
        current: settings.current_name().into(),
        suggested: DEFAULT_PRESET.as_str().into(),
        presets,
        key_stored: settings.key_stored,
        secrets_available: llm.secrets().available(),
        supplied: settings.supplied,
    })
}

/// Applies the preset chosen, under the administration lock; custom
/// settings are replaced only when the choice says so.
pub async fn apply_model_preset(
    db: &Database,
    llm: &LlmService,
    access: &AccessContext,
    choice: &ModelPresetChoice,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    let preset =
        ModelPreset::parse(&choice.preset).ok_or_else(|| DomainError::validation(UNKNOWN))?;
    let api_key = choice
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty());
    if let Some(problem) = api_key.and_then(api_key_problem) {
        return Err(DomainError::validation(problem).into());
    }
    if api_key.is_some() {
        // Says why a key cannot be kept, before anything is written.
        llm.secrets().require()?;
    }
    let tenant_id = access.subject.tenant_id;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    let settings = Settings::read(&mut tx, llm, tenant_id).await?;
    match settings.current() {
        Ok(current) if current == preset && api_key.is_none() => return Ok(()),
        Err(true) if !choice.replace_custom => {
            return Err(DomainError::conflict(CUSTOM_REPLACED).into());
        }
        _ => {}
    }
    let previous = settings.current_name();
    let supply = on_supply(llm, &settings, preset) && api_key.is_none();
    let (runs, key_replaced) = match supply {
        // The operator's model: the company's own provider, if any, goes.
        true => {
            remove_llm_choice(&mut tx, llm, ModelPurpose::Conversations).await?;
            let platform = llm
                .platform_choice()
                .ok_or_else(|| anyhow::anyhow!("the platform's model went away"))?;
            (
                RunsModel {
                    choice: platform,
                    on_operator_key: true,
                },
                false,
            )
        }
        false => {
            let model = preset.definition().model;
            let checked =
                check_tenant_llm(PRESET_PROVIDER, Some(model), None, llm.listed_endpoints())
                    .map_err(DomainError::validation)?;
            let written = write_llm_choice(
                &mut tx,
                llm,
                access,
                ModelPurpose::Conversations,
                &checked,
                api_key,
            )
            .await?;
            (
                RunsModel {
                    choice: checked,
                    on_operator_key: false,
                },
                written.key_replaced,
            )
        }
    };
    // Answers are reviewed by the model of the runs (ADR-108).
    remove_llm_choice(&mut tx, llm, ModelPurpose::Verification).await?;
    let escalation = match preset.escalation_request() {
        Some(request) => {
            let advisor = llm.advisor_offer(Some(&runs));
            let checked = check_escalation(Some(&runs.choice), &request, llm.prices(), advisor)
                .map_err(DomainError::validation)?;
            write_escalation(&mut tx, access, &checked).await?;
            Some(checked.model)
        }
        None => {
            remove_model_escalation(&mut tx).await?;
            None
        }
    };
    append_audit(
        &mut tx,
        audit_entry(access, "model_preset.applied", "tenant", tenant_id).metadata(json!({
            "preset": preset.as_str(),
            "previous": previous,
            "model": runs.choice.model,
            "onOperatorKey": runs.on_operator_key,
            "escalationModel": escalation,
            "keyReplaced": key_replaced,
        })),
    )
    .await?;
    tx.commit().await?;
    llm.invalidate(tenant_id);
    Ok(())
}
