//! The model presets a company chooses from (ADR-230): « Économique »,
//! « Équilibré » and « Qualité », each a model of Anthropic for its runs and
//! what its escalation is, or « Personnalisé » for any other setting. A
//! preset is never stored: it is read from the company's settings, the one
//! they match exactly, so that a setting changed in the advanced settings
//! makes it « Personnalisé » and an existing company is classified without
//! anything written. No preset turns the router or the advisor on, chooses
//! a model to review answers apart, nor touches the decision service.
//! Presets are defined for Anthropic alone: nothing tells the equivalent
//! models of the other providers without guessing.

use super::escalation::{EscalationChoice, EscalationRequest, EscalationRoutes};
use super::pricing::model_alias;
use super::settings::TenantLlmChoice;

/// The provider the presets are defined for.
pub const PRESET_PROVIDER: &str = "anthropic";

const HAIKU: &str = "claude-haiku-5-5";
const SONNET: &str = "claude-sonnet-5-5";
const OPUS: &str = "claude-opus-5-5";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelPreset {
    Economy,
    Balanced,
    Quality,
}

/// The escalation of a preset: after a failed review only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresetEscalation {
    pub model: &'static str,
    pub monthly_budget_micros: i64,
    pub max_per_run: u32,
}

/// What a preset sets, and what is said of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresetDefinition {
    pub preset: ModelPreset,
    /// The model of the company's runs.
    pub model: &'static str,
    pub escalation: Option<PresetEscalation>,
    /// Its cost beside the others': 1 (€) to 3 (€€€).
    pub cost: u8,
}

/// The presets, from the cheapest; « Économique » the one a new company
/// starts with.
pub const PRESETS: [PresetDefinition; 3] = [
    PresetDefinition {
        preset: ModelPreset::Economy,
        model: HAIKU,
        escalation: Some(PresetEscalation {
            model: SONNET,
            monthly_budget_micros: 20_000_000,
            max_per_run: 3,
        }),
        cost: 1,
    },
    PresetDefinition {
        preset: ModelPreset::Balanced,
        model: SONNET,
        escalation: Some(PresetEscalation {
            model: OPUS,
            monthly_budget_micros: 50_000_000,
            max_per_run: 3,
        }),
        cost: 2,
    },
    PresetDefinition {
        preset: ModelPreset::Quality,
        model: OPUS,
        escalation: None,
        cost: 3,
    },
];

/// The name a person reads of a preset's model; any other, as it is.
pub fn model_name(model: &str) -> &str {
    match model {
        HAIKU => "Claude Haiku 5.5",
        SONNET => "Claude Sonnet 5.5",
        OPUS => "Claude Opus 5.5",
        other => other,
    }
}

/// The preset a new company starts with.
pub const DEFAULT_PRESET: ModelPreset = ModelPreset::Economy;

impl ModelPreset {
    pub const ALL: [ModelPreset; 3] = [Self::Economy, Self::Balanced, Self::Quality];

    /// As the API writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Economy => "economy",
            Self::Balanced => "balanced",
            Self::Quality => "quality",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.as_str() == text)
    }

    pub fn definition(self) -> &'static PresetDefinition {
        // Each preset has its definition, in order.
        &PRESETS[self as usize]
    }

    /// Its name, as the screen shows it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Economy => "Économique",
            Self::Balanced => "Équilibré",
            Self::Quality => "Qualité",
        }
    }

    /// What it does, in one sentence for a person who is no specialist.
    pub fn summary(self) -> &'static str {
        match self {
            Self::Economy => {
                "Un modèle rapide et peu coûteux pour chaque demande ; une réponse que le contrôle \
                 refuse est reprise par un modèle plus fort, dans un budget de 20 USD par mois."
            }
            Self::Balanced => {
                "Un modèle plus capable pour chaque demande ; une réponse que le contrôle refuse est \
                 reprise par le plus fort, dans un budget de 50 USD par mois."
            }
            Self::Quality => {
                "Le modèle le plus fort pour chaque demande, sans reprise : les meilleures réponses, \
                 au coût le plus élevé."
            }
        }
    }

    /// Whether `runs` is the model of this preset's runs.
    pub fn runs_on(self, runs: &TenantLlmChoice) -> bool {
        runs.provider == PRESET_PROVIDER && model_alias(&runs.model) == self.definition().model
    }

    /// What its escalation asks of the platform, if it has one.
    pub fn escalation_request(self) -> Option<EscalationRequest<'static>> {
        self.definition()
            .escalation
            .map(|escalation| EscalationRequest {
                model: escalation.model,
                after_failure: true,
                router: false,
                advisor: false,
                routes: EscalationRoutes::default(),
                monthly_budget_micros: escalation.monthly_budget_micros,
                max_per_run: escalation.max_per_run,
            })
    }
}

/// The company's settings a preset is read from.
pub struct PresetSettings<'a> {
    /// The model of its runs: its own provider's, or the platform's.
    pub runs: Option<&'a TenantLlmChoice>,
    /// Whether it chose a model apart to review answers (ADR-108).
    pub review_apart: bool,
    pub escalation: Option<&'a EscalationChoice>,
}

/// The preset `settings` match exactly; `None` is « Personnalisé ».
pub fn preset_of(settings: &PresetSettings<'_>) -> Option<ModelPreset> {
    let runs = settings.runs?;
    if runs.provider != PRESET_PROVIDER || settings.review_apart {
        return None;
    }
    let definition = PRESETS
        .iter()
        .find(|definition| model_alias(&runs.model) == definition.model)?;
    let escalation_matches = match (definition.preset.escalation_request(), settings.escalation) {
        (None, None) => true,
        (Some(wanted), Some(stored)) => {
            stored.provider == runs.provider
                && stored.base_url == runs.base_url
                && model_alias(&stored.model) == wanted.model
                && stored.after_failure == wanted.after_failure
                && stored.router == wanted.router
                && stored.advisor == wanted.advisor
                && stored.routes == wanted.routes
                && stored.monthly_budget_micros == wanted.monthly_budget_micros
                && stored.max_per_run == wanted.max_per_run
        }
        _ => false,
    };
    escalation_matches.then_some(definition.preset)
}

#[cfg(test)]
#[path = "presets_tests.rs"]
mod tests;
