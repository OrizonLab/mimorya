//! Which model providers serve a company (ADR-024): for its runs, its own
//! when an administrator configured one, else the platform's, only while
//! the operator supplies it (ADR-208); for reviewing
//! their answers, one it chose apart, else the same as its runs (ADR-108).
//! When the company's own provider for its runs cannot be used, its runs
//! stop rather than fall back: the company decided where its data goes. When
//! the one it chose for reviews cannot be used, its runs' model reviews
//! meanwhile: it already reads all that a review reads. Its escalation
//! model, if it chose one its runs may use, is loaded with them (ADR-207).

use std::sync::Arc;
use std::time::Duration;

use mimorya_agent::llm::{LlmProvider, PriceTable, ProviderConfig, create_provider};
use mimorya_db::Database;
use mimorya_db::repositories::llm_settings::ModelPurpose;
use uuid::Uuid;

use super::invalidations::{Invalidation, Invalidations};
use super::tenant_cache::TenantCache;
use crate::secrets::SecretStore;

mod decisions;
mod escalation;
mod limits;
mod load;
mod supply;

pub use decisions::{DecisionConfig, DecisionEngines, DecisionScope, JEV_CLOSED};
pub use escalation::{
    EscalationModel, MonthSpending, RunsModel, escalation_choice, month_spending,
};
pub use limits::{SupplyGuard, supply_stopped, trace_held_back};
pub use load::api_key_secret;
pub use supply::{Supply, supplied};

/// Builds a provider from a configuration (tests substitute a scripted one).
pub type ProviderFactory =
    Arc<dyn Fn(&ProviderConfig) -> anyhow::Result<Arc<dyn LlmProvider>> + Send + Sync>;

pub fn default_factory() -> ProviderFactory {
    Arc::new(create_provider)
}

/// Where a company's runs go.
#[derive(Clone)]
pub enum Resolution {
    /// The company has no provider of its own: the platform's, if the
    /// operator configured one and supplies the company (ADR-208).
    Platform(Option<Arc<dyn LlmProvider>>),
    Company(Arc<dyn LlmProvider>),
    /// The company's own cannot be used; why, in French, for its administrators.
    Refused(String),
}

/// Where a company's answers are reviewed (ADR-108).
#[derive(Clone)]
pub enum Review {
    /// By the model of its runs: it chose none apart.
    Runs,
    Company(Arc<dyn LlmProvider>),
    /// The one it chose cannot be used; why, in French, for its
    /// administrators. The model of its runs reviews meanwhile.
    Refused(String),
}

/// A company's models, loaded together.
pub struct Models {
    pub runs: Resolution,
    pub review: Review,
    /// Its escalation model, if its runs may use one (ADR-207).
    pub escalation: Option<EscalationModel>,
    /// How the operator supplies it (ADR-208).
    pub supply: Supply,
}

impl Models {
    /// The provider of the company's runs, if any; `Unusable` when the
    /// company's own cannot be used. Its calls are charged as these models
    /// say (`charge`, ADR-208): whoever holds them calls and records alike.
    pub fn runs_provider(&self) -> Result<Option<Arc<dyn LlmProvider>>, Unusable> {
        match &self.runs {
            Resolution::Platform(provider) => Ok(provider.clone()),
            Resolution::Company(provider) => Ok(Some(provider.clone())),
            Resolution::Refused(reason) => Err(Unusable(reason.clone())),
        }
    }

    /// The provider the company chose apart to review its answers, if it
    /// can be used: without it, its runs' model reviews them (ADR-108).
    pub fn reviewer(&self) -> Option<Arc<dyn LlmProvider>> {
        match &self.review {
            Review::Company(provider) => Some(provider.clone()),
            Review::Runs | Review::Refused(_) => None,
        }
    }
}

/// The company chose its own provider and it cannot be used (as opposed to
/// a passing failure of the server).
#[derive(Debug)]
pub struct Unusable(pub String);

impl std::fmt::Display for Unusable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "company model provider unusable: {}", self.0)
    }
}

impl std::error::Error for Unusable {}

pub struct LlmService {
    db: Database,
    platform: Option<Arc<dyn LlmProvider>>,
    /// What the platform's provider was configured with (`LLM_*`, the
    /// operator's key included): the escalation of a company it supplies is
    /// built from it (ADR-209).
    platform_config: Option<ProviderConfig>,
    secrets: SecretStore,
    listed_endpoints: Vec<String>,
    factory: ProviderFactory,
    prices: Arc<PriceTable>,
    cache: TenantCache<Models>,
    invalidations: Invalidations,
    /// The operator opened Anthropic's advisor (ADR-207).
    advisor_allowed: bool,
    /// What the operator set of decisions (ADR-213).
    decisions: DecisionConfig,
}

