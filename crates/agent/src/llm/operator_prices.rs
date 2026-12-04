//! Prices the operator gives for the models the platform does not price
//! (ADR-243): a model served by Ollama or an OpenAI-compatible provider
//! otherwise counts for nothing, in a company's escalation budget as in
//! the ceiling or credit of the companies the operator supplies. Read once
//! at startup from `MIMORYA_MODEL_PRICES`: `model=input/output`, or
//! `model=input/output/cache read/cache write`, in dollars per million
//! tokens, entries separated by commas. A model the platform already
//! prices (Anthropic's, Jev) is refused: its price is the provider's.

use super::pricing::{ModelPrice, PriceTable, model_alias};

/// At most this many models priced by the operator.
pub const MAX_OPERATOR_PRICES: usize = 100;
/// At most this many dollars per million tokens, for any of a model's
/// prices: well above any list price, and below any typing slip that
/// would stop every company at once.
pub const MAX_PRICE_PER_MTOK: f64 = 1_000.0;
/// At most this long, a model's name.
const MAX_MODEL_NAME: usize = 128;

/// A model the operator priced, as it gave it.
#[derive(Debug, Clone, PartialEq)]
pub struct OperatorPrice {
    pub model: String,
    pub price: ModelPrice,
}

/// The operator's prices read from `text`, or what is wrong with it, said
/// in French for the operator.
pub fn parse_operator_prices(text: &str) -> Result<Vec<OperatorPrice>, String> {
    let built_in = PriceTable::default();
    let mut prices: Vec<OperatorPrice> = Vec::new();
    for entry in text.split(',').map(str::trim).filter(|e| !e.is_empty()) {
        let price = entry_price(entry)?;
        if built_in.has(&price.model) {
            return Err(format!(
                "« {} » a déjà le prix de son fournisseur, que la plateforme connaît",
                price.model
            ));
        }
        let alias = model_alias(&price.model);
        if prices.iter().any(|p| model_alias(&p.model) == alias) {
            return Err(format!("« {} » est tarifé deux fois", price.model));
        }
        prices.push(price);
    }
    if prices.len() > MAX_OPERATOR_PRICES {
        return Err(format!(
            "{MAX_OPERATOR_PRICES} modèles au plus, {} donnés",
            prices.len()
        ));
    }
    Ok(prices)
}

/// One entry: `model=input/output[/cache read/cache write]`.
fn entry_price(entry: &str) -> Result<OperatorPrice, String> {
    let expected = || {
        format!(
            "« {entry} » : modèle=entrée/sortie ou modèle=entrée/sortie/cache lu/cache écrit \
             attendu, en dollars par million de jetons, avec un point décimal"
        )
    };
    let (model, amounts) = entry.split_once('=').ok_or_else(expected)?;
    let model = model.trim();
    if !valid_model_name(model) {
        return Err(format!(
            "« {model} » : nom de modèle de 1 à {MAX_MODEL_NAME} caractères attendu (lettres, \
             chiffres et . _ : / @ + -)"
        ));
    }
    let amounts = amounts
        .split('/')
        // `+ 0.0` turns a -0 into 0, never shown signed.
        .map(|amount| {
            amount
                .trim()
                .parse::<f64>()
                .map(|a| a + 0.0)
                .map_err(|_| expected())
        })
        .collect::<Result<Vec<f64>, String>>()?;
    if !matches!(amounts.len(), 2 | 4) {
        return Err(expected());
    }
    if let Some(wrong) = amounts
        .iter()
        .find(|a| !a.is_finite() || **a < 0.0 || **a > MAX_PRICE_PER_MTOK)
    {
        return Err(format!(
            "« {model} » : prix de 0 à {MAX_PRICE_PER_MTOK} dollars par million de jetons \
             attendu, {wrong} donné"
        ));
    }
    let cache = |at: usize| amounts.get(at).copied();
    Ok(OperatorPrice {
        model: model.to_string(),
        price: ModelPrice {
            input_per_mtok: amounts[0],
            output_per_mtok: amounts[1],
            cache_read_per_mtok: cache(2),
            cache_write_per_mtok: cache(3),
            long_prompt: None,
        },
    })
}

fn valid_model_name(model: &str) -> bool {
    (1..=MAX_MODEL_NAME).contains(&model.len())
        && model
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:/@+-".contains(&b))
}

#[cfg(test)]
#[path = "operator_prices_tests.rs"]
mod tests;
