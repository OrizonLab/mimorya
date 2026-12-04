//! The prices of the models (ADR-243): how many the operator gave, and
//! whether the platform's own model has one. Unpriced, its calls would count
//! for nothing in the ceiling or the credit of the companies it supplies.

use mimorya_agent::llm::{PriceTable, default_model};

use super::{Finding, State};
use crate::config::AppConfig;

const TOPIC: &str = "Prix des modèles";

pub(super) fn model_prices(config: &AppConfig) -> Finding {
    let given = match config.model_prices.len() {
        0 => "aucun prix donné par l’exploitant (MIMORYA_MODEL_PRICES)".to_string(),
        n => format!("{n} modèle(s) tarifé(s) par l’exploitant"),
    };
    let Some(llm) = &config.llm else {
        return Finding::new(
            TOPIC,
            State::Ready,
            format!("prix d’Anthropic et de Jev connus ; {given}"),
        );
    };
    let prices = PriceTable::with_operator(config.model_prices.clone());
    match llm.model.as_deref().or(default_model(&llm.kind)) {
        Some(model) if prices.has(model) => Finding::new(
            TOPIC,
            State::Ready,
            format!("le modèle de la plateforme, « {model} », a un prix ; {given}"),
        ),
        Some(model) => Finding::new(
            TOPIC,
            State::ToComplete,
            format!(
                "le modèle de la plateforme, « {model} », n’a pas de prix : ses appels \
                 compteraient pour rien dans le plafond ou le crédit des entreprises qu’il sert ; \
                 MIMORYA_MODEL_PRICES lui en donne un ; {given}"
            ),
        ),
        None => Finding::new(
            TOPIC,
            State::ToComplete,
            format!(
                "le modèle de la plateforme n’est pas nommé (LLM_MODEL) : son prix ne peut \
                 être lu ; {given}"
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn config(vars: &[(&str, &str)]) -> AppConfig {
        let mut map: HashMap<&str, &str> = vars.iter().copied().collect();
        map.insert("DATABASE_APP_URL", "postgres://app:app@localhost/mimorya");
        AppConfig::from_vars(|key| map.get(key).map(|value| value.to_string())).unwrap()
    }

    #[test]
    fn the_platform_s_model_is_priced_or_said_to_count_for_nothing() {
        let none = model_prices(&config(&[]));
        assert_eq!(none.state, State::Ready);
        assert!(
            none.said.contains("aucun prix donné par l’exploitant"),
            "{}",
            none.said
        );

        let anthropic = model_prices(&config(&[("ANTHROPIC_API_KEY", "sk-ant-x")]));
        assert_eq!(anthropic.state, State::Ready);
        assert!(
            anthropic.said.contains("« claude-opus-5-5 », a un prix"),
            "{}",
            anthropic.said
        );

        let local = [
            ("LLM_PROVIDER", "ollama"),
            ("LLM_MODEL", "llama3.1:70b"),
            ("LLM_BASE_URL", "http://ollama.interne:11434/v1"),
        ];
        let unpriced = model_prices(&config(&local));
        assert_eq!(unpriced.state, State::ToComplete);
        assert!(
            unpriced.said.contains("compteraient pour rien"),
            "{}",
            unpriced.said
        );

        let mut priced = local.to_vec();
        priced.push(("MIMORYA_MODEL_PRICES", "llama3.1:70b=0/0"));
        let priced = model_prices(&config(&priced));
        assert_eq!(priced.state, State::Ready);
        assert!(
            priced
                .said
                .contains("1 modèle(s) tarifé(s) par l’exploitant"),
            "{}",
            priced.said
        );
    }
}