pub struct LlmServiceOptions {
    pub platform: Option<Arc<dyn LlmProvider>>,
    pub platform_config: Option<ProviderConfig>,
    pub secrets: SecretStore,
    /// `MIMORYA_TENANT_LLM_ENDPOINTS` (read at startup), checked again at
    /// each load.
    pub listed_endpoints: Vec<String>,
    pub factory: ProviderFactory,
    pub prices: Arc<PriceTable>,
    pub invalidations: Invalidations,
    /// `MIMORYA_ANTHROPIC_ADVISOR`.
    pub advisor_allowed: bool,
    pub decisions: DecisionConfig,
}

impl LlmService {
    pub fn new(db: Database, options: LlmServiceOptions) -> Self {
        Self {
            db,
            platform: options.platform,
            platform_config: options.platform_config,
            secrets: options.secrets,
            listed_endpoints: options.listed_endpoints,
            factory: options.factory,
            prices: options.prices,
            cache: TenantCache::new(Duration::from_secs(60)),
            invalidations: options.invalidations,
            advisor_allowed: options.advisor_allowed,
            decisions: options.decisions,
        }
    }

    pub fn platform(&self) -> Option<&Arc<dyn LlmProvider>> {
        self.platform.as_ref()
    }

    /// The kind of the operator's model and its endpoint as configured
    /// (Anthropic's official one written when none is set, ADR-221):
    /// where the record of processing activities says the data of the
    /// companies it supplies go (ADR-217). Never its key.
    pub fn platform_endpoint(&self) -> Option<(&str, Option<&str>)> {
        let config = self.platform_config.as_ref()?;
        Some((config.kind.as_str(), config.base_url.as_deref()))
    }

    pub fn secrets(&self) -> &SecretStore {
        &self.secrets
    }

    pub fn listed_endpoints(&self) -> &[String] {
        &self.listed_endpoints
    }

    /// Known prices: an unpriced model is reported as such, never estimated.
    pub fn prices(&self) -> &Arc<PriceTable> {
        &self.prices
    }

    /// The company's models, a refusal included (cached like the rest); an
    /// error only when the server itself fails.
    pub async fn resolve(&self, tenant_id: Uuid) -> anyhow::Result<Arc<Models>> {
        let generation = match self.cache.get(tenant_id) {
            Ok(models) => return Ok(models),
            Err(generation) => generation,
        };
        let mut tx = self.db.begin(tenant_id).await?;
        let supply = supply::company_supply(&mut tx, tenant_id).await?;
        let runs = match self
            .company_choice(&mut tx, tenant_id, ModelPurpose::Conversations)
            .await?
        {
            // Never on the operator's key without a formula of its (ADR-208).
            None if supply.formula.on_operator_key() => Resolution::Platform(self.platform.clone()),
            None => Resolution::Platform(None),
            Some(Ok(provider)) => Resolution::Company(provider),
            Some(Err(reason)) => Resolution::Refused(reason),
        };
        let review = match self
            .company_choice(&mut tx, tenant_id, ModelPurpose::Verification)
            .await?
        {
            None => Review::Runs,
            Some(Ok(provider)) => Review::Company(provider),
            Some(Err(reason)) => Review::Refused(reason),
        };
        let escalation = self.company_escalation(&mut tx, tenant_id, &runs).await?;
        tx.commit().await?;
        let models = Arc::new(Models {
            runs,
            review,
            escalation,
            supply,
        });
        if let Resolution::Refused(reason) = &models.runs {
            tracing::warn!(%tenant_id, reason = %reason, "Company model provider unusable");
        }
        if let Review::Refused(reason) = &models.review {
            tracing::warn!(%tenant_id, reason = %reason, "Company review model unusable");
        }
        self.cache.store(tenant_id, generation, models.clone());
        Ok(models)
    }

    /// The provider of the company's runs, if any; `Unusable` when the
    /// company's own cannot be used.
    pub async fn provider_for(
        &self,
        tenant_id: Uuid,
    ) -> anyhow::Result<Option<Arc<dyn LlmProvider>>> {
        Ok(self.resolve(tenant_id).await?.runs_provider()?)
    }

    /// Whether the company's runs have a provider they can use.
    pub async fn available(&self, tenant_id: Uuid) -> bool {
        match self.provider_for(tenant_id).await {
            Ok(provider) => provider.is_some(),
            Err(error) => {
                if !error.is::<Unusable>() {
                    tracing::warn!(%tenant_id, error = %error, "Model provider resolution failed");
                }
                false
            }
        }
    }

    /// After a change of the company's settings, for its runs or for
    /// reviews: loaded again, here and in the other processes.
    pub fn invalidate(&self, tenant_id: Uuid) {
        self.forget(tenant_id);
        self.invalidations.announce(Invalidation::Llm(tenant_id));
    }

    /// Loaded again here: another process changed the settings.
    pub(crate) fn forget(&self, tenant_id: Uuid) {
        self.cache.invalidate(tenant_id);
    }

    pub(crate) fn forget_all(&self) {
        self.cache.invalidate_all();
    }
}
