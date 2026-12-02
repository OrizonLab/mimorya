//! The company's own model providers: the one of its conversations
//! (ADR-024) and the one it chose apart to review their answers (ADR-108),
//! each chosen, changed, removed or tested by an administrator of its
//! settings, under the administration lock. Each API key is sealed in the
//! secret store, never returned nor audited, and never carried from one
//! endpoint to another, nor from one purpose to the other.

use std::sync::Arc;

use mimorya_agent::llm::{
    LlmMessage, LlmProvider, LlmRequest, ModelRole, PriceTable, TenantLlmChoice, api_key_problem,
    check_tenant_llm, requires_api_key,
};
use mimorya_core::DomainError;
use mimorya_core::model_supply::SupplyFormula;
use mimorya_db::repositories::audit::append_audit;
use mimorya_db::repositories::llm_settings::{
    LlmSettingsRow, ModelPurpose, NewLlmSettings, delete_llm_settings, get_llm_settings,
    put_llm_settings,
};
use mimorya_db::repositories::model_supply::model_supply;
use mimorya_db::repositories::usage::{NewUsage, append_usage};
use mimorya_db::{Database, TenantTx};
use serde_json::json;

use super::{audit_entry, begin_change};
use crate::services::llm::{
    Models, Review, Unusable, api_key_secret, supply_stopped, trace_held_back,
};
use crate::services::{AccessContext, LlmService};

const PERMISSION: &str = "settings:manage";

/// The audit action of a `change` of the company's provider for `purpose`.
fn action(purpose: ModelPurpose, change: &str) -> String {
    match purpose {
        ModelPurpose::Conversations => format!("llm.{change}"),
        ModelPurpose::Verification => format!("verification_model.{change}"),
    }
}

pub struct LlmInput {
    pub provider: String,
    pub model: Option<String>,
    pub base_url: Option<String>,
    /// `None` keeps the stored key, which only ever serves the same endpoint.
    pub api_key: Option<String>,
}

pub async fn configure_llm(
    db: &Database,
    llm: &LlmService,
    access: &AccessContext,
    purpose: ModelPurpose,
    input: LlmInput,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    let choice = check_tenant_llm(
        &input.provider,
        input.model.as_deref(),
        input.base_url.as_deref(),
        llm.listed_endpoints(),
    )
    .map_err(DomainError::validation)?;
    if let Some(problem) = input.api_key.as_deref().and_then(api_key_problem) {
        return Err(DomainError::validation(problem).into());
    }
    if input.api_key.is_some() {
        // Says why a key cannot be kept, before anything is written.
        llm.secrets().require()?;
    }
    let tenant_id = access.subject.tenant_id;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    let written = write_llm_choice(
        &mut tx,
        llm,
        access,
        purpose,
        &choice,
        input.api_key.as_deref(),
    )
    .await?;
    let (previous, key_replaced) = (written.previous, written.key_replaced);
    append_audit(
        &mut tx,
        audit_entry(access, &action(purpose, "configured"), "tenant", tenant_id).metadata(json!({
            "provider": choice.provider,
            "model": choice.model,
            "baseUrl": choice.base_url,
            "keyReplaced": key_replaced,
            "previousProvider": previous.as_ref().map(|p| &p.provider),
            "previousModel": previous.as_ref().map(|p| &p.model),
        })),
    )
    .await?;
    tx.commit().await?;
    llm.invalidate(tenant_id);
    Ok(())
}

/// What writing a provider replaced.
pub(super) struct WrittenChoice {
    pub previous: Option<LlmSettingsRow>,
    pub key_replaced: bool,
}

/// Writes `choice` as the company's provider for `purpose`, in `tx` (under
/// the administration lock): `api_key` sealed if given, the stored key kept
/// for the same endpoint only, and refused without a key it requires. Its
/// key's syntax and the secret store are checked by the caller, before the
/// lock.
pub(super) async fn write_llm_choice(
    tx: &mut TenantTx,
    llm: &LlmService,
    access: &AccessContext,
    purpose: ModelPurpose,
    choice: &TenantLlmChoice,
    api_key: Option<&str>,
) -> anyhow::Result<WrittenChoice> {
    let secret = api_key_secret(purpose);
    let tenant_id = access.subject.tenant_id;
    let previous = get_llm_settings(tx, purpose).await?;
    let same_endpoint = previous
        .as_ref()
        .is_some_and(|p| p.provider == choice.provider && p.base_url == choice.base_url);
    let key_replaced = match api_key {
        Some(key) => {
            llm.secrets().put(tx, tenant_id, secret, key).await?;
            true
        }
        None if same_endpoint => false,
        None => {
            // A key never follows the company to another endpoint.
            llm.secrets().delete(tx, secret).await?;
            false
        }
    };
    if requires_api_key(&choice.provider) && !llm.secrets().exists(tx, secret).await? {
        return Err(DomainError::validation(format!(
            "Saisissez la clé d’API de « {} » : une clé ne passe jamais d’un fournisseur \
             ou d’une adresse à l’autre",
            choice.provider
        ))
        .into());
    }
    put_llm_settings(
        tx,
        NewLlmSettings {
            tenant_id,
            purpose,
            provider: &choice.provider,
            model: &choice.model,
            base_url: choice.base_url.as_deref(),
            updated_by_user_id: access.subject.user_id,
        },
    )
    .await?;
    Ok(WrittenChoice {
        previous,
        key_replaced,
    })
}

/// Removes the company's provider for `purpose` and its key, in `tx`:
/// whether either was there.
pub(super) async fn remove_llm_choice(
    tx: &mut TenantTx,
    llm: &LlmService,
    purpose: ModelPurpose,
) -> anyhow::Result<bool> {
    let removed = delete_llm_settings(tx, purpose).await?;
    let key_removed = llm.secrets().delete(tx, api_key_secret(purpose)).await?;
    Ok(removed || key_removed)
}

