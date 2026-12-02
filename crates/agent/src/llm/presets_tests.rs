use super::*;
use crate::llm::{AdvisorOffer, PriceTable, check_escalation, check_tenant_llm};

/// The advisor closed by the operator: no preset may need it.
const CLOSED: AdvisorOffer = AdvisorOffer {
    operator_allows: false,
    anthropic_official: true,
};

fn runs(model: &str) -> TenantLlmChoice {
    check_tenant_llm(PRESET_PROVIDER, Some(model), None, &[]).unwrap()
}

/// The settings applying `preset` writes, as the platform checks them.
fn applied(preset: ModelPreset) -> (TenantLlmChoice, Option<EscalationChoice>) {
    let runs = runs(preset.definition().model);
    let escalation = preset.escalation_request().map(|request| {
        check_escalation(Some(&runs), &request, &PriceTable::default(), CLOSED).unwrap()
    });
    (runs, escalation)
}

#[test]
fn every_model_of_a_preset_is_priced_and_its_escalation_accepted_without_the_advisor() {
    let prices = PriceTable::default();
    for (rank, preset) in ModelPreset::ALL.into_iter().enumerate() {
        let definition = preset.definition();
        assert_eq!(definition.preset, preset);
        assert_eq!(usize::from(definition.cost), rank + 1);
        assert!(prices.has(definition.model), "{}", definition.model);
        if let Some(escalation) = definition.escalation {
            assert!(prices.has(escalation.model), "{}", escalation.model);
            assert_ne!(escalation.model, definition.model);
        }
        // Checked as an administrator's choice would be, the advisor closed.
        let (_, escalation) = applied(preset);
        if let Some(escalation) = escalation {
            assert!(escalation.after_failure);
            assert!(!escalation.router && !escalation.advisor);
            assert_eq!(escalation.routes, EscalationRoutes::default());
        }
        assert_eq!(ModelPreset::parse(preset.as_str()), Some(preset));
    }
    assert_eq!(DEFAULT_PRESET.definition().model, "claude-haiku-5-5");
    assert_eq!(ModelPreset::parse("custom"), None);
}

#[test]
fn each_preset_is_read_back_from_the_settings_it_writes() {
    for preset in ModelPreset::ALL {
        let (runs, escalation) = applied(preset);
        let settings = PresetSettings {
            runs: Some(&runs),
            review_apart: false,
            escalation: escalation.as_ref(),
        };
        assert_eq!(preset_of(&settings), Some(preset));
    }
    // A dated identifier is the same model.
    let dated = TenantLlmChoice {
        model: "claude-opus-5-5-20261001".into(),
        ..runs("claude-opus-5-5")
    };
    let settings = PresetSettings {
        runs: Some(&dated),
        review_apart: false,
        escalation: None,
    };
    assert_eq!(preset_of(&settings), Some(ModelPreset::Quality));
}

fn custom(
    chosen: Option<&TenantLlmChoice>,
    review_apart: bool,
    escalation: Option<&EscalationChoice>,
) -> Option<ModelPreset> {
    preset_of(&PresetSettings {
        runs: chosen,
        review_apart,
        escalation,
    })
}

#[test]
fn any_setting_a_preset_does_not_write_makes_it_custom() {
    let (haiku, escalation) = applied(ModelPreset::Economy);
    let escalation = escalation.unwrap();
    // No model, a review model apart, no escalation, another provider.
    assert_eq!(custom(None, false, Some(&escalation)), None);
    assert_eq!(custom(Some(&haiku), true, Some(&escalation)), None);
    assert_eq!(custom(Some(&haiku), false, None), None);
    let other = TenantLlmChoice {
        provider: "openai".into(),
        ..haiku.clone()
    };
    assert_eq!(custom(Some(&other), false, Some(&escalation)), None);
    // Each field of the escalation, changed alone.
    let changes: [fn(&mut EscalationChoice); 7] = [
        |e| e.monthly_budget_micros += 1_000_000,
        |e| e.max_per_run = 4,
        |e| e.router = true,
        |e| e.advisor = true,
        |e| e.after_failure = false,
        |e| e.model = "claude-opus-5-5".into(),
        |e| e.routes.mission = crate::llm::EscalationRoute::Escalation,
    ];
    for change in changes {
        let mut changed = escalation.clone();
        change(&mut changed);
        assert_eq!(custom(Some(&haiku), false, Some(&changed)), None);
    }
    // « Qualité » has no escalation: one makes it custom.
    let (opus, _) = applied(ModelPreset::Quality);
    let mut beside = escalation.clone();
    beside.model = "claude-sonnet-5-5".into();
    assert_eq!(custom(Some(&opus), false, Some(&beside)), None);
    // A model no preset names.
    let other_model = runs("claude-sonnet-4-6");
    assert_eq!(custom(Some(&other_model), false, None), None);
}