/// Back to the platform's provider for the conversations, to the
/// conversations' for reviews; the stored key is deleted.
pub async fn reset_llm(
    db: &Database,
    llm: &LlmService,
    access: &AccessContext,
    purpose: ModelPurpose,
) -> anyhow::Result<()> {
    access.require_tenant_wide(PERMISSION)?;
    let tenant_id = access.subject.tenant_id;
    let mut tx = begin_change(db, access, PERMISSION).await?;
    if !remove_llm_choice(&mut tx, llm, purpose).await? {
        // The platform's model only serves a company the operator supplies
        // (ADR-208).
        let supplied = model_supply(&mut tx, tenant_id)
            .await?
            .and_then(|row| SupplyFormula::parse(&row.formula))
            .is_some_and(SupplyFormula::on_operator_key);
        return Err(DomainError::not_found(match (purpose, supplied) {
            (ModelPurpose::Conversations, true) => {
                "Votre entreprise utilise déjà le modèle de la plateforme"
            }
            (ModelPurpose::Conversations, false) => {
                "Votre entreprise n’a pas de fournisseur à retirer"
            }
            (ModelPurpose::Verification, _) => {
                "Les réponses sont déjà relues par le modèle de vos conversations"
            }
        })
        .into());
    }
    append_audit(
        &mut tx,
        audit_entry(access, &action(purpose, "reset"), "tenant", tenant_id),
    )
    .await?;
    tx.commit().await?;
    llm.invalidate(tenant_id);
    Ok(())
}

pub struct LlmTestOutcome {
    pub provider: String,
    pub model: String,
    /// The provider's refusal, as shown to users (never the key).
    pub error: Option<String>,
}

/// Sends a minimal request to the provider the company would use for
/// `purpose`; its few tokens are recorded like any other use.
pub async fn test_llm(
    db: &Database,
    llm: &LlmService,
    prices: &PriceTable,
    access: &AccessContext,
    purpose: ModelPurpose,
) -> anyhow::Result<LlmTestOutcome> {
    access.require_tenant_wide(PERMISSION)?;
    let tenant_id = access.subject.tenant_id;
    // Called and charged by the same models (ADR-208).
    let models = llm.resolve(tenant_id).await?;
    let role = match purpose {
        ModelPurpose::Conversations => ModelRole::Main,
        ModelPurpose::Verification => ModelRole::Review,
    };
    // Nothing on the operator's key past its supply (ADR-208).
    if let Some(stop) = supply_stopped(db, &models, tenant_id, role).await? {
        trace_held_back(db, tenant_id, access.subject.user_id, stop).await?;
        return Err(DomainError::unavailable(stop.message()).into());
    }
    let provider = match purpose {
        ModelPurpose::Conversations => runs_provider(&models)?,
        ModelPurpose::Verification => match &models.review {
            Review::Company(provider) => provider.clone(),
            Review::Runs => {
                return Err(DomainError::unavailable(
                    "Aucun modèle de contrôle n’est choisi : les réponses sont relues par le \
                     modèle de vos conversations",
                )
                .into());
            }
            Review::Refused(reason) => return Err(unusable(reason).into()),
        },
    };
    let mut request = LlmRequest::new(
        "Réponds uniquement « OK ».",
        vec![LlmMessage::user("Test de connexion")],
    );
    request.max_output_tokens = Some(16);
    let outcome = provider.complete(&request).await;
    // Charged as the company's other calls, on whose key (ADR-208).
    let cost_micros = match &outcome {
        Ok(response) => prices
            .cost_micros(&response.model, &response.usage)
            .unwrap_or(0),
        Err(_) => 0,
    };
    let charge = models.charge(role, cost_micros);
    let mut tx = db.begin(tenant_id).await?;
    let result = match outcome {
        Ok(response) => {
            append_usage(
                &mut tx,
                NewUsage {
                    tenant_id,
                    user_id: Some(access.subject.user_id),
                    run_id: None,
                    kind: "llm",
                    role: role.as_str(),
                    cost_micros,
                    charge,
                    provider: response.provider,
                    model: response.model.clone(),
                    // Counted as runs count them: cached tokens are input too.
                    input_tokens: i32::try_from(response.usage.input_total()).unwrap_or(i32::MAX),
                    output_tokens: i32::try_from(response.usage.output_tokens).unwrap_or(i32::MAX),
                },
            )
            .await?;
            LlmTestOutcome {
                provider: provider.id().to_string(),
                model: response.model,
                error: None,
            }
        }
        Err(error) => LlmTestOutcome {
            provider: provider.id().to_string(),
            model: provider.model().to_string(),
            error: Some(error.message),
        },
    };
    append_audit(
        &mut tx,
        audit_entry(access, &action(purpose, "tested"), "tenant", tenant_id).metadata(json!({
            "provider": result.provider,
            "model": result.model,
            "ok": result.error.is_none(),
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(result)
}

/// The provider of the company's runs, or why there is none to test.
fn runs_provider(models: &Models) -> Result<Arc<dyn LlmProvider>, DomainError> {
    match models.runs_provider() {
        Ok(Some(provider)) => Ok(provider),
        Ok(None) => Err(DomainError::unavailable("Aucun modèle n’est configuré")),
        Err(Unusable(reason)) => Err(unusable(&reason)),
    }
}

fn unusable(reason: &str) -> DomainError {
    DomainError::unavailable(format!(
        "La configuration enregistrée ne peut pas être utilisée : {reason}"
    ))
}
